# 🤖 Copilot-Auftrag: Climate-Tray 2 entwickeln

> **So verwendest du diese Datei mit Copilot**
>
> **Copilot CLI (Terminal):** Im Repo-Ordner `copilot` starten, mit `/agent` den Agenten **climate-tray** wählen und eingeben:
> `Lies @docs/COPILOT-AUFTRAG.md vollständig und beginne mit Etappe 1. Halte nach jeder Etappe an.`
>
> **Copilot Coding Agent (github.com):** Auf github.com/copilot/agents das Repo `klaluk/climatray` wählen
> (oder ein Issue anlegen und **Copilot** zuweisen) und schreiben:
> `Setze docs/COPILOT-AUFTRAG.md um. Arbeite die Etappen der Reihe nach ab und liefere das Ergebnis als Pull Request.`
>
> In einem **leeren** Repo diese Datei vorher als `docs/COPILOT-AUFTRAG.md` hochladen.

---

## 1. Deine Rolle und dein Auftrag

Du bist ein erfahrener Rust- und Tauri-Entwickler. Baue **Climate-Tray 2**: eine Tray-/Menüleisten-App für
Windows, macOS und Linux, die Mitsubishi-Electric-Klimageräte über den M-NET-Zentralcontroller im Heimnetz steuert.
Sie ersetzt die Java-App Climate-Tray 1.2.0 (© 2015–2018 Manfred Hantschel, GPL v3).

- **Technik:** Tauri 2, Rust-Backend, Oberfläche in reinem HTML/CSS/JavaScript ohne Framework und ohne Build-Schritt.
- **Sprache:** Oberfläche, Meldungen, Log, Doku und Commits auf Deutsch (korrekte Rechtschreibung, „…“-Anführungszeichen). Code-Bezeichner auf Englisch.
- **Design:** sanfte Pastelltöne mit Pastellblau als Leitfarbe, klar und modern, Emojis als Symbole.
- **Lizenz:** GPL-3.0-or-later, Hinweis auf das Original in der App (Über-Box) und in `NOTICE.md`.

Arbeite **in Etappen** (Kapitel 5). Nach jeder Etappe: kompilieren, testen, kurz berichten und einen eigenen Commit anlegen.
Im interaktiven Modus (Copilot CLI) danach **auf „weiter“ warten**; als Coding Agent ohne Pause bis zum Pull Request durcharbeiten.
Wenn etwas in diesem Auftrag unklar ist, frag nach, statt zu raten – besonders beim Protokoll.

---

## 2. Verbindliche Regeln

1. Die gesamte Kommunikation mit dem Controller läuft im **Rust-Backend** (`reqwest`, rustls, ohne System-Proxy) – nie im Webview (kein CORS, unverschlüsseltes HTTP).
2. **Kein Framework in `ui/`** – kein React/Vue/Bundler, keine CDN-Skripte oder Web-Fonts (CSP: nur `'self'`).
3. Protokollwerte als `String` durchreichen; unbekannte Werte nicht verwerfen. Neue Attribute nur gemäß Kapitel 4.
4. Keine Panics im Laufzeitpfad: Fehler als `Result<_, String>` mit verständlicher deutscher Meldung, zusätzlich ins Log.
5. Gemeinsamer Zustand in einem `AppState` mit std-`Mutex`; **Locks nie über `.await` halten**.
6. Konfiguration als JSON im App-Config-Ordner, atomar speichern (tmp + rename), neue Felder immer mit `#[serde(default)]`.
7. Alle Commands in `lib.rs` → `generate_handler!` registrieren; UI ↔ Backend in `camelCase`.
8. Nach jeder Etappe: `cd src-tauri && cargo test --lib` grün, `cargo build` ohne Warnungen.
9. Keine Cloud-Dienste, keine Telemetrie, keine Portfreigaben empfehlen, keine echten IP-Adressen ins Repo.
10. Tauri-**2**-API verwenden (`tauri::tray::TrayIconBuilder`, `tauri::menu::*`, `Emitter::emit`), nicht 1.x.

