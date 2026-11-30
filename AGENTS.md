# AGENTS.md – Climate-Tray 2

Tray-/Menüleisten-App zur Steuerung von Mitsubishi-Electric-Klimageräten über einen
M-NET-Zentralcontroller. Tauri 2 (Rust-Backend) + Oberfläche in reinem HTML/CSS/JS.

## Befehle

| Zweck | Befehl | Dauer |
|---|---|---|
| Abhängigkeiten | `npm install` | < 1 min |
| Tests (Protokoll, Icon) | `cd src-tauri && cargo test --lib` | erstes Mal 3–5 min, danach < 30 s |
| Kompilieren prüfen | `cd src-tauri && cargo build` | erstes Mal 3–5 min |
| App starten (Dev) | `npm run dev` | braucht eine grafische Oberfläche |
| Installer bauen | `npm run build` | 5–10 min |
| Test-Controller | `npm run mock` → `127.0.0.1:8080`, Geräteadressen 1–3 | sofort |

Linux braucht Systempakete: `libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev`.

## Aufbau

- `src-tauri/src/mnet.rs` – M-NET-XML-Protokoll (reine Funktionen + `send`). **Protokoll-Referenz: `docs/PROTOKOLL-MNET.md`.**
- `src-tauri/src/service.rs` – Gruppe ermitteln, Zustand abfragen, schalten, Polling-Schleife.
- `src-tauri/src/commands.rs` – alle `#[tauri::command]`s, die die UI per `invoke` aufruft.
- `src-tauri/src/tray.rs` – Tray-Icon, Tray-Menü, Popover-Fenster.
- `src-tauri/src/icon.rs` – rendert das Tray-Icon als RGBA (keine Bildbibliothek).
- `src-tauri/src/config.rs` – persistente JSON-Konfiguration; `state.rs` – Laufzeitzustand und Log.
- `ui/` – `index.html`, `styles.css`, `app.js` (kein Bundler, kein Framework, `window.__TAURI__`).
- Vollständige fachliche Spezifikation: `docs/SPEZIFIKATION.md`.

## Regeln

1. **Sprache:** Oberfläche, Fehlermeldungen, Log, Doku und Commit-Messages auf **Deutsch** (korrekte Rechtschreibung, „ß“, typografische Anführungszeichen „…“). Code-Bezeichner auf Englisch.
2. **Kein Framework in `ui/`** – kein React/Vue/Bundler, keine CDN-Skripte (CSP erlaubt nur `'self'`).
3. **Design:** sanfte Pastelltöne (Pastellblau als Leitfarbe), klare moderne Optik, Emojis als Icons. Farben nur über CSS-Variablen in `ui/styles.css`.
4. **Protokoll nicht raten.** Neue M-NET-Attribute nur aufnehmen, wenn sie in `docs/PROTOKOLL-MNET.md` dokumentiert sind; Werte vom Controller als `String` durchreichen, unbekannte Werte nicht verwerfen.
5. **Keine Panics im Laufzeitpfad:** Fehler als `Result<_, String>` mit verständlicher deutscher Meldung zurückgeben und ins Log schreiben.
6. **Mutex nie über `.await` halten.** Config vorher mit `state.config()` klonen.
7. Neue Commands immer in `lib.rs` → `generate_handler!` eintragen.
8. Nach jeder Änderung: `cargo test --lib` muss grün sein, `cargo build` ohne Warnungen.
9. Lizenz **GPL-3.0-or-later** beibehalten; Hinweis auf das Original (Manfred Hantschel) nicht entfernen.
