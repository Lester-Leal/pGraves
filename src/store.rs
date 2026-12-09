//! Shared state and persistence (`graves.json`, `graves.toml` in the plugin data folder).

use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use tracing::warn;

use crate::config::{Config, DEFAULT_TOML};
use crate::model::Graves;

static GRAVES: LazyLock<Mutex<Graves>> = LazyLock::new(Mutex::default);
static CONFIG: LazyLock<Mutex<Config>> = LazyLock::new(Mutex::default);
static DATA_FOLDER: OnceLock<String> = OnceLock::new();

/// Never hold this guard across a host call; the host may call back into the plugin.
pub fn graves() -> MutexGuard<'static, Graves> {
    GRAVES.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn config() -> Config {
    CONFIG.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn init(data_folder: String) {
    let _ = DATA_FOLDER.set(data_folder);
}

fn path(name: &str) -> Option<String> {
    DATA_FOLDER.get().map(|d| format!("{d}/{name}"))
}

/// Loads `graves.toml`, creating it from the template if missing. On error the current
/// settings stay in effect.
pub fn load_config() -> Result<(), String> {
    let path = path("graves.toml").ok_or("no data folder")?;
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(_) => {
            if let Err(e) = std::fs::write(&path, DEFAULT_TOML) {
                warn!("Could not write {path}: {e}");
            }
            DEFAULT_TOML.to_string()
        }
    };
    let parsed = Config::parse(&text).map_err(|e| format!("{path}: {e}"))?;
    *CONFIG.lock().unwrap_or_else(|e| e.into_inner()) = parsed;
    Ok(())
}

pub fn load_graves() {
    let Some(path) = path("graves.json") else {
        return;
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        return;
    };
    match serde_json::from_str::<Graves>(&text) {
        Ok(g) => *graves() = g,
        Err(e) => warn!("{path} could not be read ({e}); grave locks are lifted until it is fixed"),
    }
}

pub fn save() {
    let Some(path) = path("graves.json") else {
        return;
    };
    let json = serde_json::to_string(&*graves());
    let tmp = format!("{path}.tmp");
    let result = json
        .map_err(|e| e.to_string())
        .and_then(|j| std::fs::write(&tmp, j).map_err(|e| e.to_string()))
        .and_then(|()| std::fs::rename(&tmp, &path).map_err(|e| e.to_string()));
    if let Err(e) = result {
        warn!("Could not save {path}: {e}");
    }
}