**Plugins:** `tauri-plugin-positioner` (Feature `tray-icon`), `tauri-plugin-autostart`, `tauri-plugin-single-instance`.
**Crates:** `serde`, `serde_json`, `reqwest` (rustls), `quick-xml`, `uuid`, `tokio` (sync, time, macros, rt), `chrono`.

---

## 3. Fachliche Spezifikation

Diese Spezifikation beschreibt, **was** die App tut. Protokolldetails stehen in Kapitel 4.

### 1. Ziel und Rahmen

| | |
|---|---|
| Zweck | Mitsubishi-Electric-Klimageräte aus dem Tray (Windows/Linux) bzw. der Menüleiste (macOS) steuern |
| Ersetzt | Climate-Tray 1.2.0 (Java 8/Swing, GPL v3, © Manfred Hantschel) |
| Plattformen | Windows 10/11, macOS 11+ (Intel und Apple Silicon), Linux mit AppIndicator |
| Technik | Tauri 2, Rust-Backend, Oberfläche in HTML/CSS/JS ohne Framework |
| Netzwerk | nur lokales Netz, HTTP zum Controller, keine Cloud, keine Telemetrie |
| Sprache | Deutsch |
| Lizenz | GPL-3.0-or-later |

### 2. Begriffe

- **Controller:** Mitsubishi-Zentralsteuerung im Heimnetz (z. B. AE-200), erreichbar per IP/Hostname.
- **Gerät:** ein Innengerät, adressiert über **M-NET-Adresse** und optional **EC** (Erweiterungscontroller 1–3).
- **Gruppe:** interne Nummer des Controllers; die App ermittelt sie selbst aus der Adresse.
- **Preset:** gespeicherte Teil-Einstellung (z. B. „Kühlen 22 °C“), die auf ein oder mehrere Geräte angewendet wird.

### 3. Funktionen

#### F1 – Tray-Icon (Muss)

- 64 × 64 px RGBA, zur Laufzeit gerendert: Kreis in der Farbe der Betriebsart, darauf eine zweistellige Zahl.
- Farbe: Kühlen `#A8D0F5`, Heizen `#F7C1A1`, Auto `#CDBDF2`, Trocknen `#F3E2A0`, Lüften `#B5E3CF`, aus `#DDE2E8`.
- Zahl: **eingeschaltet** → Solltemperatur, **ausgeschaltet** → Raumtemperatur; gerundet; in °F umgerechnet, wenn eingestellt; `--` ohne Wert.
- Roter Punkt oben rechts bei Verbindungsfehler.
- Gezeigt wird das in den Optionen gewählte Gerät, sonst das erste aktive.
- Tooltip: eine Zeile pro aktivem Gerät („Wohnzimmer: Kühlen 22,0 °C · Raum 24,5 °C“), max. 120 Zeichen.

#### F2 – Tray-Menü (Muss)

Rechtsklick (Linux: jeder Klick): „Climate-Tray öffnen“, Untermenü „Preset anwenden“ mit allen Presets,
„Alle einschalten“, „Alle ausschalten“, „Jetzt aktualisieren“, „Beenden“. Menü wird nach jeder Preset-Änderung neu aufgebaut.

#### F3 – Popover-Fenster (Muss)

- Linksklick aufs Tray-Icon blendet ein rahmenloses Fenster (400 × 620 px) ein bzw. aus, positioniert am Tray
  (macOS: unterhalb der Menüleiste, Windows: oberhalb der Taskleiste).
- Schließt bei Fokusverlust (abschaltbar), bei Esc und über ✕. Schließen beendet die App nicht.
- Kein Dock-/Taskleisten-Symbol. Beim ersten Start ohne Geräte öffnet es sich zentriert.
- Zweiter Programmstart öffnet nur das Fenster der laufenden Instanz.
- Navigation unten: 🏠 Übersicht · ⭐ Presets · 🔧 Geräte · ⚙️ Optionen · 📜 Log.
- Kopfzeile: Name, Status („Aktualisiert um 12:34:56“ / „⚠️ 1 von 3 nicht erreichbar“), 🔄 Aktualisieren, ✕.

#### F4 – Übersicht (Muss)

