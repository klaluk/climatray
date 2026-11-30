//! Climate-Tray 2 – Tauri-Neuauflage von Climate-Tray 1.2.0 (© 2015–2018 Manfred Hantschel).
//!
//! Dieses Programm ist freie Software unter der GNU General Public License v3 oder später.
//! Geändert 2026: Neuimplementierung in Rust/Tauri mit neuer Oberfläche.

mod commands;
mod config;
mod icon;
mod mnet;
mod service;
mod state;
mod tray;

use tauri::{Manager, WindowEvent};

pub fn run() {
    tauri::Builder::default()
        // Zweiter Start öffnet nur das Fenster der laufenden Instanz.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_window(app, false);
        }))
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .plugin(tauri_plugin_positioner::init())
        .setup(|app| {
            // macOS: reine Menüleisten-App ohne Dock-Symbol.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let config_path = app.path().app_config_dir()?.join("config.json");
            let state = state::AppState::load(config_path);
            let first_run = state.config.lock().unwrap().devices.is_empty();
            app.manage(state);

            tray::create(app.handle())?;
            service::start_polling(app.handle().clone());

            if first_run {
                tray::show_window(app.handle(), true);
            }
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
            }
            WindowEvent::Focused(false) => tray::on_blur(window),
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::refresh,
            commands::save_device,
            commands::delete_device,
            commands::save_preset,
            commands::delete_preset,
            commands::move_preset,
            commands::apply_preset,
            commands::adjust,
            commands::test_device,
            commands::save_settings,
            commands::get_log,
            commands::clear_log,
            commands::hide_window,
            commands::quit,
        ])
        .run(tauri::generate_context!())
        .expect("Climate-Tray konnte nicht gestartet werden");
}
