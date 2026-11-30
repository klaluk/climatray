//! Geschäftslogik: Gruppe ermitteln, Zustand abfragen, Geräte schalten, Polling.

use crate::config::{Change, Device};
use crate::mnet::{self, Item};
use crate::state::{now, AppState, DeviceState};
use crate::tray;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

pub const VALID_DRIVES: &[&str] = &["ON", "OFF"];
pub const VALID_MODES: &[&str] = &["FAN", "COOL", "HEAT", "AUTO", "AUTOCOOL", "AUTOHEAT", "DRY"];
pub const VALID_FANS: &[&str] = &["LOW", "MID1", "MID2", "HIGH"];
pub const VALID_AIRS: &[&str] = &["HORIZONTAL", "MID1", "MID2", "VERTICAL", "SWING"];

fn ec_of(device: &Device) -> Option<String> {
    let ec = device.ec.trim();
    (!ec.is_empty()).then(|| ec.to_string())
}

fn parse_number(value: &Option<String>) -> Option<f64> {
    value.as_deref().and_then(|v| v.trim().replace(',', ".").parse::<f64>().ok())
}

/// Ermittelt Gruppe und Modell über die Geräteadresse (MNetInfoRequest).
pub async fn lookup_group(http: &reqwest::Client, device: &Device) -> Result<(String, Option<String>), String> {
    let url = mnet::controller_url(&device.host)?;
    let request = Item {
        ec: ec_of(device),
        address: Some(device.address.to_string()),
        group: Some("*".into()),
        model: Some("*".into()),
        ..Default::default()
    };
    let items = mnet::send(http, &url, mnet::CMD_GET, &[request]).await?;
    let address = device.address.to_string();
    let item = items
        .iter()
        .find(|i| i.address.as_deref() == Some(address.as_str()))
        .or_else(|| items.first())
        .ok_or_else(|| format!("Der Controller kennt kein Gerät mit Adresse {}.", device.address))?;
    let group = item
        .group
        .clone()
        .filter(|g| !g.trim().is_empty() && g != "*")
        .ok_or_else(|| format!("Der Controller liefert keine Gruppe für Adresse {}.", device.address))?;
    Ok((group, item.model.clone().filter(|m| !m.is_empty() && m != "*")))
}

/// Liefert die Gruppe aus dem Cache oder fragt sie beim Controller an und speichert sie.
async fn ensure_group(st: &AppState, device: &Device) -> Result<String, String> {
    if let Some(group) = device.group.clone().filter(|g| !g.is_empty()) {
        return Ok(group);
    }
    let (group, model) = lookup_group(&st.http, device).await?;
    st.info(format!("„{}“: Gruppe {group} ermittelt.", device.label()));
    let id = device.id;
    let (g, m) = (group.clone(), model.clone());
    st.update_config(move |cfg| {
        if let Some(d) = cfg.devices.iter_mut().find(|d| d.id == id) {
            d.group = Some(g);
            d.model = m;
        }
    })?;
    Ok(group)
}

/// Fragt den aktuellen Zustand ab (MNetMonitorRequest).
pub async fn fetch_state(http: &reqwest::Client, device: &Device, group: &str) -> Result<DeviceState, String> {
    let url = mnet::controller_url(&device.host)?;
    let star = || Some("*".to_string());
    let request = Item {
        ec: ec_of(device),
        group: Some(group.to_string()),
        drive: star(),
        mode: star(),
        set_temp: star(),
        inlet_temp: star(),
        air_direction: star(),
        fan_speed: star(),
        ..Default::default()
    };
    let items = mnet::send(http, &url, mnet::CMD_GET, &[request]).await?;
    let item = items
        .iter()
        .find(|i| i.group.as_deref() == Some(group))
        .or_else(|| items.first())
        .ok_or_else(|| format!("Der Controller hat keinen Zustand für „{}“ geliefert.", device.label()))?;
    Ok(DeviceState {
        drive: item.drive.clone(),
        mode: item.mode.clone(),
        set_temp: parse_number(&item.set_temp),
        inlet_temp: parse_number(&item.inlet_temp),
        fan: item.fan_speed.clone(),
        air: item.air_direction.clone(),
        error: None,
        updated: Some(now()),
    })
}

fn validate(change: &Change) -> Result<(), String> {
    let check = |v: &Option<String>, valid: &[&str], what: &str| match v {
        Some(x) if !valid.contains(&x.as_str()) => Err(format!("Ungültiger Wert „{x}“ für {what}.")),
        _ => Ok(()),
    };
    check(&change.drive, VALID_DRIVES, "Ein/Aus")?;
    check(&change.mode, VALID_MODES, "Betriebsart")?;
    check(&change.fan, VALID_FANS, "Lüfterstufe")?;
    check(&change.air, VALID_AIRS, "Lamellen")?;
    if let Some(t) = change.temperature {
        if !(10.0..=35.0).contains(&t) {
            return Err(format!("Solltemperatur {t} °C liegt außerhalb des gültigen Bereichs."));
        }
    }
    Ok(())
}

