use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{Arc, atomic::{AtomicUsize, Ordering}},
    time::Duration,
};

use longbridge::{
    Config, Language, Market, QuoteContext,
    oauth::OAuthBuilder,
    quote::{PushEventDetail, SecurityListCategory, SubFlags},
};
use serde::Deserialize;
use tauri::{AppHandle, Emitter};
use tauri_plugin_opener::OpenerExt;
use tokio::sync::{Mutex, RwLock};

use crate::{
    domain::{classify, format_tray, from_snapshot, merge_push, rank_catalog},
    market::{market_status, now_unix, SnapshotRefreshGate},
    models::{AppSnapshot, CatalogEntry, ConnectionStatus, QuoteData, SearchResult, Settings, SettingsPatch, WatchItem},
    store::{load_settings, save_settings},
};

pub struct AppState {
    pub app: AppHandle,
    settings_path: PathBuf,
    settings: RwLock<Settings>,
    status: RwLock<ConnectionStatus>,
    context: RwLock<Option<QuoteContext>>,
    catalog: RwLock<Option<Vec<CatalogEntry>>>,
    quotes: RwLock<HashMap<String, QuoteData>>,
    subscribed: RwLock<HashSet<String>>,
    connect_guard: Mutex<()>,
    catalog_guard: Mutex<()>,
    generation: AtomicUsize,
    rotation_index: AtomicUsize,
    snapshot_refresh_gate: SnapshotRefreshGate,
}

impl AppState {
    pub fn new(app: AppHandle, settings_path: PathBuf) -> Self {
        Self {
            app,
            settings: RwLock::new(load_settings(&settings_path)),
            settings_path,
            status: RwLock::new(ConnectionStatus::default()),
            context: RwLock::new(None),
            catalog: RwLock::new(None),
            quotes: RwLock::new(HashMap::new()),
            subscribed: RwLock::new(HashSet::new()),
            connect_guard: Mutex::new(()),
            catalog_guard: Mutex::new(()),
            generation: AtomicUsize::new(0),
            rotation_index: AtomicUsize::new(0),
            snapshot_refresh_gate: SnapshotRefreshGate::default(),
        }
    }

    pub async fn snapshot(&self) -> AppSnapshot {
        let settings = self.settings.read().await.clone();
        AppSnapshot {
            settings: settings.public(),
            status: self.status.read().await.clone(),
            market_status: market_status(now_unix()),
            watchlist: settings.watchlist,
            quotes: self.quotes.read().await.clone(),
        }
    }

    async fn emit_snapshot(&self) {
        let _ = self.app.emit("state-changed", self.snapshot().await);
    }

    async fn set_status(&self, phase: &str, message: impl Into<String>) {
        let ready = self.catalog.read().await.is_some();
        *self.status.write().await = ConnectionStatus {
            phase: phase.into(),
            message: message.into(),
            catalog_ready: ready,
        };
        self.emit_snapshot().await;
    }

    async fn persist_settings(&self) -> Result<(), String> {
        let settings = self.settings.read().await.clone();
        save_settings(&self.settings_path, &settings).map_err(|error| format!("保存设置失败：{error}"))
    }

    async fn register_client(&self, region: &str) -> Result<String, String> {
        #[derive(Deserialize)]
        struct RegisterResponse { client_id: String }
        let host = if region == "cn" { "https://openapi.longbridge.cn" } else { "https://openapi.longbridge.com" };
        let response = reqwest::Client::new()
            .post(format!("{host}/oauth2/register"))
            .json(&serde_json::json!({
                "redirect_uris": ["http://localhost:60355/callback"],
                "token_endpoint_auth_method": "none",
                "grant_types": ["authorization_code", "refresh_token"],
                "response_types": ["code"],
                "client_name": "QuoteBar macOS"
            }))
            .timeout(Duration::from_secs(15))
            .send().await.map_err(|error| format!("注册 OAuth 客户端失败：{error}"))?;
        if !response.status().is_success() {
            return Err(format!("注册 OAuth 客户端失败（{}）", response.status()));
        }
        response.json::<RegisterResponse>().await
            .map(|value| value.client_id)
            .map_err(|error| format!("解析 OAuth 客户端失败：{error}"))
    }

    pub async fn connect(self: &Arc<Self>) -> Result<(), String> {
        let result = self.connect_inner().await;
        if let Err(error) = &result {
            self.set_status("disconnected", error.clone()).await;
        }
        result
    }

