# Hinweise zu Herkunft und Lizenz

**Climate-Tray 2** ist eine Neuimplementierung von **Climate-Tray 1.2.0**
(© 2015–2018 Manfred Hantschel), das unter der GNU General Public License v3
(oder später) veröffentlicht wurde.

- **Übernommen:** das M-NET-XML-Protokoll (`getRequest`/`setRequest` an
  `/servlet/MIMEReceiveServlet`), die Werte für Betriebsart, Lüfter und Lamellen,
  die Temperaturbereiche je Betriebsart und das Konzept „Tray-Icon + Presets“.
- **Geändert (30.11.2026):** komplette Neuimplementierung in Rust/Tauri 2
  mit neuer HTML-Oberfläche, deutscher Lokalisierung, neuem Tray-Icon-Rendering,
  Autostart, JSON-Konfiguration und Verbindungstest.

Climate-Tray 2 steht ebenfalls unter der **GPL-3.0-or-later** (siehe `COPYING`).
Es wird ohne jede Gewährleistung bereitgestellt.

„Mitsubishi Electric“ ist eine Marke der Mitsubishi Electric Corporation.
Dieses Projekt steht in keiner Verbindung zu Mitsubishi Electric.
