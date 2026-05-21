use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default = "default_retention")]
    pub retention_days: i64,
    #[serde(default = "default_max_items")]
    pub max_items: i64,
    #[serde(default)]
    pub launch_at_startup: bool,
}

fn default_retention() -> i64 {
    3
}
fn default_max_items() -> i64 {
    10000
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            retention_days: 3,
            max_items: 10000,
            launch_at_startup: false,
        }
    }
}

pub fn load(app_data: &Path) -> AppSettings {
    let path = app_data.join("config.json");
    match std::fs::read_to_string(&path) {
        Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
        Err(_) => AppSettings::default(),
    }
}

pub fn save(app_data: &Path, settings: &AppSettings) -> Result<(), String> {
    let path = app_data.join("config.json");
    let s = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(&path, s).map_err(|e| e.to_string())
}
