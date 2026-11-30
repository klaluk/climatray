//! Befehle, die die Oberfläche per `invoke` aufruft.

use crate::config::{Change, Config, Device, Preset, Settings};
use crate::service;
use crate::state::{AppState, DeviceState, LogEntry};
use crate::tray;
use serde::Serialize;
use std::collections::HashMap;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use uuid::Uuid;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub config: Config,
    pub states: HashMap<Uuid, DeviceState>,
    pub last_update: Option<String>,
    pub version: &'static str,
    pub autostart: bool,
    pub platform: &'static str,
}

pub fn snapshot(app: &AppHandle) -> Snapshot {
    let st = app.state::<AppState>();
    let states = st.states.lock().unwrap().clone();
    let last_update = st.last_update.lock().unwrap().clone();
    Snapshot {
        config: st.config(),
        states,
        last_update,
        version: env!("CARGO_PKG_VERSION"),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        platform: std::env::consts::OS,
    }
}

fn changed(app: &AppHandle) {
    tray::rebuild_menu(app);
    service::notify(app);
}

#[tauri::command]
pub fn get_snapshot(app: AppHandle) -> Snapshot {
    snapshot(&app)
}

#[tauri::command]
pub fn refresh(state: State<'_, AppState>) {
    state.refresh.notify_one();
}

#[tauri::command]
pub fn save_device(app: AppHandle, state: State<'_, AppState>, mut device: Device) -> Result<Snapshot, String> {
    device.host = device.host.trim().to_string();
    if device.host.is_empty() {
        return Err("Bitte die Adresse des Zentralcontrollers angeben.".into());
    }
    crate::mnet::controller_url(&device.host)?;
    if !(1..=250).contains(&device.address) {
        return Err("Die Geräteadresse muss zwischen 1 und 250 liegen.".into());
    }
    let label = device.label();
    let id = device.id;
    let is_new = state.update_config(|cfg| {
        match cfg.devices.iter_mut().find(|d| d.id == device.id) {
            Some(existing) => {
                if existing.connection_changed(&device) {
                    device.group = None;
                    device.model = None;
                }
                *existing = device;
                false
            }
            None => {
                device.group = None;
                cfg.devices.push(device);
                true
            }
        }
    })?;
    state.states.lock().unwrap().remove(&id);
    state.info(if is_new { format!("Gerät „{label}“ angelegt.") } else { format!("Gerät „{label}“ gespeichert.") });
    state.refresh.notify_one();
    changed(&app);
    Ok(snapshot(&app))
}

#[tauri::command]
pub fn delete_device(app: AppHandle, state: State<'_, AppState>, id: Uuid) -> Result<Snapshot, String> {
    state.update_config(|cfg| {
        cfg.devices.retain(|d| d.id != id);
        for p in cfg.presets.iter_mut() {
            p.device_ids.retain(|d| *d != id);
        }
        if cfg.settings.tray_device == Some(id) {
            cfg.settings.tray_device = None;
        }
    })?;
    state.states.lock().unwrap().remove(&id);
    changed(&app);
    Ok(snapshot(&app))
}

#[tauri::command]
pub fn save_preset(app: AppHandle, state: State<'_, AppState>, preset: Preset) -> Result<Snapshot, String> {
    state.update_config(|cfg| match cfg.presets.iter_mut().find(|p| p.id == preset.id) {
        Some(existing) => *existing = preset,
        None => cfg.presets.push(preset),
    })?;
    changed(&app);
    Ok(snapshot(&app))
}

#[tauri::command]
pub fn delete_preset(app: AppHandle, state: State<'_, AppState>, id: Uuid) -> Result<Snapshot, String> {
    state.update_config(|cfg| cfg.presets.retain(|p| p.id != id))?;
    changed(&app);
    Ok(snapshot(&app))
}

#[tauri::command]
pub fn move_preset(app: AppHandle, state: State<'_, AppState>, id: Uuid, delta: i32) -> Result<Snapshot, String> {
    state.update_config(|cfg| {
        if let Some(i) = cfg.presets.iter().position(|p| p.id == id) {
            let j = (i as i32 + delta).clamp(0, cfg.presets.len() as i32 - 1) as usize;
            cfg.presets.swap(i, j);
        }
    })?;
    changed(&app);
    Ok(snapshot(&app))
}

