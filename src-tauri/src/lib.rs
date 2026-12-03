mod commands;
mod domain;
mod market;
mod models;
mod native_tray;
mod service;
mod store;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use service::AppState;
use tauri::{
    ActivationPolicy, Emitter, Manager, PhysicalPosition, WindowEvent,
    tray::{MouseButton, MouseButtonState, TrayIconEvent},
};
use window_vibrancy::{NSVisualEffectMaterial, NSVisualEffectState, apply_vibrancy};

/// When the main window last lost focus and hid itself. A left-click on
/// the tray icon takes focus away first, so this fires before the click's
/// mouse-up reaches the tray handler, which uses it to tell a close apart
/// from an open. (Snapshotting visibility on mouse-down does not work:
/// tray events reach the handler asynchronously, after the focus-loss
/// hide has already run — that is why 0.2.5 still reopened the window.)
static LAST_BLUR_HIDE: Mutex<Option<Instant>> = Mutex::new(None);
/// When the tray menu last closed. A right-click arriving just after a close
/// is the click that dismissed the menu, not a request to reopen it.
static LAST_MENU_CLOSE: Mutex<Option<Instant>> = Mutex::new(None);

fn toggle_window(app: &tauri::AppHandle, position: Option<tauri::PhysicalPosition<f64>>) {
    let Some(window) = app.get_webview_window("main") else { return; };
    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
        return;
    }
    // No click position (menu "Open" item, first run): anchor under the tray
    // icon instead of leaving the window centred on screen.
    let position = position.or_else(native_tray::tray_anchor_position);
    if let Some(position) = position {
        let width = window.outer_size().map(|size| size.width as f64).unwrap_or(400.0);
        let x = (position.x - width / 2.0).max(8.0).round() as i32;
        let y = (position.y + 12.0).round() as i32;
        let _ = window.set_position(PhysicalPosition::new(x, y));
    }
    let _ = window.show();
    let _ = window.set_focus();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => toggle_window(app, None),
            "refresh" => {
                let state = app.state::<Arc<AppState>>().inner().clone();
                tauri::async_runtime::spawn(async move { let _ = state.refresh_quotes().await; });
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|app, event| {
            if event.id().as_ref() != native_tray::TRAY_ID { return; }
            let window_visible = || {
                app.get_webview_window("main")
                    .map(|window| window.is_visible().unwrap_or(false))
                    .unwrap_or(false)
            };
            match event {
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    position,
                    ..
                } => {
                    // The window was hidden by losing focus when this click
                    // landed on the menu bar — showing it again would make
                    // the icon unable to close the window. The focus event
                    // is queued before the tray click events, so its
                    // timestamp is always recorded by the time this runs.
                    let hidden_by_blur = !window_visible()
                        && LAST_BLUR_HIDE
                            .lock()
                            .map(|slot| slot.map(|time| time.elapsed() < Duration::from_millis(500)).unwrap_or(false))
                            .unwrap_or(false);
                    if !hidden_by_blur {
                        toggle_window(app, Some(position));
                    }
                }
                TrayIconEvent::Click {
                    button: MouseButton::Right,
                    button_state: MouseButtonState::Down,
                    ..
                } => {
                    // The menu is presented manually (present_menu): the
                    // crate would re-present it on a second right-click, so
                    // it could never be dismissed by clicking the icon
                    // again. A right-click arriving just after a close is
                    // the click that dismissed the menu, not a reopen.
                    let recent_close = LAST_MENU_CLOSE
                        .lock()
                        .map(|slot| slot.map(|time| time.elapsed() < Duration::from_millis(300)).unwrap_or(false))
                        .unwrap_or(false);
                    if !recent_close {
                        native_tray::present_menu();
                        if let Ok(mut slot) = LAST_MENU_CLOSE.lock() {
                            *slot = Some(Instant::now());
                        }
                    }
                }
                _ => {}
            }
        })
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.handle().set_activation_policy(ActivationPolicy::Accessory)?;

            let settings_path = app.path().app_data_dir()?.join("settings.json");
            let initial_settings = store::load_settings(&settings_path);
            let first_run = initial_settings.client_id.is_none();
            let force_qa_window = std::env::var_os("LONGBRIDGE_TICKER_QA").is_some();
            let state = Arc::new(AppState::new(app.handle().clone(), settings_path));
            app.manage(state.clone());

            native_tray::install(
                initial_settings.display_mode == "ticker",
                &initial_settings.language,
            )?;
            let window = app.get_webview_window("main").expect("main window");
            apply_vibrancy(
                &window,
                NSVisualEffectMaterial::Menu,
                Some(NSVisualEffectState::Active),
                Some(16.0),
            )?;
            state.start_background_tasks();

            if first_run || force_qa_window { toggle_window(app.handle(), None); }
            else {
                let state = state.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(error) = state.connect().await {
                        let _ = state.app.emit("nonfatal-error", serde_json::json!({ "message": error }));
                    }
                });
            }
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::Focused(false) => {
                if let Ok(mut slot) = LAST_BLUR_HIDE.lock() {
                    *slot = Some(Instant::now());
                }
                let _ = window.hide();
            }
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::connect_longbridge,
            commands::search_securities,
            commands::add_watch_item,
            commands::remove_watch_item,
            commands::set_watchlist_order,
            commands::sort_watchlist_by_change,
            commands::update_settings,
            commands::refresh_quotes,
            commands::reset_auth,
            commands::quit_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Tauri application");
}
