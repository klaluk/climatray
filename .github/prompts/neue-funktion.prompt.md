---
description: "Neue Funktion in Climate-Tray umsetzen (Backend + UI + Doku + Tests)"
agent: agent
---

Setze in Climate-Tray 2 folgende Funktion um:

> ${input:funktion:Beschreibe die gewünschte Funktion}

Vorgehen:

1. Lies [AGENTS.md](../../AGENTS.md) und die betroffenen Kapitel in [SPEZIFIKATION.md](../../docs/SPEZIFIKATION.md).
2. Schreib mir zuerst einen kurzen Plan (betroffene Dateien, neue Commands/Felder, Risiken) und warte auf meine Freigabe.
3. Umsetzen:
   - Backend in `src-tauri/src/` – neue Commands in `lib.rs` registrieren, Konfigurationsfelder mit `#[serde(default)]`, damit alte `config.json` weiter lädt.
   - Oberfläche in `ui/` – Pastell-Design, deutsche Texte, Emojis, `esc()` für Benutzertexte.
   - Braucht es neue Controller-Funktionen, zuerst `tools/mock_controller.py` erweitern.
4. Tests ergänzen, `cd src-tauri && cargo test --lib` und `cargo build` ohne Warnungen.
5. `README.md` (Funktionsliste) und `docs/SPEZIFIKATION.md` aktualisieren.
6. Fasse am Ende zusammen, was sich für den Benutzer ändert und wie ich es mit `npm run mock` ausprobiere.