- Oben „Schnellwahl“: alle Presets als Chips, Klick wendet an.
- Pro aktivem Gerät eine Karte: Name, Betriebsart/Modell, Ein/Aus-Schalter,
  Kacheln „🌡️ Raum“ und „🎯 Soll“ (mit − / + in 0,5-°C-Schritten, begrenzt nach Betriebsart),
  Segmente Betriebsart (Kühlen, Heizen, Auto, Trocknen, Lüften), Lüfterstufe 1–4, Lamellen (Horiz., Leicht, Stark, Vert., Swing).
- Bedienelemente sind bei ausgeschaltetem Gerät gedimmt; Betriebsart wählen schaltet das Gerät ein.
- Änderungen werden **sofort angezeigt** und nach 700 ms Ruhe gebündelt gesendet (Ein/Aus sofort).
  Bis der nächste Abfragezyklus den neuen Zustand bestätigt, bleibt die lokale Anzeige stehen.
- Fehler erscheinen als roter Hinweis auf der Karte.

#### F5 – Presets (Muss)

- Felder: Name (Pflicht), Symbol (Emoji aus fester Auswahl), Ein/Aus, Betriebsart, Solltemperatur, Lüfter, Lamellen
  – jeweils mit „unverändert“; Geräteauswahl (leer = alle aktiven Geräte).
- Anlegen, bearbeiten, löschen (Zwei-Klick-Bestätigung), Reihenfolge ↑/↓, anwenden.
- Beim ersten Start vorhanden: „❄️ Kühlen 22 °C“, „🔥 Heizen 21 °C“, „🌙 Nacht – leise“, „⏻ Alles aus“.
- Anwenden: für jedes Zielgerät ein `setRequest`; Fehler je Gerät sammeln und melden.

#### F6 – Geräte (Muss)

- Felder: Name, Controller-Adresse (Pflicht), Geräteadresse 1–250, EC (nicht verwendet/1/2/3), Montage (hängend/stehend), aktiv.
- Neues Gerät übernimmt Controller-Adresse und EC des zuletzt angelegten.
- **Verbindungstest** mit drei Schritten und ✅/❌ je Schritt: Controller-Adresse → Controller erreicht & Gerät gefunden (Gruppe, Modell) → Zustand abgefragt.

#### F7 – Optionen (Muss)

Abfrage-Intervall (5–3600 s, Standard 60), Einheit °C/°F (nur Anzeige), Gerät fürs Tray-Icon,
„Mit dem System starten“ (Autostart), „Bei Fokusverlust ausblenden“, Über-Box mit GPL-Hinweis, „Climate-Tray beenden“.

#### F8 – Log (Muss)

Max. 500 Einträge, neueste zuerst, Stufen info/warn/error, Zeitstempel `TT.MM.JJJJ HH:MM:SS`, „Leeren“.
Protokolliert: Start, Schaltvorgänge, ermittelte Gruppen, Fehler (nur bei Änderung, nicht bei jedem Zyklus), Wiedererreichbarkeit.

#### F9 – Abfrage (Muss)

Hintergrundschleife: alle aktiven Geräte nacheinander abfragen, dann UI (Event `snapshot`) und Tray aktualisieren,
dann Intervall warten – vorzeitig fortsetzen, wenn eine Aktualisierung angefordert wurde (600 ms Verzögerung nach Schaltbefehlen).

### 4. Datenmodell (`config.json`)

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

### 5. Schnittstelle UI ↔ Backend (Tauri-Commands)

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

### 6. Design

Pastellblau als Leitfarbe, weiße Karten (Radius 16 px, weicher Schatten), Systemschrift, Emojis als Symbole,
Segment-Schalter statt Dropdowns in der Übersicht, Toasts für Rückmeldungen.

### 7. Abnahmekriterien

1. Mit `npm run mock` und Geräten an Adresse 1–3 zeigt die Übersicht drei Karten mit Werten; Adresse 9 zeigt eine Fehlermeldung.
2. Klick auf „Heizen“ sendet `setRequest` mit `Drive="ON" Mode="HEAT"`; zweimal „+“ erhöht die Solltemperatur um 1,0 °C.
3. Ein Preset aus dem Tray-Menü schaltet alle zugeordneten Geräte.
4. Der Verbindungstest zeigt bei richtiger Adresse drei ✅, bei falscher IP ❌ im zweiten Schritt.
5. Nach Neustart sind Geräte, Presets und Optionen erhalten.
6. `cargo test --lib` grün, Build ohne Warnungen, Installer für alle drei Plattformen über `.github/workflows/build.yml`.

