# 🤖 Mit GitHub Copilot an Climate-Tray arbeiten

Das Repo ist so vorbereitet, dass Copilot die Regeln, die Architektur und das Protokoll automatisch kennt.
Es gibt drei Wege – je nachdem, ob du selbst mitprogrammieren oder nur Aufgaben vergeben willst.

| Weg | Wo | Wofür | Ergebnis |
|---|---|---|---|
| **A · Coding Agent** | github.com | Aufgaben als Issue vergeben, Copilot arbeitet allein | Pull Request zum Prüfen |
| **B · Codespace** | Browser | Mitprogrammieren ohne Installation, App im Browser ansehen | Commits im Repo |
| **C · VS Code am Mac** | lokal | Volle Kontrolle, App direkt am Mac testen – auch mit der echten Anlage | Commits im Repo |

---

## ⚡ Schnellstart: Auftrag-Datei an Copilot geben

[`COPILOT-AUFTRAG.md`](COPILOT-AUFTRAG.md) enthält **alles in einer Datei**: Rolle, Regeln, Spezifikation,
Protokoll, Etappenplan und Test-Controller. Damit baut Copilot die App auch in einem leeren Projekt nach.

1. VS Code (oder Codespace) öffnen, leeren Ordner bzw. dieses Repo öffnen.
2. Copilot Chat → Modus **Agent**.
3. Datei per 📎 anhängen und schreiben: **„Lies den angehängten Auftrag vollständig und beginne mit Etappe 1.“**
4. Nach jeder Etappe prüfen und mit **„weiter“** fortsetzen.

Auf github.com geht es auch: Issue anlegen, Inhalt der Datei als Beschreibung einfügen, **Copilot** zuweisen
(dann ohne Stopps zwischen den Etappen – Ergebnis kommt als Pull Request).

## 🅰️ Coding Agent – Aufgaben per Issue vergeben

1. **Issues → New issue → „✨ Neue Funktion“** (oder „🐞 Fehler“) ausfüllen.
2. Rechts bei **Assignees** auf **Copilot** klicken.
3. Copilot startet im Hintergrund (Tab **Agents** bzw. 👀-Reaktion am Issue), richtet sich über
   `.github/workflows/copilot-setup-steps.yml` Rust, Node und die Linux-Bibliotheken ein, baut, testet
   und öffnet einen **Pull Request**.
4. Im PR: Änderungen ansehen, bei Bedarf per Kommentar nachsteuern („@copilot bitte …“).
5. Passt es → **Merge**. Dann **Actions → Build Climate-Tray → Run workflow** für neue Installer.

> ℹ️ Voraussetzung: Copilot Pro/Pro+ (privat) bzw. eine Business-/Enterprise-Lizenz mit freigeschaltetem
> Coding Agent. Den Agenten unter *Repository → Settings → Copilot* aktivieren, falls er nicht als Assignee erscheint.

Fertige Issue-Ideen zum Kopieren: [`ROADMAP.md`](ROADMAP.md).

## 🅱️ Codespace – im Browser entwickeln und die App „dort betreiben“

1. Im Repo **Code → Codespaces → Create codespace on main**.
2. Beim ersten Start installiert der Container alles automatisch (ca. 5–8 Minuten).
3. Terminal 1: `npm run mock` (simulierter Controller).
4. Terminal 2: `npm run dev` (App startet auf dem virtuellen Desktop).
5. Tab **Ports** → Port **6080** öffnen → „Connect“ (kein Passwort): Du siehst den Linux-Desktop mit der App.
   Gerät mit Controller-Adresse `127.0.0.1:8080`, Adresse `1` anlegen.
6. Copilot Chat (Agent-Modus) ist im Codespace bereits installiert – siehe Prompt-Dateien unten.

> ⚠️ Der Codespace läuft in der Cloud und erreicht **deine echte Klimaanlage nicht** – dort nur mit dem Mock testen.
> Für die echte Anlage: Weg C oder die installierte App.

## 🅲 VS Code am Mac

Einmalig einrichten (Terminal):

```bash
xcode-select --install                                   # Apple-Entwicklerwerkzeuge
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # Rust
brew install node                                        # oder Node von nodejs.org
git clone https://github.com/klaluk/climatray.git && cd climatray
npm install
npm run dev                                              # App startet in der Menüleiste
```

In VS Code die Erweiterungen **GitHub Copilot Chat** und **rust-analyzer** installieren, Ordner öffnen,
Copilot Chat auf **Agent** stellen.

## 💬 Vorbereitete Prompts (VS Code / Codespace)

Im Copilot Chat `/` tippen und auswählen:

| Prompt | Zweck |
|---|---|
| `/nachbauen` | Komplette App in Etappen aus der Spezifikation neu aufbauen (mit Stopp nach jeder Etappe) |
| `/neue-funktion` | Funktion umsetzen: Plan → Backend → UI → Tests → Doku |
| `/fehler-analysieren` | Log-Einträge einfügen, Ursache finden, ggf. beheben |
| `/release` | Versionsnummer setzen, Changelog, Build anstoßen |

## 🧭 Was Copilot automatisch weiß

| Datei | Inhalt |
|---|---|
| `AGENTS.md` | Befehle, Aufbau, verbindliche Regeln (wird von allen Copilot-Varianten gelesen) |
| `.github/copilot-instructions.md` | Kontext, Arbeitsweise, Verbote |
| `.github/instructions/*.instructions.md` | Regeln nur für Rust (`src-tauri/`) bzw. Oberfläche (`ui/`) |
| `docs/SPEZIFIKATION.md` | Fachliche Spezifikation inkl. Abnahmekriterien |
| `docs/PROTOKOLL-MNET.md` | Protokoll des Mitsubishi-Controllers |

## 🚀 Neue Installer bauen

**Actions → Build Climate-Tray → Run workflow** → nach ca. 15 Minuten unter **Releases** den Entwurf öffnen,
Installer herunterladen oder **Publish release** klicken.
