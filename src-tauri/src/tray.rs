//! Tray-Icon, Tray-Menü und Popover-Fenster.

use crate::config::Change;
use crate::icon;
use crate::service;
use crate::state::AppState;
use std::time::{Duration, Instant};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Runtime, WebviewWindow, Wry};
use tauri_plugin_positioner::{Position, WindowExt};

pub const TRAY_ID: &str = "climate-tray";

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let st = app.state::<AppState>();
    let cfg = st.config();
    let menu = Menu::new(app)?;
    menu.append(&MenuItem::with_id(app, "open", "🌡️  Climate-Tray öffnen", true, None::<&str>)?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;

    if cfg.presets.is_empty() {
        menu.append(&MenuItem::with_id(app, "noop", "Keine Presets angelegt", false, None::<&str>)?)?;
    } else {
        let presets = Submenu::with_id(app, "presets", "⭐  Preset anwenden", true)?;
        for p in &cfg.presets {
            let label = format!("{}  {}", p.emoji, if p.name.is_empty() { "Preset" } else { &p.name });
            presets.append(&MenuItem::with_id(app, format!("preset:{}", p.id), label, true, None::<&str>)?)?;
        }
        menu.append(&presets)?;
    }

    menu.append(&MenuItem::with_id(app, "all_on", "▶️  Alle einschalten", !cfg.devices.is_empty(), None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "all_off", "⏹️  Alle ausschalten", !cfg.devices.is_empty(), None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "refresh", "🔄  Jetzt aktualisieren", true, None::<&str>)?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(app, "quit", "Beenden", true, None::<&str>)?)?;
    Ok(menu)
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_menu(app)?;
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(Image::new_owned(icon::render(None, false), icon::SIZE, icon::SIZE))
        .tooltip("Climate-Tray")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| handle_menu(app, event.id().as_ref()))
        .on_tray_icon_event(|tray, event| {
            tauri_plugin_positioner::on_tray_event(tray.app_handle(), &event);
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                toggle_window(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

/// Menü neu aufbauen (z. B. nach Änderung der Presets).
pub fn rebuild_menu(app: &AppHandle) {
    if let (Some(tray), Ok(menu)) = (app.tray_by_id(TRAY_ID), build_menu(app)) {
        let _ = tray.set_menu(Some(menu));
    }
}

/// Icon und Tooltip an den aktuellen Zustand anpassen.
pub fn refresh(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else { return };
    let st = app.state::<AppState>();
    let cfg = st.config();
    let states = st.states.lock().unwrap().clone();
    let fahrenheit = cfg.settings.temperature_unit == "F";

    let shown = cfg.tray_device().and_then(|d| states.get(&d.id));
    let _ = tray.set_icon(Some(Image::new_owned(icon::render(shown, fahrenheit), icon::SIZE, icon::SIZE)));

    let fmt = |v: f64| {
        let v = if fahrenheit { v * 9.0 / 5.0 + 32.0 } else { v };
        format!("{v:.1}").replace('.', ",") + if fahrenheit { " °F" } else { " °C" }
    };
    let mut lines = Vec::new();
    for d in cfg.devices.iter().filter(|d| d.enabled) {
        let line = match states.get(&d.id) {
            Some(s) if s.error.is_some() => format!("{}: ⚠️ nicht erreichbar", d.label()),
            Some(s) if s.is_on() => format!(
                "{}: {} {}{}",
                d.label(),
                service::mode_label(s.mode.as_deref().unwrap_or("?")),
                s.set_temp.map(fmt).unwrap_or_default(),
                s.inlet_temp.map(|t| format!(" · Raum {}", fmt(t))).unwrap_or_default()
            ),
            Some(s) => format!(
                "{}: aus{}",
                d.label(),
                s.inlet_temp.map(|t| format!(" · Raum {}", fmt(t))).unwrap_or_default()
            ),
            None => format!("{}: wird geladen …", d.label()),
        };
        lines.push(line);
    }
    let mut tooltip = if lines.is_empty() { "Climate-Tray – noch kein Gerät eingerichtet".to_string() } else { lines.join("\n") };
    // Windows begrenzt Tooltips auf 127 Zeichen.
    if tooltip.chars().count() > 120 {
        tooltip = tooltip.chars().take(119).collect::<String>() + "…";
    }
    let _ = tray.set_tooltip(Some(tooltip));
}

fn main_window<R: Runtime>(app: &AppHandle<R>) -> Option<WebviewWindow<R>> {
    app.get_webview_window("main")
}

pub fn show_window(app: &AppHandle, centered: bool) {
    let Some(w) = main_window(app) else { return };
    if centered {
        let _ = w.center();
    }
    let _ = w.show();
    let _ = w.unminimize();
    let _ = w.set_focus();
}

fn toggle_window(app: &AppHandle) {
    let Some(w) = main_window(app) else { return };
    if w.is_visible().unwrap_or(false) {
        let _ = w.hide();
        return;
    }
    // Klick aufs Tray-Icon hat das Fenster gerade erst durch Fokusverlust geschlossen.
    let st = app.state::<AppState>();
    let recently_hidden = st
        .last_hide
        .lock()
        .unwrap()
        .map(|t| t.elapsed() < Duration::from_millis(300))
        .unwrap_or(false);
    if recently_hidden {
        return;
    }
    #[cfg(target_os = "macos")]
    let pos = Position::TrayCenter;
    #[cfg(not(target_os = "macos"))]
    let pos = Position::TrayBottomCenter;
    if w.move_window(pos).is_err() {
        let _ = w.move_window(Position::BottomRight);
    }
    let _ = w.show();
    let _ = w.set_focus();
}

pub fn on_blur(window: &tauri::Window) {
    let app = window.app_handle();
    let st = app.state::<AppState>();
    if !st.config.lock().unwrap().settings.hide_on_blur {
        return;
    }
    if window.is_visible().unwrap_or(false) {
        *st.last_hide.lock().unwrap() = Some(Instant::now());
        let _ = window.hide();
    }
}

fn handle_menu(app: &AppHandle, id: &str) {
    match id {
        "open" => show_window(app, false),
        "quit" => app.exit(0),
        "refresh" => app.state::<AppState>().refresh.notify_one(),
        "all_on" | "all_off" => {
            let drive = if id == "all_on" { "ON" } else { "OFF" };
            let change = Change { drive: Some(drive.into()), ..Default::default() };
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let st = app.state::<AppState>();
                let devices: Vec<_> = st.config().devices.into_iter().filter(|d| d.enabled).collect();
                for d in devices {
                    if let Err(e) = service::operate(&st, &d, &change).await {
                        st.error(format!("„{}“: {e}", d.label()));
                    }
                }
                st.refresh.notify_one();
            });
        }
        other => {
            if let Some(preset_id) = other.strip_prefix("preset:") {
                let app = app.clone();
                let preset_id = preset_id.to_string();
                tauri::async_runtime::spawn(async move {
                    if let Ok(uuid) = preset_id.parse() {
                        let _ = crate::commands::apply_preset_internal(&app, uuid).await;
                    }
                });
            }
        }
    }
}
