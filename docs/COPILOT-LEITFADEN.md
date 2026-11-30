# 🤖 Climate-Tray mit GitHub Copilot entwickeln

Das Repo ist für die agentischen Copilot-Varianten vorbereitet. Copilot liest Regeln, Architektur und
Protokoll automatisch aus `AGENTS.md`, `.github/copilot-instructions.md` und `.github/instructions/`.
Zusätzlich gibt es den eigenen Agenten **climate-tray** (`.github/agents/climate-tray.agent.md`).

| Weg | Wo | Wie du arbeitest | Ergebnis |
|---|---|---|---|
| **A · Copilot CLI** | Terminal am Mac | im Dialog, Etappe für Etappe, App direkt am Mac testen | Commits im Repo |
| **B · Coding Agent** | github.com | Auftrag abgeben, Copilot arbeitet allein in der Cloud | Pull Request zum Prüfen |

`docs/COPILOT-AUFTRAG.md` ist der **Gesamtauftrag** zum Nachbauen: Rolle, Regeln, Spezifikation, Protokoll,
Etappenplan und Test-Controller in einer Datei.

---

## 🅰️ Copilot CLI im Terminal

### Einmalig einrichten (Mac)

```bash
xcode-select --install                                          # Apple-Entwicklerwerkzeuge
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh  # Rust
brew install node gh                                            # Node.js und GitHub-CLI
npm install -g @github/copilot                                  # Copilot CLI
gh auth login                                                   # bei GitHub anmelden
git clone https://github.com/klaluk/climatray.git && cd climatray
npm install
```

### Arbeiten

```bash
cd climatray
copilot
```

Im Copilot-Prompt:

1. `/agent` → **climate-tray** wählen.
2. Komplett nachbauen:
   `Lies @docs/COPILOT-AUFTRAG.md vollständig und beginne mit Etappe 1. Halte nach jeder Etappe an.`
   Danach jeweils **„weiter“**.
3. Oder eine einzelne Aufgabe:
   `Setze die Roadmap-Idee „Zeitpläne für Presets“ aus @docs/ROADMAP.md um.`
4. Ausprobieren in einem zweiten Terminal: `npm run mock` (Test-Controller), dann `npm run dev` (App startet in der Menüleiste).
   Weil die CLI auf deinem Mac läuft, kannst du auch direkt mit deiner **echten Anlage** testen.
5. Fertig? Copilot kann committen und pushen (`Committe und pushe die Änderungen`).
   Längere Aufgaben gibst du mit `/delegate` an den Coding Agent in der Cloud ab.

## 🅱️ Coding Agent auf github.com

1. **github.com/copilot/agents** öffnen und das Repo **klaluk/climatray** wählen.
2. Aufgabe eingeben, z. B.
   `Setze docs/COPILOT-AUFTRAG.md um. Arbeite die Etappen der Reihe nach ab und liefere das Ergebnis als Pull Request.`
   oder `Setze die Roadmap-Idee „Zeitpläne für Presets“ aus docs/ROADMAP.md um.`
3. Alternativ: **Issues → New issue → „✨ Neue Funktion“** ausfüllen und bei **Assignees** **Copilot** wählen.
4. Copilot richtet sich über `.github/workflows/copilot-setup-steps.yml` Rust, Node und die Linux-Bibliotheken ein,
   baut, testet mit dem Test-Controller und öffnet einen **Pull Request**.
5. Im PR prüfen und per Kommentar nachsteuern („@copilot bitte …“). Passt es → **Merge**.

> ⚠️ Der Coding Agent läuft in der Cloud und erreicht deine Klimaanlage nicht – er testet nur mit dem Test-Controller.
> Die echte Anlage testest du mit der installierten App oder über Weg A.

## 🚀 Neue Installer bauen

**Actions → Build Climate-Tray → Run workflow** → nach ca. 15 Minuten unter **Releases** den Entwurf öffnen,
Installer herunterladen oder **Publish release** klicken.

## 🧭 Was Copilot automatisch weiß

| Datei | Inhalt |
|---|---|
| `AGENTS.md` | Befehle, Aufbau, verbindliche Regeln |
| `.github/copilot-instructions.md` | Kontext, Arbeitsweise, Verbote |
| `.github/instructions/*.instructions.md` | Regeln nur für Rust (`src-tauri/`) bzw. Oberfläche (`ui/`) |
| `.github/agents/climate-tray.agent.md` | Eigener Agent für dieses Projekt |
| `docs/SPEZIFIKATION.md` · `docs/PROTOKOLL-MNET.md` | Fachliche Spezifikation · Controller-Protokoll |
| `docs/COPILOT-AUFTRAG.md` | Gesamtauftrag zum Nachbauen |
| `docs/ROADMAP.md` | Fertige Ideen für weitere Funktionen |

> ℹ️ Voraussetzung ist ein Copilot-Abo mit Agent-Funktionen (Pro, Pro+, Business oder Enterprise).
> Erscheint der Coding Agent nicht, unter *Repository → Settings → Copilot* aktivieren.
