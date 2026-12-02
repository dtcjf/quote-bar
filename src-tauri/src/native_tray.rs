#[cfg(target_os = "macos")]
mod macos {
    use std::cell::RefCell;

    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSCellImagePosition, NSColor, NSFont, NSFontAttributeName,
        NSForegroundColorAttributeName, NSImage, NSSquareStatusItemLength,
        NSVariableStatusItemLength,
    };
    use objc2_foundation::{NSMutableAttributedString, NSRange, NSString};
    use tauri::AppHandle;
    use tray_icon::{
        TrayIcon, TrayIconBuilder,
        menu::{Menu, MenuItem},
    };

    pub const TRAY_ID: &str = "ticker-tray";

    struct NativeTray {
        tray: TrayIcon,
        menu: Menu,
        open_item: MenuItem,
        refresh_item: MenuItem,
        quit_item: MenuItem,
        language: String,
        ticker_mode: bool,
    }

    thread_local! {
        static TRAY: RefCell<Option<NativeTray>> = const { RefCell::new(None) };
    }

    fn labels(language: &str) -> (&'static str, &'static str, &'static str, &'static str, &'static str) {
        if language == "en" {
            ("Open QuoteBar", "Refresh Now", "Quit QuoteBar", "QuoteBar", "Connecting")
        } else {
            ("打开一瞥行情Bar", "立即刷新", "退出一瞥行情Bar", "一瞥行情Bar", "正在连接")
        }
    }

    fn attributed_title(title: &str) -> objc2::rc::Retained<NSMutableAttributedString> {
        let string = NSString::from_str(title);
        let attributed = NSMutableAttributedString::from_nsstring(&string);
        let full_range = NSRange::new(0, title.encode_utf16().count());
        let label_color = NSColor::labelColor();
        let font = NSFont::menuBarFontOfSize(0.0);

        unsafe {
            attributed.addAttribute_value_range(
                NSForegroundColorAttributeName,
                &label_color,
                full_range,
            );
            attributed.addAttribute_value_range(NSFontAttributeName, &font, full_range);
        }

        let arrow = title.char_indices().find(|(_, value)| matches!(value, '▲' | '▼'));
        if let Some((byte_index, symbol)) = arrow {
            let location = title[..byte_index].encode_utf16().count();
            let color = if symbol == '▲' {
                NSColor::colorWithSRGBRed_green_blue_alpha(0.886, 0.302, 0.239, 1.0)
            } else {
                NSColor::colorWithSRGBRed_green_blue_alpha(0.114, 0.584, 0.392, 1.0)
            };
            unsafe {
                attributed.addAttribute_value_range(
                    NSForegroundColorAttributeName,
                    &color,
                    NSRange::new(location, 1),
                );
            }
        }
        attributed
    }

    fn render_icon(tray: &TrayIcon, language: &str) {
        let Some(mtm) = MainThreadMarker::new() else { return; };
        let Some(status_item) = tray.ns_status_item() else { return; };
        let Some(button) = status_item.button(mtm) else { return; };
        let empty = attributed_title("");
        button.setAttributedTitle(&empty);
        button.setImagePosition(NSCellImagePosition::ImageOnly);
        let symbol_name = NSString::from_str("chart.line.uptrend.xyaxis");
        let description = NSString::from_str(if language == "en" { "QuoteBar" } else { "一瞥行情Bar" });
        if let Some(image) = NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &symbol_name,
            Some(&description),
        ) {
            image.setTemplate(true);
            button.setImage(Some(&image));
        }
        status_item.setLength(NSSquareStatusItemLength);
    }

    fn render_quote(tray: &TrayIcon, title: &str) {
        let Some(mtm) = MainThreadMarker::new() else { return; };
        let Some(status_item) = tray.ns_status_item() else { return; };
        let Some(button) = status_item.button(mtm) else { return; };
        button.setImage(None);
        button.setImagePosition(NSCellImagePosition::NoImage);
        tray.set_title(Some(title));
        let attributed = attributed_title(title);
        button.setAttributedTitle(&attributed);
        status_item.setLength(NSVariableStatusItemLength);
    }

    pub fn install(ticker_mode: bool, language: &str) -> Result<(), String> {
        let language = if language == "en" { "en" } else { "zh" }.to_string();
        let (open, refresh, quit, tooltip, connecting) = labels(&language);
        let open_item = MenuItem::with_id("open", open, true, None);
        let refresh_item = MenuItem::with_id("refresh", refresh, true, None);
        let quit_item = MenuItem::with_id("quit", quit, true, None);
        let menu = Menu::with_items(&[&open_item, &refresh_item, &quit_item])
            .map_err(|error| format!("创建菜单栏菜单失败：{error}"))?;
        // Deliberately no `.with_menu(...)` here: on macOS 27 a permanently
        // attached NSMenu stops AppKit forwarding left-clicks to tray-icon's
        // overlay view, so the click event never reaches the app and AppKit pops
        // the menu instead (tauri-apps/tray-icon#355). The menu is kept in the
        // struct and attached only while it is being shown (see present_menu).
        let tray = TrayIconBuilder::new()
            .with_id(TRAY_ID)
            .with_title("")
            .with_tooltip(tooltip)
            .with_menu_on_left_click(false)
            .build()
            .map_err(|error| format!("创建菜单栏图标失败：{error}"))?;
        if ticker_mode { render_quote(&tray, connecting); } else { render_icon(&tray, &language); }
        TRAY.with(|slot| *slot.borrow_mut() = Some(NativeTray {
            tray,
            menu,
            open_item,
            refresh_item,
            quit_item,
            language,
            ticker_mode,
        }));
        Ok(())
    }

    /// Show the tray context menu (right-click path). Mirrors upstream's fix
    /// (tray-icon 0.25.1, PR #365) at the app level: attach the menu only for
    /// the duration of the popup. `show_menu` blocks until the menu is dismissed
    /// (AppKit tracking loop), so detaching right after is correct. Must run on
    /// the main thread; `run_on_main_thread` executes inline when already there,
    /// and tray listeners run on the event-loop thread, so this cannot deadlock.
    pub fn present_menu(app: &AppHandle) {
        let _ = app.run_on_main_thread(|| {
            // Clone the handles out of the thread-local first: `show_menu`
            // blocks until the menu is dismissed, and quote ticks arriving in
            // the meantime must still be able to borrow the slot mutably
            // (show_quote/show_icon) — holding the borrow across the modal
            // loop would panic the app on the RefCell.
            let handles = TRAY.with(|slot| {
                slot.borrow()
                    .as_ref()
                    .map(|state| (state.tray.clone(), state.menu.clone()))
            });
            let Some((tray, menu)) = handles else { return; };
            tray.set_menu(Some(Box::new(menu)));
            tray.show_menu();
            tray.set_menu(None);
            // tray-icon highlights the status item on any mouse-down and only
            // clears it on left mouseUp; clear it here so the icon does not
            // stay highlighted after the menu is dismissed.
            if let Some(mtm) = MainThreadMarker::new() {
                if let Some(status_item) = tray.ns_status_item() {
                    if let Some(button) = status_item.button(mtm) {
                        button.highlight(false);
                    }
                }
            }
        });
    }

    /// Screen position (physical pixels, top-left origin) of the centre of the
    /// status-item button, for anchoring the popover when no click position is
    /// available (menu "Open" item, first run). Returns None off the main thread
    /// or if the tray is not ready; callers fall back to a centred window.
    pub fn tray_anchor_position() -> Option<tauri::PhysicalPosition<f64>> {
        let _mtm = MainThreadMarker::new()?;
        TRAY.with(|slot| {
            let state = slot.borrow();
            let state = state.as_ref()?;
            let rect = state.tray.rect()?;
            Some(tauri::PhysicalPosition::new(
                rect.position.x + rect.size.width as f64 / 2.0,
                rect.position.y + rect.size.height as f64 / 2.0,
            ))
        })
    }

    pub fn set_language(app: &AppHandle, language: String) {
        let language = if language == "en" { "en" } else { "zh" }.to_string();
        let _ = app.run_on_main_thread(move || {
            TRAY.with(|slot| {
                let mut slot = slot.borrow_mut();
                let Some(state) = slot.as_mut() else { return; };
                state.language = language;
                let (open, refresh, quit, tooltip, _) = labels(&state.language);
                state.open_item.set_text(open);
                state.refresh_item.set_text(refresh);
                state.quit_item.set_text(quit);
                let _ = state.tray.set_tooltip(Some(tooltip));
                if !state.ticker_mode { render_icon(&state.tray, &state.language); }
            });
        });
    }

    pub fn show_icon(app: &AppHandle) {
        let _ = app.run_on_main_thread(|| {
            TRAY.with(|slot| {
                let mut slot = slot.borrow_mut();
                if let Some(state) = slot.as_mut() {
                    state.ticker_mode = false;
                    render_icon(&state.tray, &state.language);
                }
            });
        });
    }

    pub fn show_quote(app: &AppHandle, title: String) {
        let _ = app.run_on_main_thread(move || {
            TRAY.with(|slot| {
                let mut slot = slot.borrow_mut();
                if let Some(state) = slot.as_mut() {
                    state.ticker_mode = true;
                    render_quote(&state.tray, &title);
                }
            });
        });
    }
}

#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(not(target_os = "macos"))]
pub const TRAY_ID: &str = "ticker-tray";

#[cfg(not(target_os = "macos"))]
pub fn install(_ticker_mode: bool, _language: &str) -> Result<(), String> {
    Err("QuoteBar only supports macOS".into())
}

#[cfg(not(target_os = "macos"))]
pub fn set_language(_app: &tauri::AppHandle, _language: String) {}

#[cfg(not(target_os = "macos"))]
pub fn present_menu(_app: &tauri::AppHandle) {}

#[cfg(not(target_os = "macos"))]
pub fn tray_anchor_position() -> Option<tauri::PhysicalPosition<f64>> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn show_icon(_app: &tauri::AppHandle) {}

#[cfg(not(target_os = "macos"))]
pub fn show_quote(_app: &tauri::AppHandle, _title: String) {}
