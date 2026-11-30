//! M-NET-Protokoll der Mitsubishi-Electric-Zentralcontroller (G-50, GB-50, AG-150, EW-50, AE-200 …).
//!
//! Der Controller nimmt XML per HTTP-POST unter `/servlet/MIMEReceiveServlet` entgegen:
//!
//! ```xml
//! <Packet>
//!   <Command>getRequest</Command>
//!   <DatabaseManager>
//!     <Mnet Group="5" Drive="*" Mode="*" SetTemp="*" InletTemp="*" AirDirection="*" FanSpeed="*"/>
//!   </DatabaseManager>
//! </Packet>
//! ```
//!
//! Abgeleitet aus Climate-Tray 1.2.0 (© Manfred Hantschel, GPL v3).

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use std::time::Duration;

pub const SERVLET_PATH: &str = "/servlet/MIMEReceiveServlet";

pub const CMD_GET: &str = "getRequest";
pub const CMD_SET: &str = "setRequest";

/// Ein `<Mnet …/>`-Element. Alle Werte bleiben Strings, damit auch unbekannte
/// Werte neuerer Controller (z. B. `FanSpeed="AUTO"`) nicht verloren gehen.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Item {
    pub ec: Option<String>,
    pub address: Option<String>,
    pub group: Option<String>,
    pub model: Option<String>,
    pub drive: Option<String>,
    pub mode: Option<String>,
    pub set_temp: Option<String>,
    pub inlet_temp: Option<String>,
    pub air_direction: Option<String>,
    pub fan_speed: Option<String>,
}

impl Item {
    fn attributes(&self) -> [(&'static str, &Option<String>); 10] {
        [
            ("Ec", &self.ec),
            ("Address", &self.address),
            ("Group", &self.group),
            ("Model", &self.model),
            ("Drive", &self.drive),
            ("Mode", &self.mode),
            ("SetTemp", &self.set_temp),
            ("InletTemp", &self.inlet_temp),
            ("AirDirection", &self.air_direction),
            ("FanSpeed", &self.fan_speed),
        ]
    }

    fn set(&mut self, key: &str, value: String) {
        match key {
            "Ec" => self.ec = Some(value),
            "Address" => self.address = Some(value),
            "Group" => self.group = Some(value),
            "Model" => self.model = Some(value),
            "Drive" => self.drive = Some(value),
            "Mode" => self.mode = Some(value),
            "SetTemp" => self.set_temp = Some(value),
            "InletTemp" => self.inlet_temp = Some(value),
            "AirDirection" => self.air_direction = Some(value),
            "FanSpeed" => self.fan_speed = Some(value),
            _ => {}
        }
    }
}

/// Fehler, den der Controller selbst im `<ERROR …/>`-Element meldet.
#[derive(Debug, Clone, PartialEq)]
pub struct ControllerError {
    pub point: Option<String>,
    pub code: Option<String>,
    pub message: Option<String>,
}

/// Baut aus Host/IP bzw. URL die Servlet-URL (wie `MNetUtils.toURL` im Original).
pub fn controller_url(host: &str) -> Result<String, String> {
    let host = host.trim();
    if host.is_empty() {
        return Err("Die Controller-Adresse fehlt.".into());
    }
    let with_scheme = if host.starts_with("http://") || host.starts_with("https://") {
        host.to_string()
    } else {
        format!("http://{host}")
    };
    let rest_start = with_scheme.find("://").map(|i| i + 3).unwrap_or(0);
    let rest = &with_scheme[rest_start..];
    if rest.is_empty() || rest.starts_with('/') {
        return Err(format!("Ungültige Controller-Adresse „{host}“."));
    }
    let url = match rest.find('/') {
        None => format!("{with_scheme}{SERVLET_PATH}"),
        Some(i) if rest[i..].trim_end_matches('/').is_empty() => {
            format!("{}{SERVLET_PATH}", with_scheme.trim_end_matches('/'))
        }
        Some(_) => with_scheme,
    };
    if url.contains(char::is_whitespace) {
        return Err(format!("Ungültige Controller-Adresse „{host}“."));
    }
    Ok(url)
}

fn escape_attr(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Baut das XML-Paket für einen Befehl.
pub fn build_packet(command: &str, items: &[Item]) -> String {
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>");
    xml.push_str("<Packet><Command>");
    xml.push_str(command);
    xml.push_str("</Command><DatabaseManager>");
    for item in items {
        xml.push_str("<Mnet");
        for (name, value) in item.attributes() {
            if let Some(v) = value {
                xml.push_str(&format!(" {name}=\"{}\"", escape_attr(v)));
            }
        }
        xml.push_str("/>");
    }
    xml.push_str("</DatabaseManager></Packet>");
    xml
}

fn read_attributes(element: &BytesStart) -> Vec<(String, String)> {
    element
        .attributes()
        .flatten()
        .map(|a| {
            let key = String::from_utf8_lossy(a.key.as_ref()).to_string();
            let value = a
                .unescape_value()
                .map(|v| v.to_string())
                .unwrap_or_else(|_| String::from_utf8_lossy(&a.value).to_string());
            (key, value)
        })
        .collect()
}

/// Liest die Antwort. Liefert alle `<Mnet>`-Elemente oder den Controller-Fehler.
pub fn parse_response(xml: &str) -> Result<Vec<Item>, ParseError> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut items = Vec::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name.eq_ignore_ascii_case("ERROR") {
                    let mut err = ControllerError { point: None, code: None, message: None };
                    for (k, v) in read_attributes(&e) {
                        match k.as_str() {
                            "Point" => err.point = Some(v),
                            "Code" => err.code = Some(v),
                            "Message" => err.message = Some(v),
                            _ => {}
                        }
                    }
                    return Err(ParseError::Controller(err));
                }
                if name == "Mnet" {
                    let mut item = Item::default();
                    for (k, v) in read_attributes(&e) {
                        item.set(&k, v);
                    }
                    items.push(item);
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(ParseError::Xml(e.to_string())),
            _ => {}
        }
    }
    Ok(items)
}

