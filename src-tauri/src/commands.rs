use std::sync::Arc;

use tauri::{AppHandle, State};

use crate::{models::{AppSnapshot, SearchResult, SettingsPatch, WatchItem}, service::AppState};

#[tauri::command]
pub async fn get_state(state: State<'_, Arc<AppState>>) -> Result<AppSnapshot, String> {
    Ok(state.snapshot().await)
}

#[tauri::command]
pub async fn connect_longbridge(state: State<'_, Arc<AppState>>) -> Result<AppSnapshot, String> {
    let state = state.inner().clone();
    state.connect().await?;
    Ok(state.snapshot().await)
}

#[tauri::command]
pub async fn search_securities(query: String, state: State<'_, Arc<AppState>>) -> Result<Vec<SearchResult>, String> {
    state.search(query).await
}

#[tauri::command]
pub async fn add_watch_item(item: WatchItem, state: State<'_, Arc<AppState>>) -> Result<AppSnapshot, String> {
    state.add_watch_item(item).await?;
    Ok(state.snapshot().await)
}

#[tauri::command]
pub async fn remove_watch_item(symbol: String, state: State<'_, Arc<AppState>>) -> Result<AppSnapshot, String> {
    state.remove_watch_item(symbol).await?;
    Ok(state.snapshot().await)
}

#[tauri::command]
pub async fn move_watch_item(symbol: String, direction: String, state: State<'_, Arc<AppState>>) -> Result<AppSnapshot, String> {
    state.move_watch_item(symbol, direction).await?;
    Ok(state.snapshot().await)
}

#[tauri::command]
pub async fn sort_watchlist_by_change(state: State<'_, Arc<AppState>>) -> Result<AppSnapshot, String> {
    state.sort_watchlist_by_change().await?;
    Ok(state.snapshot().await)
}

#[tauri::command]
pub async fn update_settings(patch: SettingsPatch, state: State<'_, Arc<AppState>>) -> Result<AppSnapshot, String> {
    state.update_settings(patch).await?;
    Ok(state.snapshot().await)
}

#[tauri::command]
pub async fn refresh_quotes(state: State<'_, Arc<AppState>>) -> Result<AppSnapshot, String> {
    state.refresh_quotes().await?;
    Ok(state.snapshot().await)
}

#[tauri::command]
pub async fn reset_auth(state: State<'_, Arc<AppState>>) -> Result<AppSnapshot, String> {
    state.reset_auth().await?;
    Ok(state.snapshot().await)
}

#[tauri::command]
pub fn quit_app(app: AppHandle) { app.exit(0); }
