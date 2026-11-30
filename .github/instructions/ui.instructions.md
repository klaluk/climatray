---
applyTo: "ui/**"
---

# Oberfläche (ui/)

- Reines HTML/CSS/JavaScript, **kein Framework, kein Build-Schritt, keine externen Skripte oder Fonts**.
- Tauri-API über `window.__TAURI__.core.invoke` und `window.__TAURI__.event.listen` (`withGlobalTauri: true`).
- Fenstergröße fix 400 × 620 px, rahmenlos; Kopfzeile ist per `data-tauri-drag-region` verschiebbar.
- **Design:** Pastellblau als Leitfarbe (`--accent: #6fa8dc`, Hintergrund `#f3f8fd`), Karten weiß mit 16 px Radius,
  Betriebsarten-Farben über `--cool`, `--heat`, `--auto`, `--dry`, `--fan`. Neue Farben nur als CSS-Variable.
- Emojis als Symbole (❄️ 🔥 🔄 💧 🌀 ⭐ 🔧 ⚙️ 📜), keine Icon-Fonts.
- Texte auf Deutsch, Zahlen mit Dezimalkomma (`fmtNum`), Temperaturen über `fmtTemp` (berücksichtigt °C/°F).
- Benutzereingaben und Gerätenamen immer mit `esc()` ausgeben.
- Keine `alert()`/`confirm()` – Bestätigungen per Zwei-Klick (`armConfirm`), Meldungen per `toast()`.
- Formulare nicht beim Eintreffen eines `snapshot`-Events neu rendern (Eingaben gingen verloren).
