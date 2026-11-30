# 📘 Climate-Tray 2 – Spezifikation

Diese Spezifikation beschreibt **was** die App tut, so vollständig, dass sie sich mit GitHub Copilot
(oder einem anderen Agenten) von Grund auf nachbauen lässt. Das **Wie** steht in `AGENTS.md` und im Code.
Protokolldetails: [`PROTOKOLL-MNET.md`](PROTOKOLL-MNET.md).

## 1. Ziel und Rahmen

| | |
|---|---|
| Zweck | Mitsubishi-Electric-Klimageräte aus dem Tray (Windows/Linux) bzw. der Menüleiste (macOS) steuern |
| Ersetzt | Climate-Tray 1.2.0 (Java 8/Swing, GPL v3, © Manfred Hantschel) |
| Plattformen | Windows 10/11, macOS 11+ (Intel und Apple Silicon), Linux mit AppIndicator |
| Technik | Tauri 2, Rust-Backend, Oberfläche in HTML/CSS/JS ohne Framework |
| Netzwerk | nur lokales Netz, HTTP zum Controller, keine Cloud, keine Telemetrie |
| Sprache | Deutsch |
| Lizenz | GPL-3.0-or-later |

## 2. Begriffe

- **Controller:** Mitsubishi-Zentralsteuerung im Heimnetz (z. B. AE-200), erreichbar per IP/Hostname.
- **Gerät:** ein Innengerät, adressiert über **M-NET-Adresse** und optional **EC** (Erweiterungscontroller 1–3).
- **Gruppe:** interne Nummer des Controllers; die App ermittelt sie selbst aus der Adresse.
- **Preset:** gespeicherte Teil-Einstellung (z. B. „Kühlen 22 °C“), die auf ein oder mehrere Geräte angewendet wird.

## 3. Funktionen

### F1 – Tray-Icon (Muss)

- 64 × 64 px RGBA, zur Laufzeit gerendert: Kreis in der Farbe der Betriebsart, darauf eine zweistellige Zahl.
- Farbe: Kühlen `#A8D0F5`, Heizen `#F7C1A1`, Auto `#CDBDF2`, Trocknen `#F3E2A0`, Lüften `#B5E3CF`, aus `#DDE2E8`.
- Zahl: **eingeschaltet** → Solltemperatur, **ausgeschaltet** → Raumtemperatur; gerundet; in °F umgerechnet, wenn eingestellt; `--` ohne Wert.
- Roter Punkt oben rechts bei Verbindungsfehler.
- Gezeigt wird das in den Optionen gewählte Gerät, sonst das erste aktive.
- Tooltip: eine Zeile pro aktivem Gerät („Wohnzimmer: Kühlen 22,0 °C · Raum 24,5 °C“), max. 120 Zeichen.

### F2 – Tray-Menü (Muss)

Rechtsklick (Linux: jeder Klick): „Climate-Tray öffnen“, Untermenü „Preset anwenden“ mit allen Presets,
„Alle einschalten“, „Alle ausschalten“, „Jetzt aktualisieren“, „Beenden“. Menü wird nach jeder Preset-Änderung neu aufgebaut.

### F3 – Popover-Fenster (Muss)

- Linksklick aufs Tray-Icon blendet ein rahmenloses Fenster (400 × 620 px) ein bzw. aus, positioniert am Tray
  (macOS: unterhalb der Menüleiste, Windows: oberhalb der Taskleiste).
- Schließt bei Fokusverlust (abschaltbar), bei Esc und über ✕. Schließen beendet die App nicht.
- Kein Dock-/Taskleisten-Symbol. Beim ersten Start ohne Geräte öffnet es sich zentriert.
- Zweiter Programmstart öffnet nur das Fenster der laufenden Instanz.
- Navigation unten: 🏠 Übersicht · ⭐ Presets · 🔧 Geräte · ⚙️ Optionen · 📜 Log.
- Kopfzeile: Name, Status („Aktualisiert um 12:34:56“ / „⚠️ 1 von 3 nicht erreichbar“), 🔄 Aktualisieren, ✕.

### F4 – Übersicht (Muss)

- Oben „Schnellwahl“: alle Presets als Chips, Klick wendet an.
- Pro aktivem Gerät eine Karte: Name, Betriebsart/Modell, Ein/Aus-Schalter,
  Kacheln „🌡️ Raum“ und „🎯 Soll“ (mit − / + in 0,5-°C-Schritten, begrenzt nach Betriebsart),
  Segmente Betriebsart (Kühlen, Heizen, Auto, Trocknen, Lüften), Lüfterstufe 1–4, Lamellen (Horiz., Leicht, Stark, Vert., Swing).
- Bedienelemente sind bei ausgeschaltetem Gerät gedimmt; Betriebsart wählen schaltet das Gerät ein.
- Änderungen werden **sofort angezeigt** und nach 700 ms Ruhe gebündelt gesendet (Ein/Aus sofort).
  Bis der nächste Abfragezyklus den neuen Zustand bestätigt, bleibt die lokale Anzeige stehen.
- Fehler erscheinen als roter Hinweis auf der Karte.

### F5 – Presets (Muss)

- Felder: Name (Pflicht), Symbol (Emoji aus fester Auswahl), Ein/Aus, Betriebsart, Solltemperatur, Lüfter, Lamellen
  – jeweils mit „unverändert“; Geräteauswahl (leer = alle aktiven Geräte).
