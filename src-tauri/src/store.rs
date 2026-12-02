use std::{fs, io, path::Path};

use crate::models::Settings;

pub fn load_settings(path: &Path) -> Settings {
    fs::read_to_string(path)
        .ok()
        .and_then(|content| serde_json::from_str::<Settings>(&content).ok())
        .unwrap_or_default()
        .sanitize()
}

pub fn save_settings(path: &Path, settings: &Settings) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(settings)?;
    fs::write(&temporary, bytes)?;
    fs::rename(temporary, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_returns_safe_defaults() {
        let path = std::env::temp_dir().join("quote-bar-missing-settings.json");
        let _ = fs::remove_file(&path);
        let settings = load_settings(&path);
        assert_eq!(settings.display_mode, "popover");
        assert_eq!(settings.language, "zh");
        assert_eq!(settings.glass_density, 50);
        assert_eq!(settings.refresh_seconds, 15);
    }

    #[test]
    fn legacy_settings_default_glass_density_to_50() {
        let path = std::env::temp_dir().join("quote-bar-legacy-glass-density.json");
        fs::write(
            &path,
            r#"{"version":1,"displayMode":"popover","refreshSeconds":15,"rotateSeconds":6,"openAtLogin":false,"region":"cn","clientId":null,"watchlist":[]}"#,
        )
        .unwrap();
        let settings = load_settings(&path);
        let _ = fs::remove_file(&path);
        assert_eq!(settings.glass_density, 50);
    }

    #[test]
    fn glass_density_clamps_to_100() {
        let path = std::env::temp_dir().join("quote-bar-glass-density-clamp.json");
        fs::write(
            &path,
            r#"{"version":1,"displayMode":"popover","glassDensity":250,"refreshSeconds":15,"rotateSeconds":6,"openAtLogin":false,"region":"cn","clientId":null,"watchlist":[]}"#,
        )
        .unwrap();
        let settings = load_settings(&path);
        let _ = fs::remove_file(&path);
        assert_eq!(settings.glass_density, 100);
    }

    #[test]
    fn legacy_settings_default_to_chinese() {
        let path = std::env::temp_dir().join("quote-bar-legacy-settings.json");
        fs::write(
            &path,
            r#"{"version":1,"displayMode":"ticker","refreshSeconds":30,"rotateSeconds":10,"openAtLogin":false,"region":"cn","clientId":null,"watchlist":[]}"#,
        )
        .unwrap();
        let settings = load_settings(&path);
        let _ = fs::remove_file(&path);
        assert_eq!(settings.language, "zh");
        assert_eq!(settings.display_mode, "ticker");
    }
}