#[derive(Debug)]
pub enum ParseError {
    Controller(ControllerError),
    Xml(String),
}

pub fn http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .connect_timeout(Duration::from_secs(5))
        // Der Controller steht im lokalen Netz – direkt verbinden, ohne System-Proxy.
        .no_proxy()
        .build()
        .expect("HTTP-Client konnte nicht erstellt werden")
}

/// Sendet ein Paket und liefert die `<Mnet>`-Elemente der Antwort.
/// Fehlertexte entsprechen inhaltlich dem Original, auf Deutsch.
pub async fn send(
    client: &reqwest::Client,
    url: &str,
    command: &str,
    items: &[Item],
) -> Result<Vec<Item>, String> {
    let body = build_packet(command, items);
    let response = client
        .post(url)
        .header("content-type", "text/xml")
        .body(body)
        .send()
        .await
        .map_err(|e| {
            format!(
                "Der zentrale Controller unter „{url}“ ist nicht erreichbar ({e}). \
                 Meist ist die Controller-Adresse falsch – oder eine Firewall bzw. ein Proxy ist im Weg. \
                 Tipp: Die URL testweise im Browser aufrufen."
            )
        })?;

    let status = response.status();
    if !status.is_success() {
        return Err(format!(
            "Die Anfrage an „{url}“ ist mit Fehler {} fehlgeschlagen. \
             Es antwortet zwar ein Server, aber vermutlich der falsche – bitte die Controller-Adresse prüfen.",
            status.as_u16()
        ));
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("Die Antwort von „{url}“ konnte nicht gelesen werden: {e}"))?;
    let text = String::from_utf8_lossy(&bytes);

    parse_response(&text).map_err(|e| match e {
        ParseError::Controller(err) => {
            let msg = err.message.unwrap_or_else(|| "unbekannt".into());
            let code = err.code.unwrap_or_else(|| "?".into());
            let at = err.point.map(|p| format!(" bei {p}")).unwrap_or_default();
            format!(
                "Der Controller meldet den Fehler „{msg}“ ({code}){at}. \
                 Er wurde erreicht, hat die Anfrage aber nicht verstanden – bitte EC und Geräteadresse prüfen."
            )
        }
        ParseError::Xml(e) => format!("Die Antwort von „{url}“ ist kein gültiges XML: {e}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_building() {
        assert_eq!(
            controller_url("192.168.1.20").unwrap(),
            "http://192.168.1.20/servlet/MIMEReceiveServlet"
        );
        assert_eq!(
            controller_url("http://ctrl.local/").unwrap(),
            "http://ctrl.local/servlet/MIMEReceiveServlet"
        );
        assert_eq!(
            controller_url("https://ctrl:8443/custom/path").unwrap(),
            "https://ctrl:8443/custom/path"
        );
        assert!(controller_url("  ").is_err());
        assert!(controller_url("http://").is_err());
    }

    #[test]
    fn packet_building() {
        let item = Item {
            ec: Some("1".into()),
            group: Some("5".into()),
            drive: Some("*".into()),
            ..Default::default()
        };
        let xml = build_packet(CMD_GET, &[item]);
        assert!(xml.contains("<Command>getRequest</Command>"));
        assert!(xml.contains("<Mnet Ec=\"1\" Group=\"5\" Drive=\"*\"/>"));
    }

    #[test]
    fn response_parsing() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
            <Packet><Command>getResponse</Command><DatabaseManager>
            <Mnet Group="5" Drive="ON" Mode="COOL" SetTemp="22.0" InletTemp="24.5" AirDirection="SWING" FanSpeed="MID2"/>
            </DatabaseManager></Packet>"#;
        let items = parse_response(xml).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].mode.as_deref(), Some("COOL"));
        assert_eq!(items[0].inlet_temp.as_deref(), Some("24.5"));
    }

    #[test]
    fn error_parsing() {
        let xml = r#"<Packet><Command>getResponse</Command><DatabaseManager>
            <ERROR Point="Mnet Group" Code="0201" Message="Invalid Group"/></DatabaseManager></Packet>"#;
        match parse_response(xml) {
            Err(ParseError::Controller(e)) => {
                assert_eq!(e.code.as_deref(), Some("0201"));
                assert_eq!(e.message.as_deref(), Some("Invalid Group"));
            }
            other => panic!("unerwartet: {other:?}"),
        }
    }
}