/// Schaltet ein Gerät (MNetOperateRequest).
pub async fn operate(st: &AppState, device: &Device, change: &Change) -> Result<(), String> {
    validate(change)?;
    let group = ensure_group(st, device).await?;
    let url = mnet::controller_url(&device.host)?;
    let mut item = Item { ec: ec_of(device), group: Some(group), ..Default::default() };
    if change.drive.as_deref() == Some("OFF") {
        // Ausschalten: nur Drive senden – wie im Original.
        item.drive = Some("OFF".into());
    } else {
        item.drive = change.drive.clone();
        item.mode = change.mode.clone();
        item.set_temp = change.temperature.map(|t| format!("{t:.1}"));
        item.air_direction = change.air.clone();
        item.fan_speed = change.fan.clone();
    }
    if item.drive.is_none()
        && item.mode.is_none()
        && item.set_temp.is_none()
        && item.air_direction.is_none()
        && item.fan_speed.is_none()
    {
        return Ok(());
    }
    mnet::send(&st.http, &url, mnet::CMD_SET, &[item]).await?;
    st.info(format!("„{}“: {}", device.label(), describe_change(change)));
    Ok(())
}

pub fn describe_change(c: &Change) -> String {
    let mut parts = Vec::new();
    match c.drive.as_deref() {
        Some("ON") => parts.push("einschalten".to_string()),
        Some("OFF") => return "ausschalten".into(),
        _ => {}
    }
    if let Some(m) = &c.mode {
        parts.push(format!("Modus {}", mode_label(m)));
    }
    if let Some(t) = c.temperature {
        parts.push(format!("{} °C", format!("{t:.1}").replace('.', ",")));
    }
    if let Some(f) = &c.fan {
        parts.push(format!("Lüfter {}", fan_label(f)));
    }
    if let Some(a) = &c.air {
        parts.push(format!("Lamellen {}", air_label(a)));
    }
    if parts.is_empty() {
        "keine Änderung".into()
    } else {
        parts.join(", ")
    }
}

pub fn mode_label(mode: &str) -> &str {
    match mode {
        "COOL" => "Kühlen",
        "HEAT" => "Heizen",
        "AUTO" => "Automatik",
        "AUTOCOOL" => "Auto (Kühlen)",
        "AUTOHEAT" => "Auto (Heizen)",
        "DRY" => "Entfeuchten",
        "FAN" => "Lüften",
        other => other,
    }
}

pub fn fan_label(fan: &str) -> &str {
    match fan {
        "LOW" => "sehr niedrig",
        "MID1" => "niedrig",
        "MID2" => "hoch",
        "HIGH" => "sehr hoch",
        other => other,
    }
}

pub fn air_label(air: &str) -> &str {
    match air {
        "HORIZONTAL" => "horizontal",
        "MID1" => "leicht geneigt",
        "MID2" => "stark geneigt",
        "VERTICAL" => "vertikal",
        "SWING" => "schwenkend",
        other => other,
    }
}

/// Aktualisiert alle aktiven Geräte und benachrichtigt UI und Tray.
pub async fn update_all(app: &AppHandle) {
    let st = app.state::<AppState>();
    let devices: Vec<Device> = st.config().devices.into_iter().filter(|d| d.enabled).collect();
    for device in devices {
        let result = match ensure_group(&st, &device).await {
            Ok(group) => fetch_state(&st.http, &device, &group).await,
            Err(e) => Err(e),
        };
        let mut states = st.states.lock().unwrap();
        match result {
            Ok(state) => {
                let had_error = states.get(&device.id).map(|s| s.error.is_some()).unwrap_or(false);
                if had_error {
                    st.info(format!("„{}“ ist wieder erreichbar.", device.label()));
                }
                states.insert(device.id, state);
            }
            Err(e) => {
                let entry = states.entry(device.id).or_default();
                if entry.error.as_deref() != Some(e.as_str()) {
                    st.error(format!("„{}“: {e}", device.label()));
                }
                entry.error = Some(e);
                entry.updated = Some(now());
            }
        }
    }
    *st.last_update.lock().unwrap() = Some(now());
    notify(app);
}

/// Schickt den aktuellen Stand an die Oberfläche und aktualisiert das Tray.
pub fn notify(app: &AppHandle) {
    let _ = app.emit("snapshot", crate::commands::snapshot(app));
    tray::refresh(app);
}

/// Startet die periodische Abfrage. `st.refresh.notify_one()` löst sofort eine Runde aus.
pub fn start_polling(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            update_all(&app).await;
            let secs = {
                let st = app.state::<AppState>();
                let secs = st.config.lock().unwrap().settings.update_period_secs;
                secs.clamp(5, 3600) as u64
            };
            let st = app.state::<AppState>();
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(secs)) => {}
                _ = st.refresh.notified() => {
                    // kurze Pause, damit der Controller Schaltbefehle übernommen hat
                    tokio::time::sleep(Duration::from_millis(600)).await;
                }
            }
        }
    });
}