- Anlegen, bearbeiten, löschen (Zwei-Klick-Bestätigung), Reihenfolge ↑/↓, anwenden.
- Beim ersten Start vorhanden: „❄️ Kühlen 22 °C“, „🔥 Heizen 21 °C“, „🌙 Nacht – leise“, „⏻ Alles aus“.
- Anwenden: für jedes Zielgerät ein `setRequest`; Fehler je Gerät sammeln und melden.

### F6 – Geräte (Muss)

- Felder: Name, Controller-Adresse (Pflicht), Geräteadresse 1–250, EC (nicht verwendet/1/2/3), Montage (hängend/stehend), aktiv.
- Neues Gerät übernimmt Controller-Adresse und EC des zuletzt angelegten.
- **Verbindungstest** mit drei Schritten und ✅/❌ je Schritt: Controller-Adresse → Controller erreicht & Gerät gefunden (Gruppe, Modell) → Zustand abgefragt.

### F7 – Optionen (Muss)

Abfrage-Intervall (5–3600 s, Standard 60), Einheit °C/°F (nur Anzeige), Gerät fürs Tray-Icon,
„Mit dem System starten“ (Autostart), „Bei Fokusverlust ausblenden“, Über-Box mit GPL-Hinweis, „Climate-Tray beenden“.

### F8 – Log (Muss)

Max. 500 Einträge, neueste zuerst, Stufen info/warn/error, Zeitstempel `TT.MM.JJJJ HH:MM:SS`, „Leeren“.
Protokolliert: Start, Schaltvorgänge, ermittelte Gruppen, Fehler (nur bei Änderung, nicht bei jedem Zyklus), Wiedererreichbarkeit.

### F9 – Abfrage (Muss)

Hintergrundschleife: alle aktiven Geräte nacheinander abfragen, dann UI (Event `snapshot`) und Tray aktualisieren,
dann Intervall warten – vorzeitig fortsetzen, wenn eine Aktualisierung angefordert wurde (600 ms Verzögerung nach Schaltbefehlen).

## 4. Datenmodell (`config.json`)

Ablage im App-Config-Ordner (`identifier` = `io.github.climatetray.desktop`). Atomar schreiben (tmp + rename);
bei kaputter Datei Sicherung `config.json.defekt` anlegen und mit Standardwerten starten.

```json
{
  "version": 1,
  "devices": [{ "id": "uuid", "name": "Wohnzimmer", "host": "192.168.1.50", "ec": "", "address": 1,
                "installation": "HANGING", "enabled": true, "group": "1", "model": "PKFY-P25VBM" }],
  "presets": [{ "id": "uuid", "name": "Kühlen 22 °C", "emoji": "❄️", "drive": "ON", "mode": "COOL",
                "temperature": 22.0, "fan": null, "air": null, "deviceIds": [] }],
  "settings": { "updatePeriodSecs": 60, "temperatureUnit": "C", "trayDevice": null, "hideOnBlur": true }
}
```

## 5. Schnittstelle UI ↔ Backend (Tauri-Commands)

| Command | Parameter | Rückgabe |
|---|---|---|
| `get_snapshot` | – | `Snapshot { config, states, lastUpdate, version, autostart, platform }` |
| `refresh` | – | – |
| `save_device` / `delete_device` | `device` / `id` | `Snapshot` |
| `save_preset` / `delete_preset` / `move_preset` | `preset` / `id` / `id, delta` | `Snapshot` |
| `apply_preset` | `id` | Erfolgsmeldung |
| `adjust` | `deviceId, change { drive, mode, temperature, fan, air }` | – |
| `test_device` | `device` | `[{ title, ok, detail }]` |
| `save_settings` | `settings, autostart` | `Snapshot` |
| `get_log` / `clear_log` | – | `[{ time, level, message }]` |
| `hide_window` / `quit` | – | – |

Event Backend → UI: `snapshot` (Payload `Snapshot`) nach jedem Abfragezyklus und jeder Konfigurationsänderung.
`states` ist eine Map Geräte-ID → `{ drive, mode, setTemp, inletTemp, fan, air, error, updated }`.

## 6. Design

Pastellblau als Leitfarbe, weiße Karten (Radius 16 px, weicher Schatten), Systemschrift, Emojis als Symbole,
Segment-Schalter statt Dropdowns in der Übersicht, Toasts für Rückmeldungen. Siehe `docs/screenshots.png`.

## 7. Abnahmekriterien

1. Mit `npm run mock` und Geräten an Adresse 1–3 zeigt die Übersicht drei Karten mit Werten; Adresse 9 zeigt eine Fehlermeldung.
2. Klick auf „Heizen“ sendet `setRequest` mit `Drive="ON" Mode="HEAT"`; zweimal „+“ erhöht die Solltemperatur um 1,0 °C.
3. Ein Preset aus dem Tray-Menü schaltet alle zugeordneten Geräte.
4. Der Verbindungstest zeigt bei richtiger Adresse drei ✅, bei falscher IP ❌ im zweiten Schritt.
5. Nach Neustart sind Geräte, Presets und Optionen erhalten.
6. `cargo test --lib` grün, Build ohne Warnungen, Installer für alle drei Plattformen über `.github/workflows/build.yml`.
