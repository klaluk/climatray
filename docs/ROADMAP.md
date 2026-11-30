# 🗺️ Roadmap – Issue-Vorlagen zum Kopieren

Jeder Abschnitt ist so formuliert, dass du ihn 1:1 als Issue anlegen und **Copilot** zuweisen kannst.

---

### ✨ Einstellungen der alten Java-Version importieren

Climate-Tray 1.2.0 speicherte Geräte und Presets über Java Preferences (Klasse `ClimateTrayPreferences`).
Übliche Ablageorte – den genauen Knotennamen zuerst auf einem Rechner mit alter Installation prüfen:
macOS `~/Library/Preferences/com.apple.java.util.prefs.plist`,
Windows Registry `HKCU\Software\JavaSoft\Prefs\…`, Linux `~/.java/.userPrefs/…/prefs.xml`.

- In den Optionen gibt es „📥 Alte Einstellungen übernehmen“.
- Gefundene Geräte (Host, EC, Adresse, Name) und Presets werden übernommen, Duplikate übersprungen.
- Ergebnis wird im Log und als Toast gemeldet.

### ✨ Zeitpläne für Presets

- Je Preset optional Wochentage + Uhrzeit (z. B. Mo–Fr 06:30 „Heizen 21 °C“).
- Ausführung durch das Backend, solange die App läuft; Eintrag im Log.
- Anzeige des nächsten geplanten Zeitpunkts in der Preset-Liste.

### ✨ Tastenkürzel

- Globales Kürzel (Standard ⌘⇧K / Strg+Umschalt+K) blendet das Fenster ein/aus, in den Optionen änderbar.
- Über `tauri-plugin-global-shortcut`.

### ✨ Benachrichtigungen

- Systembenachrichtigung, wenn ein Gerät nicht mehr erreichbar ist bzw. wieder erreichbar wird (abschaltbar).
- Über `tauri-plugin-notification`.

### ✨ Automatische Updates

- `tauri-plugin-updater` mit Update-Quelle GitHub Releases; Signaturschlüssel als Repository-Secret.
- In den Optionen „Nach Updates suchen“.

### ✨ Kleine REST-Schnittstelle im Heimnetz (für Kurzbefehle/Home Assistant)

- Optional aktivierbar, nur `127.0.0.1` oder LAN, mit Token.
- `GET /api/geraete`, `POST /api/presets/{id}/anwenden`.
- Ermöglicht Apple-Kurzbefehle („Hey Siri, Büro kühlen“).

### 🔧 Code-Signatur macOS / Windows

- macOS: Apple-Developer-ID + Notarisierung über Secrets `APPLE_CERTIFICATE`, `APPLE_ID`, … in `build.yml`.
- Windows: Code-Signing-Zertifikat. Entfernt die Warnungen beim ersten Start.
