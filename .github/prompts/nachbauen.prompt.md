---
description: "Climate-Tray 2 Schritt für Schritt aus der Spezifikation neu aufbauen"
agent: agent
---

Du baust **Climate-Tray 2** anhand von [SPEZIFIKATION.md](../../docs/SPEZIFIKATION.md) und
[PROTOKOLL-MNET.md](../../docs/PROTOKOLL-MNET.md) neu auf. Halte dich an [AGENTS.md](../../AGENTS.md).

Zielordner: `${input:zielordner:rebuild}` (der bestehende Code bleibt unverändert und dient nur als Referenz,
wenn du nicht weiterkommst).

Arbeite in diesen Etappen und **halte nach jeder Etappe an**, zeig mir kurz das Ergebnis und warte auf mein „weiter“:

1. **Gerüst:** Tauri-2-Projekt (`package.json`, `src-tauri/Cargo.toml`, `tauri.conf.json`, `capabilities/default.json`), leere `ui/index.html`. `cargo build` muss laufen.
2. **Protokoll:** `mnet.rs` mit `controller_url`, `build_packet`, `parse_response`, `send` + Unit-Tests aus den Beispielen der Protokoll-Referenz.
3. **Konfiguration & Zustand:** `config.rs`, `state.rs` gemäß Datenmodell (Kapitel 4).
4. **Service & Polling:** `service.rs` (Gruppe ermitteln, Zustand abfragen, schalten, Schleife).
5. **Tray:** `icon.rs` (F1) und `tray.rs` (F2, F3).
6. **Commands:** alle Commands aus Kapitel 5, registriert in `lib.rs`.
7. **Oberfläche:** `ui/` mit F4–F8 im Pastell-Design (Kapitel 6).
8. **Abnahme:** Kriterien aus Kapitel 7 mit `npm run mock` durchgehen und Ergebnis als Checkliste melden.

Regeln: Deutsch in UI und Meldungen, keine zusätzlichen Frameworks, nach jeder Etappe `cargo test --lib` und `cargo build`.