    async fn connect_inner(self: &Arc<Self>) -> Result<(), String> {
        let _guard = self.connect_guard.lock().await;
        if self.context.read().await.is_some() { return Ok(()); }
        self.set_status("connecting", "正在准备安全授权…").await;

        let mut settings = self.settings.read().await.clone();
        let client_id = match settings.client_id.clone() {
            Some(value) => value,
            None => {
                let value = self.register_client(&settings.region).await?;
                settings.client_id = Some(value.clone());
                *self.settings.write().await = settings.clone();
                self.persist_settings().await?;
                value
            }
        };

        let auth_app = self.app.clone();
        let oauth = OAuthBuilder::new(client_id)
            .callback_port(60355)
            .build(move |url| {
                let _ = auth_app.emit("auth-started", serde_json::json!({ "message": "请在浏览器完成授权" }));
                let _ = auth_app.opener().open_url(url, None::<&str>);
            })
            .await
            .map_err(|error| format!("Longbridge 授权失败：{error}"))?;

        let mut config = Config::from_oauth(oauth)
            .language(Language::ZH_CN)
            .dont_print_quote_packages();
        if settings.region == "cn" {
            config = config
                .http_url("https://openapi.longbridge.cn")
                .quote_ws_url("wss://openapi-quote.longbridge.cn/v2")
                .trade_ws_url("wss://openapi-trade.longbridge.cn/v2");
        }
        let (context, mut receiver) = QuoteContext::new(Arc::new(config));
        context.quote_level().await.map_err(|error| format!("连接行情服务失败：{error}"))?;
        *self.context.write().await = Some(context);
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        self.set_status("connected", "实时行情已连接").await;

        let state = self.clone();
        tauri::async_runtime::spawn(async move {
            while let Some(event) = receiver.recv().await {
                if state.generation.load(Ordering::SeqCst) != generation { break; }
                if let PushEventDetail::Quote(push) = event.detail {
                    state.snapshot_refresh_gate.record_live_quote(
                        now_unix(),
                        Some(push.timestamp.unix_timestamp()),
                    );
                    let mut quotes = state.quotes.write().await;
                    let previous = quotes.remove(&event.symbol).unwrap_or_default();
                    quotes.insert(event.symbol.clone(), merge_push(previous, event.symbol, push));
                    drop(quotes);
                    state.emit_snapshot().await;
                    state.update_tray_title().await;
                }
            }
        });

        self.sync_subscriptions().await?;
        self.refresh_quotes().await?;
        let state = self.clone();
        tauri::async_runtime::spawn(async move {
            if let Err(error) = state.load_catalog().await {
                let _ = state.app.emit("nonfatal-error", serde_json::json!({ "message": error }));
            }
        });
        Ok(())
    }

    pub async fn load_catalog(&self) -> Result<(), String> {
        if self.catalog.read().await.is_some() { return Ok(()); }
        let _guard = self.catalog_guard.lock().await;
        if self.catalog.read().await.is_some() { return Ok(()); }
        let context = self.context.read().await.clone().ok_or("请先连接 Longbridge")?;
        let list = context.security_list(Market::CN, None::<SecurityListCategory>).await
            .map_err(|error| format!("加载沪深证券清单失败：{error}"))?;
        let entries = list.into_iter().map(|item| CatalogEntry {
            symbol: item.symbol,
            name_cn: item.name_cn,
            name_hk: item.name_hk,
            name_en: item.name_en,
        }).collect::<Vec<_>>();
        *self.catalog.write().await = Some(entries);
        self.set_status("connected", "实时行情已连接").await;
        Ok(())
    }

    pub async fn search(&self, query: String) -> Result<Vec<SearchResult>, String> {
        if query.trim().is_empty() { return Ok(Vec::new()); }
        self.load_catalog().await?;
        let catalog = self.catalog.read().await.clone().unwrap_or_default();
        let candidates = rank_catalog(&catalog, &query, 50);
        if candidates.is_empty() { return Ok(Vec::new()); }
        let context = self.context.read().await.clone().ok_or("请先连接 Longbridge")?;
        let details = context.static_info(candidates.iter().map(|item| item.symbol.clone())).await
            .map_err(|error| format!("读取证券信息失败：{error}"))?;
        let boards: HashMap<_, _> = details.into_iter().map(|item| (item.symbol, item.board)).collect();
        Ok(candidates.into_iter().filter_map(|item| {
            let name = if !item.name_cn.is_empty() { item.name_cn } else if !item.name_hk.is_empty() { item.name_hk } else { item.name_en };
            let kind = classify(&item.symbol, &name, boards.get(&item.symbol).copied())?;
            Some(SearchResult { symbol: item.symbol, name, kind: kind.into() })
        }).take(20).collect())
    }

