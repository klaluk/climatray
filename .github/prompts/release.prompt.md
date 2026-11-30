---
description: "Neue Version von Climate-Tray vorbereiten"
agent: agent
---

Bereite Version **${input:version:2.1.0}** vor:

1. Versionsnummer an allen drei Stellen setzen: `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`.
2. `cd src-tauri && cargo build` ausführen, damit `Cargo.lock` mitzieht; `cargo test --lib` muss grün sein.
3. In `CHANGELOG.md` (anlegen, falls nicht vorhanden) einen Abschnitt für die Version mit den Änderungen seit dem
   letzten Tag ergänzen – auf Deutsch, für Anwender formuliert.
4. Commit „Version ${input:version} vorbereitet“.
5. Sag mir danach, dass ich unter **Actions → Build Climate-Tray → Run workflow** den Build starte
   (oder den Tag `v${input:version}` pushe) und den Release-Entwurf unter **Releases** veröffentliche.
