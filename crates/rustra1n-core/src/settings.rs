use crate::models::AppSettings;
use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub fn default_config_path() -> PathBuf {
    directories::ProjectDirs::from("org", "rustra1n", "RustRa1n")
        .map(|d| d.config_dir().join("settings.json"))
        .unwrap_or_else(|| PathBuf::from("settings.json"))
}

pub fn load_settings(path: Option<&Path>) -> AppSettings {
    let cfg = path.map(PathBuf::from).unwrap_or_else(default_config_path);
    match fs::read_to_string(&cfg) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => AppSettings::default(),
    }
}

pub fn save_settings(settings: &AppSettings, path: Option<&Path>) -> Result<PathBuf> {
    let cfg = path.map(PathBuf::from).unwrap_or_else(default_config_path);
    if let Some(parent) = cfg.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create config directory {}", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(settings)
        .context("Failed to serialize application settings")?;
    let tmp = cfg.with_extension(format!("json.{}.tmp", std::process::id()));
    fs::write(&tmp, json)
        .and_then(|_| fs::rename(&tmp, &cfg))
        .with_context(|| format!("Failed to write settings to {}", cfg.display()))?;
    Ok(cfg)
}

#[test]
fn legacy_config_round_trips_without_losing_paths() {
    let path = std::env::temp_dir().join(format!("rr-settings-{}.json", std::process::id()));
    let mut previous = serde_json::to_value(AppSettings::default()).unwrap();
    previous.as_object_mut().unwrap().remove("accent_color");
    previous["ipsw_directory"] = "/tmp/Папка IPSW".into();
    fs::write(&path, previous.to_string()).unwrap();
    let mut settings = load_settings(Some(&path));
    assert_eq!(settings.accent_color, "indigo");
    assert_eq!(settings.ipsw_directory, "/tmp/Папка IPSW");
    settings.accent_color = "teal".into();
    settings.theme = "light".into();
    save_settings(&settings, Some(&path)).unwrap();
    assert_eq!(settings, load_settings(Some(&path)));
    fs::remove_file(path).unwrap();
}
