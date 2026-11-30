---
description: "Fehler aus dem Climate-Tray-Log analysieren und beheben"
agent: agent
---

In Climate-Tray 2 tritt folgendes Problem auf:

> ${input:problem:Was passiert? (Log-Einträge aus dem 📜-Tab hier einfügen)}

Vorgehen:

1. Ordne die Meldung der Stelle im Code zu (Fehlertexte stehen in `src-tauri/src/mnet.rs`, `service.rs`, `commands.rs`).
2. Prüfe anhand von [PROTOKOLL-MNET.md](../../docs/PROTOKOLL-MNET.md), ob es ein Konfigurationsproblem
   (Adresse, EC, Geräteadresse, Firewall) oder ein Fehler in der App ist. Ist es Konfiguration: erkläre mir in
   einfachen Worten, was ich einstellen muss – ändere dann keinen Code.
3. Ist es ein App-Fehler: stelle ihn zuerst mit `tools/mock_controller.py` nach (Mock bei Bedarf erweitern),
   schreib einen Test, der rot ist, und behebe den Fehler dann.
4. `cargo test --lib` und `cargo build` ausführen, Ergebnis kurz zusammenfassen.