    pub async fn sync_subscriptions(&self) -> Result<(), String> {
        let Some(context) = self.context.read().await.clone() else { return Ok(()); };
        let desired: HashSet<_> = self.settings.read().await.watchlist.iter().map(|item| item.symbol.clone()).collect();
        let current = self.subscribed.read().await.clone();
        let removed: Vec<_> = current.difference(&desired).cloned().collect();
        let added: Vec<_> = desired.difference(&current).cloned().collect();
        if !removed.is_empty() {
            context.unsubscribe(removed, SubFlags::QUOTE).await.map_err(|error| format!("取消订阅失败：{error}"))?;
        }
        if !added.is_empty() {
            context.subscribe(added, SubFlags::QUOTE).await.map_err(|error| format!("订阅实时行情失败：{error}"))?;
        }
        *self.subscribed.write().await = desired;
        Ok(())
    }

    pub async fn refresh_quotes(&self) -> Result<(), String> {
        let Some(context) = self.context.read().await.clone() else { return Ok(()); };
        let symbols: Vec<_> = self.settings.read().await.watchlist.iter().map(|item| item.symbol.clone()).collect();
        if symbols.is_empty() { return Ok(()); }
        let expected_count = symbols.len();
        let snapshots = context.quote(symbols).await.map_err(|error| format!("刷新行情失败：{error}"))?;
        let timestamps = snapshots
            .iter()
            .map(|snapshot| snapshot.timestamp.unix_timestamp())
            .filter(|timestamp| *timestamp > 0)
            .collect::<Vec<_>>();
        let complete = snapshots.len() == expected_count && timestamps.len() == snapshots.len();
        let latest_timestamp = timestamps.into_iter().max();
        let mut quotes = self.quotes.write().await;
        for snapshot in snapshots { quotes.insert(snapshot.symbol.clone(), from_snapshot(snapshot)); }
        drop(quotes);
        if complete {
            self.snapshot_refresh_gate
                .record_complete_snapshot(now_unix(), latest_timestamp);
        } else {
            self.snapshot_refresh_gate.resume();
        }
        self.emit_snapshot().await;
        self.update_tray_title().await;
        Ok(())
    }

    pub async fn add_watch_item(&self, item: WatchItem) -> Result<(), String> {
        if !crate::domain::is_valid_cn_symbol(&item.symbol) || !["stock", "etf", "index"].contains(&item.kind.as_str()) {
            return Err("无效的沪深证券".into());
        }
        let mut settings = self.settings.write().await;
        if settings.watchlist.iter().any(|existing| existing.symbol == item.symbol) { return Ok(()); }
        if settings.watchlist.len() >= 100 { return Err("自选股最多 100 个".into()); }
        settings.watchlist.push(item);
        drop(settings);
        self.persist_settings().await?;
        self.sync_subscriptions().await?;
        self.refresh_quotes().await?;
        self.emit_snapshot().await;
        Ok(())
    }

    pub async fn remove_watch_item(&self, symbol: String) -> Result<(), String> {
        self.settings.write().await.watchlist.retain(|item| item.symbol != symbol);
        self.quotes.write().await.remove(&symbol);
        self.persist_settings().await?;
        self.sync_subscriptions().await?;
        self.emit_snapshot().await;
        self.update_tray_title().await;
        Ok(())
    }

    /// Replace the stored watchlist order with the given symbol order
    /// (drag-and-drop in edit mode). Unknown symbols are ignored, and any
    /// current item missing from the list keeps its relative order at the
    /// end, so a stale or partial list can never lose an item.
    pub async fn set_watchlist_order(&self, symbols: Vec<String>) -> Result<(), String> {
        let mut settings = self.settings.write().await;
        let mut ordered: Vec<WatchItem> = Vec::with_capacity(settings.watchlist.len());
        for symbol in &symbols {
            if ordered.iter().any(|item: &WatchItem| &item.symbol == symbol) {
                continue;
            }
            if let Some(item) = settings.watchlist.iter().find(|item| &item.symbol == symbol) {
                ordered.push(item.clone());
            }
        }
        for item in settings.watchlist.iter() {
            if !ordered.iter().any(|existing| existing.symbol == item.symbol) {
                ordered.push(item.clone());
            }
        }
        settings.watchlist = ordered;
        drop(settings);
        self.persist_settings().await?;
        self.emit_snapshot().await;
        self.update_tray_title().await;
        Ok(())
    }