---

## 4. Protokoll-Referenz

Abgeleitet aus Climate-Tray 1.2.0 (`io.github.thred.climatetray.mnet.*`) und im Test-Controller (Anhang A) nachgebildet. Gilt für Mitsubishi-Electric-Zentralcontroller mit
XML-Schnittstelle (G-50A, GB-50A, AG-150A, EW-50, AE-200/AE-50).

### Transport

| | |
|---|---|
| Methode | `POST` |
| URL | `http://<controller>/servlet/MIMEReceiveServlet` |
| Header | `Content-Type: text/xml` |
| Antwort | HTTP 200 mit XML; Fehler stehen **im XML**, nicht im HTTP-Status |
| Timeouts (App) | Verbindung 5 s, gesamt 10 s; kein Proxy |

**URL-Bildung** (`mnet::controller_url`): ohne `http://`/`https://` wird `http://` ergänzt; ohne Pfad
(oder nur `/`) wird `/servlet/MIMEReceiveServlet` angehängt; ein vorhandener Pfad bleibt unverändert.

### Paketaufbau

```xml
<?xml version="1.0" encoding="UTF-8"?>
<Packet>
  <Command>getRequest</Command>          <!-- oder setRequest -->
  <DatabaseManager>
    <Mnet Group="5" Drive="*" … />       <!-- ein oder mehrere Mnet-Elemente -->
  </DatabaseManager>
</Packet>
```

- `getRequest`: Attribute mit Wert `*` werden vom Controller mit dem aktuellen Wert gefüllt.
- `setRequest`: Attribute mit konkretem Wert werden gesetzt; weggelassene Attribute bleiben unverändert.
- Antwort-Command: `getResponse` bzw. `setResponse`, gleiche Struktur.

### Attribute des `<Mnet>`-Elements

Reihenfolge beim Senden wie in der Tabelle.

| Attribut | Bedeutung | Werte |
|---|---|---|
| `Ec` | Erweiterungscontroller | weglassen = nicht verwendet, sonst `1`, `2`, `3` |
| `Address` | M-NET-Adresse des Innengeräts | `1` … `250` |
| `Group` | Gruppe (wird über die Adresse ermittelt) | Zahl |
| `Model` | Gerätemodell | Text, nur lesen |
| `Drive` | Ein/Aus | `ON`, `OFF` |
| `Mode` | Betriebsart | `COOL`, `HEAT`, `AUTO`, `AUTOCOOL`, `AUTOHEAT`, `DRY`, `FAN` |
| `SetTemp` | Solltemperatur in °C | z. B. `22.0` (immer eine Nachkommastelle senden) |
| `InletTemp` | Raum-/Ansaugtemperatur in °C | nur lesen |
| `AirDirection` | Lamellenstellung | `HORIZONTAL`, `MID1`, `MID2`, `VERTICAL`, `SWING` |
| `FanSpeed` | Lüfterstufe | `LOW`, `MID1`, `MID2`, `HIGH` |

Neuere Controller können weitere Werte liefern (z. B. `FanSpeed="AUTO"`, `Mode="SETBACK"`).
Diese werden als Text durchgereicht und in der UI unverändert angezeigt, aber nicht gesendet.

### Temperaturbereiche je Betriebsart (aus dem Original)

| Betriebsart | Min | Max |
|---|---|---|
| `COOL` | 19 °C | 30 °C |
| `HEAT` | 17 °C | 28 °C |
| `AUTO`, `AUTOCOOL`, `AUTOHEAT` | 19 °C | 28 °C |
| `DRY` | 19 °C | 30 °C |
| `FAN` | – (keine Solltemperatur) | – |

Backend-Validierung: 10–35 °C (grobe Plausibilität), die UI begrenzt auf die Tabelle.

### Ablauf

#### 1. Gruppe über die Adresse ermitteln (`lookup_group`)

```xml
<Mnet Ec="1" Address="5" Group="*" Model="*"/>          <!-- getRequest -->
<Mnet Address="5" Group="5" Model="PKFY-P25VBM"/>       <!-- Antwort -->
```

