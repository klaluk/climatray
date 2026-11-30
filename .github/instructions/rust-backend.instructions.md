---
applyTo: "src-tauri/**/*.rs"
---

# Rust-Backend

- Tauri **2.x** API verwenden (nicht 1.x): `tauri::tray::TrayIconBuilder`, `tauri::menu::*`, `app.state::<AppState>()`, `Emitter::emit`.
- Async nur über `tauri::async_runtime::spawn`; `tokio` ist mit den Features `sync`, `time`, `macros`, `rt` eingebunden.
- Gemeinsamer Zustand: `AppState` in `state.rs` (std-`Mutex`). Locks kurz halten und **niemals über `.await`** halten.
- Konfiguration ändern ausschließlich über `state.update_config(|cfg| …)` – das speichert automatisch.
- Nach Zustandsänderungen `service::notify(&app)` aufrufen (aktualisiert UI per Event `snapshot` und das Tray-Icon);
  nach Preset-Änderungen zusätzlich `tray::rebuild_menu(&app)`.
- Neue Abfrage sofort auslösen: `state.refresh.notify_one()`.
- Fehlertexte auf Deutsch, für Laien verständlich, mit Hinweis auf die wahrscheinliche Ursache
  (Vorbild: die Meldungen in `mnet::send`).
- Protokollwerte als `String` behandeln; Validierung zentral in `service::validate`.
- Formatieren mit `cargo fmt`, keine `unwrap()` auf Netzwerk- oder Dateioperationen.
