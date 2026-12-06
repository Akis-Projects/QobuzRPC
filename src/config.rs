use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub client_id: String,
    pub enabled: bool,
    pub thumbnail: bool,
    pub title: bool,
    pub artist: bool,
    pub album: bool,
    pub progress: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            client_id: String::new(),
            enabled: true,
            thumbnail: true,
            title: true,
            artist: true,
            album: true,
            progress: true,
        }
    }
}

fn path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("qobuz-rpc").join("config.json"))
}

impl Config {
    pub fn load() -> Self {
        path()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = path() else { return };
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, text);
        }
    }
}
