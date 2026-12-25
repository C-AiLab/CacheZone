// config.rs
// 配置加载：读取 %APPDATA%/CacheZone/config.json，合并默认值。

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub edge_thickness: u32,
    pub edge_awake_thickness: u32,
    pub edges_enabled: EdgesEnabled,

    pub hotkey_show_menu: String,
    pub hotkey_cache_clipboard: String,
    pub hotkey_open_settings: String,
    pub hotkey_quit: String,

    pub menu_max_items: u32,
    pub menu_width: u32,
    pub menu_item_height: u32,
    pub menu_font_size: u32,
    pub menu_input_filter: bool,

    pub max_total_size_mb: u64,
    pub lru_evict_percent: f64,
    pub auto_clear_days: u32,

    pub show_toast: bool,
    pub fully_hidden: bool,

    pub zip_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgesEnabled {
    pub top: bool,
    pub left: bool,
    pub right: bool,
    pub bottom: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            edge_thickness: 6,
            edge_awake_thickness: 20,
            edges_enabled: EdgesEnabled {
                top: true,
                left: true,
                right: true,
                bottom: false,
            },
            hotkey_show_menu: "Ctrl+Shift+V".to_string(),
            hotkey_cache_clipboard: "Ctrl+Shift+C".to_string(),
            hotkey_open_settings: "Ctrl+Shift+Comma".to_string(),
            hotkey_quit: "Ctrl+Shift+Q".to_string(),
            menu_max_items: 10,
            menu_width: 340,
            menu_item_height: 32,
            menu_font_size: 12,
            menu_input_filter: true,
            max_total_size_mb: 2048,
            lru_evict_percent: 0.15,
            auto_clear_days: 0,
            show_toast: true,
            fully_hidden: true,
            zip_prefix: "cachezone_".to_string(),
        }
    }
}

impl Config {
    pub fn load() -> (Self, PathBuf) {
        let storage = storage_dir();
        std::fs::create_dir_all(&storage).ok();

        let config_path = storage.join("config.json");
        if config_path.exists() {
            if let Ok(text) = std::fs::read_to_string(&config_path) {
                if let Ok(user_cfg) = serde_json::from_str::<Config>(&text) {
                    return (user_cfg, config_path);
                }
            }
        }
        let default = Config::default();
        if let Ok(json) = serde_json::to_string_pretty(&default) {
            let _ = std::fs::write(&config_path, json);
        }
        (default, config_path)
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = storage_dir().join("config.json");
        if let Ok(json) = serde_json::to_string_pretty(self) {
            std::fs::write(path, json)?;
        }
        Ok(())
    }

    pub fn storage_dir(&self) -> PathBuf {
        storage_dir()
    }

    pub fn items_dir(&self) -> PathBuf {
        storage_dir().join("items")
    }

    pub fn db_path(&self) -> PathBuf {
        storage_dir().join("index.db")
    }

    pub fn lockfile_path(&self) -> PathBuf {
        storage_dir().join("cachezone.lock")
    }
}

fn storage_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join("CacheZone");
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".cache").join("CacheZone");
    }
    PathBuf::from("./CacheZone")
}
