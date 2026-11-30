# Copilot-Anweisungen für Climate-Tray 2

Lies zuerst `AGENTS.md` (Befehle, Aufbau, Regeln). Diese Datei ergänzt sie.

## Worum es geht

Climate-Tray 2 ist eine Desktop-App (Windows, macOS, Linux), die als Tray-/Menüleisten-Symbol läuft
und Mitsubishi-Electric-Klimageräte über den M-NET-Zentralcontroller (G-50, AG-150, AE-200 …) im
lokalen Netz steuert. Sie ersetzt die Java-App Climate-Tray 1.2.0.

Wichtige Rahmenbedingung: Der Controller spricht **unverschlüsseltes HTTP im Heimnetz** und hat kein CORS.
Deshalb läuft die gesamte Kommunikation im Rust-Backend (`reqwest`), nie im Webview.

## So arbeitest du in diesem Repo

- **Erst verstehen, dann ändern:** Bei Fragen zum Verhalten gilt `docs/SPEZIFIKATION.md`, beim Protokoll `docs/PROTOKOLL-MNET.md`.
- **Kleine, nachvollziehbare Änderungen.** Ein Pull Request = ein Thema.
- **Testen ohne Anlage:** `npm run mock` startet einen simulierten Controller (`tools/mock_controller.py`).
  Neue Protokollfunktionen zuerst im Mock nachbilden, dann im Backend umsetzen.
- **Tests:** Für jede neue Funktion in `mnet.rs`, `config.rs` oder `icon.rs` einen Unit-Test im `#[cfg(test)]`-Modul der Datei ergänzen.
- **UI-Änderungen:** Zustand liegt in Variablen in `ui/app.js`; gerendert wird über `render()` mit Template-Strings.
  Benutzertexte immer mit `esc()` escapen. Aktionen über `data-action`-Attribute und das `actions`-Objekt.
- **Daten zwischen UI und Backend:** JSON in `camelCase` (`#[serde(rename_all = "camelCase")]`).
- **Doku mitziehen:** Neue Funktionen in `README.md` und `docs/SPEZIFIKATION.md` ergänzen.

## Was du nicht tun sollst

- Keine Abhängigkeiten zu Cloud-Diensten, Telemetrie oder Tracking einbauen.
- Den Controller nicht aus dem Internet erreichbar machen oder Portfreigaben empfehlen.
- Keine Secrets, IP-Adressen oder echte Gerätedaten ins Repo schreiben.
- `tauri.conf.json` → `identifier` nicht ändern (sonst gehen Benutzereinstellungen verloren).

## Commit-Messages

Deutsch, Imperativ, kurz: `Preset-Reihenfolge per Drag & Drop`, `Fehlertext bei HTTP 404 präzisiert`.