    /// Reorder the stored watchlist once by latest change percent,
    /// highest first. Symbols with no quote yet sort to the bottom.
    pub async fn sort_watchlist_by_change(&self) -> Result<(), String> {
        let quotes = self.quotes.read().await.clone();
        let mut settings = self.settings.write().await;
        settings.watchlist.sort_by(|a, b| {
            let change = |symbol: &str| {
                quotes
                    .get(symbol)
                    .and_then(|quote| quote.change_percent)
                    .unwrap_or(f64::MIN)
            };
            change(&b.symbol)
                .partial_cmp(&change(&a.symbol))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        drop(settings);
        self.persist_settings().await?;
        self.emit_snapshot().await;
        self.update_tray_title().await;
        Ok(())
    }

    pub async fn update_settings(&self, patch: SettingsPatch) -> Result<(), String> {
        let mut settings = self.settings.write().await;
        if let Some(mode) = patch.display_mode { settings.display_mode = mode; }
        if let Some(language) = patch.language { settings.language = language; }
        if let Some(value) = patch.glass_density { settings.glass_density = value; }
        if let Some(value) = patch.refresh_seconds { settings.refresh_seconds = value; }
        if let Some(value) = patch.rotate_seconds { settings.rotate_seconds = value; }
        if let Some(value) = patch.open_at_login { settings.open_at_login = value; }
        *settings = settings.clone().sanitize();
        drop(settings);
        self.persist_settings().await?;
        self.emit_snapshot().await;
        self.update_tray_title().await;
        Ok(())
    }

    pub async fn reset_auth(&self) -> Result<(), String> {
        if let Some(context) = self.context.read().await.clone() {
            let symbols: Vec<_> = self.subscribed.read().await.iter().cloned().collect();
            if !symbols.is_empty() { let _ = context.unsubscribe(symbols, SubFlags::QUOTE).await; }
        }
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.snapshot_refresh_gate.resume();
        *self.context.write().await = None;
        *self.catalog.write().await = None;
        self.subscribed.write().await.clear();
        self.settings.write().await.client_id = None;
        self.persist_settings().await?;
        self.set_status("disconnected", "授权已重置，请重新连接").await;
        self.update_tray_title().await;
        Ok(())
    }

    pub async fn update_tray_title(&self) {
        let settings = self.settings.read().await.clone();
        crate::native_tray::set_language(&self.app, settings.language.clone());
        if settings.display_mode != "ticker" {
            crate::native_tray::show_icon(&self.app);
            return;
        }
        if settings.watchlist.is_empty() {
            let title = if settings.language == "en" { "No Watchlist" } else { "暂无自选" };
            crate::native_tray::show_quote(&self.app, title.into());
            return;
        }
        let index = self.rotation_index.load(Ordering::Relaxed) % settings.watchlist.len();
        let item = &settings.watchlist[index];
        let quotes = self.quotes.read().await;
        let title = format_tray(&item.name, &item.kind, quotes.get(&item.symbol));
        crate::native_tray::show_quote(&self.app, title);
    }

    pub fn start_background_tasks(self: &Arc<Self>) {
        let refresh_state = self.clone();
        tauri::async_runtime::spawn(async move {
            loop {
                let seconds = refresh_state.settings.read().await.refresh_seconds;
                tokio::time::sleep(Duration::from_secs(seconds)).await;
                if !refresh_state.snapshot_refresh_gate.should_refresh(now_unix()) {
                    continue;
                }
                if let Err(error) = refresh_state.refresh_quotes().await {
                    let _ = refresh_state.app.emit("nonfatal-error", serde_json::json!({ "message": error }));
                }
            }
        });

        let rotation_state = self.clone();
        tauri::async_runtime::spawn(async move {
            loop {
                let seconds = rotation_state.settings.read().await.rotate_seconds;
                tokio::time::sleep(Duration::from_secs(seconds)).await;
                rotation_state.rotation_index.fetch_add(1, Ordering::Relaxed);
                rotation_state.update_tray_title().await;
            }
        });
    }
}
