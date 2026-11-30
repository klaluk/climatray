# 🌡️ Climate-Tray 2

Steuert **Mitsubishi-Electric-Klimageräte** aus dem Infobereich (Windows), der Menüleiste (macOS) oder dem Tray (Linux).
Neuauflage von *Climate-Tray 1.2.0* (Java/Swing) mit **Tauri 2**: klein, ohne Java, mit moderner Oberfläche.

![Oberfläche](docs/screenshots.png)

## ✨ Funktionen

| | |
|---|---|
| 🎨 **Live-Tray-Icon** | Farbe = Betriebsart, Zahl = Soll- (an) bzw. Raumtemperatur (aus), roter Punkt bei Fehler |
| 🏠 **Übersicht** | Ein/Aus, Betriebsart, Solltemperatur (0,5-°C-Schritte), Lüfterstufe 1–4, Lamellen inkl. Swing |
| ⭐ **Presets** | Ein oder mehrere Geräte mit einem Klick schalten – auch direkt aus dem Tray-Menü |
| 🔌 **Verbindungstest** | Prüft Adresse → Controller → Gruppe → Zustand mit verständlichen Fehlermeldungen |
| ⚙️ **Optionen** | Abfrage-Intervall, °C/°F, Autostart, welches Gerät das Icon zeigt |
| 📜 **Log** | Alle Schaltvorgänge und Fehler mit Zeitstempel |

![Tray-Icons](docs/tray-icons.png)

## 🧭 Unterstützte Anlagen

Alle Mitsubishi-Zentralcontroller mit der XML-Schnittstelle unter
`http://<controller>/servlet/MIMEReceiveServlet`, z. B. **G-50A, GB-50A, AG-150A, EW-50, AE-200/AE-50**.
Die Innengeräte werden über ihre **M-NET-Adresse** angesprochen; die Gruppe ermittelt die App selbst.

> ℹ️ Bei manchen Controllern (v. a. AE-200 mit neuerer Firmware) muss die XML-/Web-Schnittstelle
> in den Controller-Einstellungen freigegeben sein. Lief die alte Java-App, funktioniert auch diese.

## 🤖 Mit GitHub Copilot weiterentwickeln

Das Repo ist für Copilot CLI und den Copilot Coding Agent vorbereitet (`AGENTS.md`, Anweisungen, eigener Agent, Issue-Vorlagen).
So geht's: **[docs/COPILOT-LEITFADEN.md](docs/COPILOT-LEITFADEN.md)** · Spezifikation: [docs/SPEZIFIKATION.md](docs/SPEZIFIKATION.md) · Ideen: [docs/ROADMAP.md](docs/ROADMAP.md)

## 📦 Installer bauen – ohne lokale Toolchain (empfohlen)

1. Diesen Ordner als **GitHub-Repository** hochladen (privat ist ok).
2. Unter **Actions → Build Climate-Tray → Run workflow** starten (oder einen Tag `v2.0.0` pushen).
3. Nach ca. 10–15 Minuten liegt unter **Releases** ein Entwurf mit:
   - 🪟 Windows: `.msi` und `-setup.exe`
   - 🍎 macOS: `.dmg` (Universal – Intel & Apple Silicon)
   - 🐧 Linux: `.deb`, `.rpm`, `.AppImage`

### Erster Start ohne Code-Signatur

- **Windows:** SmartScreen meldet „Unbekannter Herausgeber“ → *Weitere Informationen → Trotzdem ausführen*.
- **macOS:** Die App ist nicht notarisiert. Nach dem Kopieren nach *Programme* einmal im Terminal:
  `xattr -cr "/Applications/Climate-Tray.app"` – oder Rechtsklick → *Öffnen*.

## 🛠️ Lokal entwickeln

Voraussetzungen: [Rust](https://rustup.rs), Node.js 18+ und die
[Tauri-Systemvoraussetzungen](https://v2.tauri.app/start/prerequisites/) (Windows: WebView2 + MSVC Build Tools; macOS: Xcode CLT).

```bash
npm install
npm run dev        # App im Entwicklungsmodus starten
npm run build      # Installer für das eigene System bauen
cd src-tauri && cargo test --lib   # Protokoll- und Icon-Tests
```

### 🧪 Ohne echte Anlage testen

```bash
npm run mock       # simulierter Controller auf 127.0.0.1:8080, Geräteadressen 1–3
```

In Climate-Tray dann als Controller-Adresse `127.0.0.1:8080` und Geräteadresse `1`, `2` oder `3` eintragen.

## 🗂️ Aufbau

```
ui/                    Oberfläche (HTML/CSS/JS, ohne Build-Schritt)
src-tauri/src/
  mnet.rs              M-NET-XML-Protokoll (Pakete bauen, Antworten lesen, Fehler)
  service.rs           Gruppe ermitteln, Zustand abfragen, schalten, Polling
  tray.rs              Tray-Icon, Tray-Menü, Popover-Fenster
  icon.rs              Tray-Icon-Rendering (Farbe + Temperatur)
  config.rs            Geräte, Presets, Einstellungen (JSON)
  commands.rs          Schnittstelle zur Oberfläche
tools/mock_controller.py  Test-Controller
```

Die Konfiguration liegt als `config.json` im App-Config-Ordner:
Windows `%APPDATA%\io.github.climatetray.desktop`, macOS `~/Library/Application Support/io.github.climatetray.desktop`,
Linux `~/.config/io.github.climatetray.desktop`.

## 🔁 Unterschiede zur Java-Version

- Kein Java mehr nötig; Installer statt `.cmd`/Shell-Skript, Autostart eingebaut.
- Einstellungen der alten Version werden **nicht** übernommen – Geräte bitte neu anlegen
  (Controller-Adresse, EC und Geräteadresse aus der alten App abschreiben).
- Kein eigener Proxy-Dialog: Die App verbindet sich direkt im lokalen Netz.
- Die Versionsprüfung gegen GitHub entfällt.

## ⚖️ Lizenz

GPL-3.0-or-later – siehe [`COPYING`](COPYING) und [`NOTICE.md`](NOTICE.md).
Basiert auf Climate-Tray 1.2.0 © 2015–2018 Manfred Hantschel.
