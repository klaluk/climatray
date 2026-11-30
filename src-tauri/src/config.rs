//! Persistente Konfiguration (Geräte, Presets, Einstellungen) als JSON im App-Config-Ordner.

use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Device {
    pub id: Uuid,
    pub name: String,
    /// IP, Hostname oder URL des Zentralcontrollers.
    pub host: String,
    /// "" = nicht verwendet, sonst "1" … "3".
    pub ec: String,
    /// M-NET-Adresse des Innengeräts.
    pub address: u32,
    /// "HANGING" (Wandgerät) oder "STANDING" (Truhe).
    pub installation: String,
    pub enabled: bool,
    /// Vom Controller ermittelte Gruppe (Cache).
    pub group: Option<String>,
    pub model: Option<String>,
}

impl Default for Device {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: String::new(),
            host: String::new(),
            ec: String::new(),
            address: 1,
            installation: "HANGING".into(),
            enabled: true,
            group: None,
            model: None,
        }
    }
}

impl Device {
    pub fn label(&self) -> String {
        if self.name.trim().is_empty() {
            format!("Gerät {}", self.address)
        } else {
            self.name.trim().to_string()
        }
    }

    /// Liefert true, wenn sich Felder geändert haben, die die Gruppe beeinflussen.
    pub fn connection_changed(&self, other: &Device) -> bool {
        self.host.trim() != other.host.trim() || self.ec != other.ec || self.address != other.address
    }
}

/// Eine Einstellung, die auf ein oder mehrere Geräte angewendet wird.
/// `None` heißt jeweils „nicht ändern“.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Change {
    pub drive: Option<String>,
    pub mode: Option<String>,
    pub temperature: Option<f64>,
    pub fan: Option<String>,
    pub air: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Preset {
    pub id: Uuid,
    pub name: String,
    pub emoji: String,
    #[serde(flatten)]
    pub change: Change,
    /// Leer = alle aktiven Geräte.
    pub device_ids: Vec<Uuid>,
}

impl Default for Preset {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: String::new(),
            emoji: "⭐".into(),
            change: Change::default(),
            device_ids: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub update_period_secs: u32,
    /// "C" oder "F" – nur Anzeige, der Controller arbeitet immer in °C.
    pub temperature_unit: String,
    /// Gerät, dessen Zustand das Tray-Icon zeigt (None = erstes aktives).
    pub tray_device: Option<Uuid>,
    pub hide_on_blur: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            update_period_secs: 60,
            temperature_unit: "C".into(),
            tray_device: None,
            hide_on_blur: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub version: u32,
    pub devices: Vec<Device>,
    pub presets: Vec<Preset>,
    pub settings: Settings,
}

impl Default for Config {
    fn default() -> Self {
        Self { version: 1, devices: Vec::new(), presets: default_presets(), settings: Settings::default() }
    }
}

fn default_presets() -> Vec<Preset> {
    let p = |emoji: &str, name: &str, change: Change| Preset {
        emoji: emoji.into(),
        name: name.into(),
        change,
        ..Default::default()
    };
    vec![
        p("❄️", "Kühlen 22 °C", Change { drive: Some("ON".into()), mode: Some("COOL".into()), temperature: Some(22.0), ..Default::default() }),
        p("🔥", "Heizen 21 °C", Change { drive: Some("ON".into()), mode: Some("HEAT".into()), temperature: Some(21.0), ..Default::default() }),
        p("🌙", "Nacht – leise", Change { fan: Some("LOW".into()), ..Default::default() }),
        p("⏻", "Alles aus", Change { drive: Some("OFF".into()), ..Default::default() }),
    ]
}

impl Config {
    pub fn load(path: &Path) -> (Self, Option<String>) {
        match std::fs::read_to_string(path) {
            Ok(text) => match serde_json::from_str(&text) {
                Ok(cfg) => (cfg, None),
                Err(e) => {
                    let backup = path.with_extension("json.defekt");
                    let _ = std::fs::copy(path, &backup);
                    (
                        Self::default(),
                        Some(format!(
                            "Konfiguration war beschädigt ({e}) – Sicherung unter {} abgelegt, starte mit Standardwerten.",
                            backup.display()
                        )),
                    )
                }
            },
            Err(_) => (Self::default(), None),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("Ordner {} nicht anlegbar: {e}", dir.display()))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text).map_err(|e| format!("Konfiguration nicht speicherbar: {e}"))?;
        std::fs::rename(&tmp, path).map_err(|e| format!("Konfiguration nicht speicherbar: {e}"))
    }

    pub fn tray_device(&self) -> Option<&Device> {
        self.settings
            .tray_device
            .and_then(|id| self.devices.iter().find(|d| d.id == id && d.enabled))
            .or_else(|| self.devices.iter().find(|d| d.enabled))
    }
}