Das Ergebnis wird in der Gerätekonfiguration zwischengespeichert (`group`, `model`) und verworfen,
sobald sich Controller-Adresse, EC oder Geräteadresse ändern.

#### 2. Zustand abfragen (`fetch_state`)

```xml
<Mnet Ec="1" Group="5" Drive="*" Mode="*" SetTemp="*" InletTemp="*" AirDirection="*" FanSpeed="*"/>
```

#### 3. Schalten (`operate`)

```xml
<!-- Einschalten mit Einstellungen -->
<Mnet Group="5" Drive="ON" Mode="COOL" SetTemp="22.0" AirDirection="SWING" FanSpeed="MID2"/>
<!-- Ausschalten: nur Drive senden -->
<Mnet Group="5" Drive="OFF"/>
```

### Fehler

```xml
<ERROR Point="Mnet Group" Code="0201" Message="Invalid Group"/>
```

Steht ein `ERROR`-Element in der Antwort (Groß-/Kleinschreibung egal), ist die Anfrage gescheitert.
Typische Ursachen: falsche Geräteadresse, falscher EC, Gerät nicht in einer Gruppe.

| Situation | Meldung an den Benutzer (sinngemäß) |
|---|---|
| keine Verbindung | Controller nicht erreichbar – Adresse falsch, Firewall oder Proxy |
| HTTP ≠ 2xx | Es antwortet ein Server, aber vermutlich der falsche |
| `ERROR`-Element | Controller erreicht, Anfrage nicht verstanden – EC und Geräteadresse prüfen |
| kein gültiges XML | Antwort ist kein XML |

---

## 5. Etappenplan

| Etappe | Inhalt | Fertig, wenn … |
|---|---|---|
| **1 · Gerüst** | `package.json` (nur `@tauri-apps/cli`), `src-tauri/` mit `Cargo.toml`, `build.rs`, `tauri.conf.json` (Identifier `io.github.climatetray.desktop`, Fenster `main` 400 × 620, rahmenlos, unsichtbar, `skipTaskbar`, `alwaysOnTop`, `withGlobalTauri: true`, `frontendDist: ../ui`), `capabilities/default.json`, Platzhalter `ui/index.html`, Icons via `npx tauri icon` | `cargo build` läuft |
| **2 · Protokoll** | `mnet.rs`: `controller_url`, `Item`, `build_packet`, `parse_response` (inkl. `ERROR`), `send` mit deutschen Fehlertexten | Unit-Tests für URL, Paket, Antwort, Fehler grün |
| **3 · Daten** | `config.rs` (Device, Change, Preset, Settings, Config inkl. Standard-Presets, laden/speichern), `state.rs` (AppState, DeviceState, Log max. 500) | Tests für Laden/Speichern grün |
| **4 · Service** | `service.rs`: `lookup_group`, Gruppen-Cache, `fetch_state`, `validate`, `operate` (Aus = nur `Drive`), Beschreibungstexte, Polling-Schleife mit `Notify` | Mock-Controller wird zyklisch abgefragt |
| **5 · Tray** | `icon.rs` (64 × 64 RGBA, Kreis + 5×7-Pixelziffern, Fehlerpunkt), `tray.rs` (Menü, Linksklick-Popover mit Positioner, Ausblenden bei Fokusverlust, macOS ohne Dock-Symbol) | Icon zeigt Mock-Werte |
| **6 · Commands** | alle Commands aus Kapitel 3 → „5. Schnittstelle UI ↔ Backend“, Event `snapshot` | per `invoke` aufrufbar |
| **7 · Oberfläche** | `ui/index.html`, `styles.css`, `app.js` mit F3–F8, Pastell-Design, Zwei-Klick-Löschen, Toasts, gebündeltes Senden nach 700 ms | Abnahmekriterien (Kapitel 3 → „7.“) 1–5 erfüllt |
| **8 · Auslieferung** | `.github/workflows/build.yml` mit `tauri-apps/tauri-action` für Windows, macOS (`--target universal-apple-darwin`) und Ubuntu 22.04 → Release-Entwurf; `README.md`, `NOTICE.md`, `COPYING` (GPL v3) | Workflow erzeugt Installer |

