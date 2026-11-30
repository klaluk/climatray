# 📡 M-NET-XML-Protokoll (Referenz)

Abgeleitet aus Climate-Tray 1.2.0 (`io.github.thred.climatetray.mnet.*`) und im Mock-Controller
(`tools/mock_controller.py`) nachgebildet. Gilt für Mitsubishi-Electric-Zentralcontroller mit
XML-Schnittstelle (G-50A, GB-50A, AG-150A, EW-50, AE-200/AE-50).

## Transport

| | |
|---|---|
| Methode | `POST` |
| URL | `http://<controller>/servlet/MIMEReceiveServlet` |
| Header | `Content-Type: text/xml` |
| Antwort | HTTP 200 mit XML; Fehler stehen **im XML**, nicht im HTTP-Status |
| Timeouts (App) | Verbindung 5 s, gesamt 10 s; kein Proxy |

**URL-Bildung** (`mnet::controller_url`): ohne `http://`/`https://` wird `http://` ergänzt; ohne Pfad
(oder nur `/`) wird `/servlet/MIMEReceiveServlet` angehängt; ein vorhandener Pfad bleibt unverändert.

## Paketaufbau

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

## Attribute des `<Mnet>`-Elements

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

## Temperaturbereiche je Betriebsart (aus dem Original)

| Betriebsart | Min | Max |
|---|---|---|
| `COOL` | 19 °C | 30 °C |
| `HEAT` | 17 °C | 28 °C |
| `AUTO`, `AUTOCOOL`, `AUTOHEAT` | 19 °C | 28 °C |
| `DRY` | 19 °C | 30 °C |
| `FAN` | – (keine Solltemperatur) | – |

Backend-Validierung: 10–35 °C (grobe Plausibilität), die UI begrenzt auf die Tabelle.

## Ablauf

### 1. Gruppe über die Adresse ermitteln (`lookup_group`)

```xml
<Mnet Ec="1" Address="5" Group="*" Model="*"/>          <!-- getRequest -->
<Mnet Address="5" Group="5" Model="PKFY-P25VBM"/>       <!-- Antwort -->
```

Das Ergebnis wird in der Gerätekonfiguration zwischengespeichert (`group`, `model`) und verworfen,
sobald sich Controller-Adresse, EC oder Geräteadresse ändern.

### 2. Zustand abfragen (`fetch_state`)

```xml
<Mnet Ec="1" Group="5" Drive="*" Mode="*" SetTemp="*" InletTemp="*" AirDirection="*" FanSpeed="*"/>
```

### 3. Schalten (`operate`)

```xml
<!-- Einschalten mit Einstellungen -->
<Mnet Group="5" Drive="ON" Mode="COOL" SetTemp="22.0" AirDirection="SWING" FanSpeed="MID2"/>
<!-- Ausschalten: nur Drive senden -->
<Mnet Group="5" Drive="OFF"/>
```

## Fehler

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