pub async fn apply_preset_internal(app: &AppHandle, id: Uuid) -> Result<String, String> {
    let st = app.state::<AppState>();
    let cfg = st.config();
    let preset = cfg.presets.iter().find(|p| p.id == id).cloned().ok_or("Preset nicht gefunden.")?;
    let targets: Vec<Device> = cfg
        .devices
        .into_iter()
        .filter(|d| d.enabled && (preset.device_ids.is_empty() || preset.device_ids.contains(&d.id)))
        .collect();
    if targets.is_empty() {
        return Err("Für dieses Preset ist kein aktives Gerät ausgewählt.".into());
    }
    let mut errors = Vec::new();
    for d in &targets {
        if let Err(e) = service::operate(&st, d, &preset.change).await {
            st.error(format!("„{}“: {e}", d.label()));
            errors.push(format!("{}: {e}", d.label()));
        }
    }
    st.refresh.notify_one();
    if errors.is_empty() {
        Ok(format!("„{}“ auf {} Gerät(e) angewendet.", preset.name, targets.len()))
    } else {
        Err(errors.join("\n"))
    }
}

#[tauri::command]
pub async fn apply_preset(app: AppHandle, id: Uuid) -> Result<String, String> {
    apply_preset_internal(&app, id).await
}

#[tauri::command]
pub async fn adjust(app: AppHandle, device_id: Uuid, change: Change) -> Result<(), String> {
    let st = app.state::<AppState>();
    let device = st.config().devices.into_iter().find(|d| d.id == device_id).ok_or("Gerät nicht gefunden.")?;
    let result = service::operate(&st, &device, &change).await;
    if let Err(e) = &result {
        st.error(format!("„{}“: {e}", device.label()));
    }
    st.refresh.notify_one();
    result
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestStep {
    pub title: String,
    pub ok: bool,
    pub detail: String,
}

/// Verbindungstest wie im Original (MNetTest): Adresse → Controller → Gruppe → Zustand.
#[tauri::command]
pub async fn test_device(state: State<'_, AppState>, device: Device) -> Result<Vec<TestStep>, String> {
    let mut steps = Vec::new();
    let url = match crate::mnet::controller_url(&device.host) {
        Ok(u) => {
            steps.push(TestStep { title: "Controller-Adresse".into(), ok: true, detail: u.clone() });
            u
        }
        Err(e) => {
            steps.push(TestStep { title: "Controller-Adresse".into(), ok: false, detail: e });
            return Ok(steps);
        }
    };
    let _ = url;
    let group = match service::lookup_group(&state.http, &device).await {
        Ok((group, model)) => {
            let model = model.map(|m| format!(", Modell {m}")).unwrap_or_default();
            steps.push(TestStep {
                title: "Controller erreicht & Gerät gefunden".into(),
                ok: true,
                detail: format!("Adresse {} gehört zu Gruppe {group}{model}.", device.address),
            });
            group
        }
        Err(e) => {
            steps.push(TestStep { title: "Controller erreicht & Gerät gefunden".into(), ok: false, detail: e });
            return Ok(steps);
        }
    };
    match service::fetch_state(&state.http, &device, &group).await {
        Ok(s) => {
            let detail = if s.is_on() {
                format!(
                    "Eingeschaltet · {} · Soll {} °C · Raum {} °C",
                    service::mode_label(s.mode.as_deref().unwrap_or("?")),
                    s.set_temp.map(|t| format!("{t:.1}")).unwrap_or("?".into()),
                    s.inlet_temp.map(|t| format!("{t:.1}")).unwrap_or("?".into())
                )
            } else {
                format!("Ausgeschaltet · Raum {} °C", s.inlet_temp.map(|t| format!("{t:.1}")).unwrap_or("?".into()))
            };
            steps.push(TestStep { title: "Zustand abgefragt".into(), ok: true, detail: detail.replace('.', ",") });
        }
        Err(e) => steps.push(TestStep { title: "Zustand abgefragt".into(), ok: false, detail: e }),
    }
    Ok(steps)
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
    autostart: bool,
) -> Result<Snapshot, String> {
    let mut settings = settings;
    settings.update_period_secs = settings.update_period_secs.clamp(5, 3600);
    if settings.temperature_unit != "F" {
        settings.temperature_unit = "C".into();
    }
    state.update_config(|cfg| cfg.settings = settings)?;
    let launcher = app.autolaunch();
    let currently = launcher.is_enabled().unwrap_or(false);
    if autostart != currently {
        let r = if autostart { launcher.enable() } else { launcher.disable() };
        r.map_err(|e| format!("Autostart konnte nicht geändert werden: {e}"))?;
    }
    state.refresh.notify_one();
    changed(&app);
    Ok(snapshot(&app))
}

#[tauri::command]
pub fn get_log(state: State<'_, AppState>) -> Vec<LogEntry> {
    state.log.lock().unwrap().iter().cloned().collect()
}

#[tauri::command]
pub fn clear_log(state: State<'_, AppState>) {
    state.log.lock().unwrap().clear();
}

#[tauri::command]
pub fn hide_window(app: AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
}

#[tauri::command]
pub fn quit(app: AppHandle) {
    app.exit(0);
}