**Testen ohne Anlage:** Lege `tools/mock_controller.py` aus Anhang A an. `python3 tools/mock_controller.py` startet einen
simulierten Controller auf `127.0.0.1:8080` mit Geräteadressen 1–3. In der App als Controller-Adresse `127.0.0.1:8080` eintragen.

---

## Anhang A – Test-Controller `tools/mock_controller.py`

```python
#!/usr/bin/env python3
"""Simulierter Mitsubishi-M-NET-Zentralcontroller zum Testen ohne echte Anlage.

Start:  python3 tools/mock_controller.py [port]      (Standard: 8080)
In Climate-Tray als Controller-Adresse eintragen:  127.0.0.1:8080
Geräteadressen 1–3 existieren (Adresse N = Gruppe N).
"""
import random
import sys
import xml.etree.ElementTree as ET
from http.server import BaseHTTPRequestHandler, HTTPServer

UNITS = {
    "1": {"Address": "1", "Model": "PKFY-P25VBM", "Drive": "ON", "Mode": "COOL", "SetTemp": "22.0", "InletTemp": "24.5", "AirDirection": "SWING", "FanSpeed": "MID2"},
    "2": {"Address": "2", "Model": "PEFY-P40VMA", "Drive": "OFF", "Mode": "HEAT", "SetTemp": "21.0", "InletTemp": "20.0", "AirDirection": "HORIZONTAL", "FanSpeed": "LOW"},
    "3": {"Address": "3", "Model": "PLFY-P32VEM", "Drive": "ON", "Mode": "AUTO", "SetTemp": "23.0", "InletTemp": "23.5", "AirDirection": "MID1", "FanSpeed": "MID1"},
}
FIELDS = ["Drive", "Mode", "SetTemp", "InletTemp", "AirDirection", "FanSpeed", "Model"]


def respond(command, items, error=None):
    root = ET.Element("Packet")
    ET.SubElement(root, "Command").text = command.replace("Request", "Response")
    db = ET.SubElement(root, "DatabaseManager")
    if error:
        ET.SubElement(db, "ERROR", Point=error[0], Code=error[1], Message=error[2])
    for item in items:
        ET.SubElement(db, "Mnet", item)
    return b'<?xml version="1.0" encoding="UTF-8"?>' + ET.tostring(root)


class Handler(BaseHTTPRequestHandler):
    def do_POST(self):
        if self.path != "/servlet/MIMEReceiveServlet":
            self.send_response(404)
            self.end_headers()
            return
        body = self.rfile.read(int(self.headers.get("content-length", 0)))
        packet = ET.fromstring(body)
        command = packet.findtext("Command")
        out, error = [], None
        for mnet in packet.iter("Mnet"):
            req = dict(mnet.attrib)
            group = req.get("Group")
            if group in (None, "*"):
                group = next((g for g, u in UNITS.items() if u["Address"] == req.get("Address")), None)
            unit = UNITS.get(group or "")
            if unit is None:
                error = ("Mnet Group", "0201", "Invalid Group")
                break
            # Raumtemperatur leicht schwanken lassen
            unit["InletTemp"] = f"{float(unit['InletTemp']) + random.choice([-0.5, 0, 0, 0.5]):.1f}"
            resp = {"Group": group}
            if req.get("Ec"):
                resp["Ec"] = req["Ec"]
            for key, value in req.items():
                if key in ("Group", "Ec"):
                    continue
                if command == "setRequest" and key in FIELDS:
                    unit[key] = value
                resp[key] = unit.get(key, value) if value == "*" or command == "setRequest" else value
            out.append(resp)
        data = respond(command or "getRequest", [] if error else out, error)
        print(f"{command}: {body.decode()[:160]} -> {len(out)} Element(e){' FEHLER' if error else ''}")
        self.send_response(200)
        self.send_header("content-type", "text/xml")
        self.send_header("content-length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *args):
        pass


if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8080
    print(f"Mock-Controller läuft auf http://127.0.0.1:{port}/servlet/MIMEReceiveServlet")
    HTTPServer(("127.0.0.1", port), Handler).serve_forever()
```
