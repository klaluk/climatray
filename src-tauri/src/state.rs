//! Laufzeitzustand der App.

use crate::config::Config;
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Instant;
use tokio::sync::Notify;
use uuid::Uuid;

const MAX_LOG: usize = 500;

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceState {
    pub drive: Option<String>,
    pub mode: Option<String>,
    pub set_temp: Option<f64>,
    pub inlet_temp: Option<f64>,
    pub fan: Option<String>,
    pub air: Option<String>,
    pub error: Option<String>,
    pub updated: Option<String>,
}

impl DeviceState {
    pub fn is_on(&self) -> bool {
        self.drive.as_deref() == Some("ON")
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub time: String,
    pub level: String,
    pub message: String,
}

pub struct AppState {
    pub config: Mutex<Config>,
    pub config_path: PathBuf,
    pub states: Mutex<HashMap<Uuid, DeviceState>>,
    pub log: Mutex<VecDeque<LogEntry>>,
    pub last_update: Mutex<Option<String>>,
    pub last_hide: Mutex<Option<Instant>>,
    pub refresh: Notify,
    pub http: reqwest::Client,
}

pub fn now() -> String {
    chrono::Local::now().format("%d.%m.%Y %H:%M:%S").to_string()
}

impl AppState {
    pub fn load(config_path: PathBuf) -> Self {
        let (config, warning) = Config::load(&config_path);
        let state = Self {
            config: Mutex::new(config),
            config_path,
            states: Mutex::new(HashMap::new()),
            log: Mutex::new(VecDeque::new()),
            last_update: Mutex::new(None),
            last_hide: Mutex::new(None),
            refresh: Notify::new(),
            http: crate::mnet::http_client(),
        };
        state.info(format!("Climate-Tray {} gestartet.", env!("CARGO_PKG_VERSION")));
        if let Some(w) = warning {
            state.warn(w);
        }
        state
    }

    pub fn config(&self) -> Config {
        self.config.lock().unwrap().clone()
    }

    /// Ändert die Konfiguration und speichert sie sofort.
    pub fn update_config<R>(&self, f: impl FnOnce(&mut Config) -> R) -> Result<R, String> {
        let mut cfg = self.config.lock().unwrap();
        let result = f(&mut cfg);
        cfg.save(&self.config_path)?;
        Ok(result)
    }

    fn push_log(&self, level: &str, message: String) {
        let mut log = self.log.lock().unwrap();
        log.push_front(LogEntry { time: now(), level: level.into(), message });
        log.truncate(MAX_LOG);
    }

    pub fn info(&self, message: impl Into<String>) {
        self.push_log("info", message.into());
    }

    pub fn warn(&self, message: impl Into<String>) {
        self.push_log("warn", message.into());
    }

    pub fn error(&self, message: impl Into<String>) {
        self.push_log("error", message.into());
    }
}
