use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::market::MarketStatus;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WatchItem {
    pub symbol: String,
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub version: u8,
    pub display_mode: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_glass_density")]
    pub glass_density: u8,
    pub refresh_seconds: u64,
    pub rotate_seconds: u64,
    pub open_at_login: bool,
    pub region: String,
    pub client_id: Option<String>,
    pub watchlist: Vec<WatchItem>,
}

fn default_language() -> String {
    "zh".into()
}

fn default_glass_density() -> u8 {
    50
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            display_mode: "popover".into(),
            language: default_language(),
            glass_density: default_glass_density(),
            refresh_seconds: 15,
            rotate_seconds: 6,
            open_at_login: false,
            region: "cn".into(),
            client_id: None,
            watchlist: Vec::new(),
        }
    }
}

impl Settings {
    pub fn sanitize(mut self) -> Self {
        self.version = 1;
        if self.display_mode != "ticker" {
            self.display_mode = "popover".into();
        }
        if self.language != "en" {
            self.language = default_language();
        }
        // Glass density is a 0-100 slider (0 = clear, 100 = dense); clamp
        // out-of-range values instead of rejecting older settings files.
        self.glass_density = self.glass_density.min(100);
        if ![5, 10, 15, 30, 60].contains(&self.refresh_seconds) {
            self.refresh_seconds = 15;
        }
        if ![3, 5, 6, 10, 15].contains(&self.rotate_seconds) {
            self.rotate_seconds = 6;
        }
        if self.region != "hk" {
            self.region = "cn".into();
        }
        self.watchlist.truncate(100);
        self.watchlist.dedup_by(|a, b| a.symbol == b.symbol);
        self
    }

    pub fn public(&self) -> PublicSettings {
        PublicSettings {
            display_mode: self.display_mode.clone(),
            language: self.language.clone(),
            glass_density: self.glass_density,
            refresh_seconds: self.refresh_seconds,
            rotate_seconds: self.rotate_seconds,
            open_at_login: self.open_at_login,
            region: self.region.clone(),
            has_client: self.client_id.is_some(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicSettings {
    pub display_mode: String,
    pub language: String,
    pub glass_density: u8,
    pub refresh_seconds: u64,
    pub rotate_seconds: u64,
    pub open_at_login: bool,
    pub region: String,
    pub has_client: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    pub display_mode: Option<String>,
    pub language: Option<String>,
    pub glass_density: Option<u8>,
    pub refresh_seconds: Option<u64>,
    pub rotate_seconds: Option<u64>,
    pub open_at_login: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionStatus {
    pub phase: String,
    pub message: String,
    pub catalog_ready: bool,
}

impl Default for ConnectionStatus {
    fn default() -> Self {
        Self {
            phase: "disconnected".into(),
            message: "尚未连接 Longbridge".into(),
            catalog_ready: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteData {
    pub symbol: String,
    pub last: Option<f64>,
    pub prev_close: Option<f64>,
    pub open: Option<f64>,
    pub high: Option<f64>,
    pub low: Option<f64>,
    pub volume: Option<i64>,
    pub turnover: Option<f64>,
    pub timestamp: Option<i64>,
    pub change: Option<f64>,
    pub change_percent: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    pub settings: PublicSettings,
    pub status: ConnectionStatus,
    pub market_status: MarketStatus,
    pub watchlist: Vec<WatchItem>,
    pub quotes: HashMap<String, QuoteData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub symbol: String,
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Clone)]
pub struct CatalogEntry {
    pub symbol: String,
    pub name_cn: String,
    pub name_hk: String,
    pub name_en: String,
}
