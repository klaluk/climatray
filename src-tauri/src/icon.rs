//! Rendert das Tray-Icon zur Laufzeit: farbiger Kreis je Betriebsart + Temperatur.
//! Keine Bildbibliothek nötig – reine RGBA-Pixel.

use crate::state::DeviceState;

pub const SIZE: u32 = 64;

type Rgb = (u8, u8, u8);

const TEXT: Rgb = (0x24, 0x32, 0x4A);
const TEXT_OFF: Rgb = (0x6B, 0x77, 0x88);
const ERROR: Rgb = (0xE5, 0x6B, 0x6F);

pub fn mode_color(mode: Option<&str>, on: bool) -> Rgb {
    if !on {
        return (0xDD, 0xE2, 0xE8);
    }
    match mode.unwrap_or("") {
        "COOL" | "AUTOCOOL" => (0xA8, 0xD0, 0xF5),
        "HEAT" | "AUTOHEAT" => (0xF7, 0xC1, 0xA1),
        "AUTO" => (0xCD, 0xBD, 0xF2),
        "DRY" => (0xF3, 0xE2, 0xA0),
        "FAN" => (0xB5, 0xE3, 0xCF),
        _ => (0xC9, 0xDD, 0xF2),
    }
}

/// 5×7-Pixelschrift für Ziffern und Minus.
fn glyph(c: char) -> [u8; 7] {
    match c {
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        _ => [0; 7],
    }
}

struct Canvas {
    px: Vec<u8>,
}

impl Canvas {
    fn new() -> Self {
        Self { px: vec![0; (SIZE * SIZE * 4) as usize] }
    }

    /// Alpha-Blending „source over“.
    fn blend(&mut self, x: i32, y: i32, color: Rgb, alpha: f32) {
        if x < 0 || y < 0 || x >= SIZE as i32 || y >= SIZE as i32 || alpha <= 0.0 {
            return;
        }
        let i = ((y as u32 * SIZE + x as u32) * 4) as usize;
        let a = alpha.min(1.0);
        let dst_a = self.px[i + 3] as f32 / 255.0;
        let out_a = a + dst_a * (1.0 - a);
        let mix = |s: u8, d: u8| -> u8 {
            if out_a <= 0.0 {
                return 0;
            }
            ((s as f32 * a + d as f32 * dst_a * (1.0 - a)) / out_a).round() as u8
        };
        self.px[i] = mix(color.0, self.px[i]);
        self.px[i + 1] = mix(color.1, self.px[i + 1]);
        self.px[i + 2] = mix(color.2, self.px[i + 2]);
        self.px[i + 3] = (out_a * 255.0).round() as u8;
    }

    /// Kantengeglätteter, gefüllter Kreis.
    fn circle(&mut self, cx: f32, cy: f32, r: f32, color: Rgb) {
        for y in 0..SIZE as i32 {
            for x in 0..SIZE as i32 {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                self.blend(x, y, color, (r - d + 0.5).clamp(0.0, 1.0));
            }
        }
    }

    fn text(&mut self, s: &str, scale: i32, color: Rgb) {
        let chars: Vec<char> = s.chars().collect();
        let n = chars.len() as i32;
        let width = n * 5 * scale + (n - 1).max(0) * scale;
        let x0 = (SIZE as i32 - width) / 2;
        let y0 = (SIZE as i32 - 7 * scale) / 2;
        for (ci, c) in chars.iter().enumerate() {
            let g = glyph(*c);
            let gx = x0 + ci as i32 * 6 * scale;
            for (row, bits) in g.iter().enumerate() {
                for col in 0..5 {
                    if bits & (0x10 >> col) != 0 {
                        for dy in 0..scale {
                            for dx in 0..scale {
                                self.blend(gx + col * scale + dx, y0 + row as i32 * scale + dy, color, 1.0);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Liefert RGBA-Daten (64×64) für den Zustand. `fahrenheit` rechnet nur die Anzeige um.
pub fn render(state: Option<&DeviceState>, fahrenheit: bool) -> Vec<u8> {
    let mut c = Canvas::new();
    let on = state.map(|s| s.is_on()).unwrap_or(false);
    let mode = state.and_then(|s| s.mode.as_deref());
    let has_error = state.map(|s| s.error.is_some()).unwrap_or(false);
    let center = SIZE as f32 / 2.0;

    c.circle(center, center, 31.0, mode_color(mode, on));

    // Eingeschaltet: Solltemperatur, ausgeschaltet: Raumtemperatur.
    let value = state.and_then(|s| if on { s.set_temp.or(s.inlet_temp) } else { s.inlet_temp });
    let label = match value {
        Some(v) => {
            let v = if fahrenheit { v * 9.0 / 5.0 + 32.0 } else { v };
            let r = v.round() as i64;
            if (-9..=99).contains(&r) {
                r.to_string()
            } else {
                "--".into()
            }
        }
        _ => "--".into(),
    };
    let scale = if label.chars().count() > 2 { 3 } else { 4 };
    c.text(&label, scale, if on { TEXT } else { TEXT_OFF });

    if has_error {
        c.circle(52.0, 12.0, 11.0, (0xFF, 0xFF, 0xFF));
        c.circle(52.0, 12.0, 8.5, ERROR);
    }
    c.px
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `ICON_DUMP=/pfad cargo test` schreibt Roh-RGBA-Beispiele zur Sichtprüfung.
    #[test]
    fn dump_examples() {
        let Ok(dir) = std::env::var("ICON_DUMP") else { return };
        let cases = [
            ("cool", Some("ON"), Some("COOL"), Some(22.0), Some(24.5), None),
            ("heat", Some("ON"), Some("HEAT"), Some(21.0), Some(19.0), None),
            ("off", Some("OFF"), Some("HEAT"), Some(21.0), Some(19.5), None),
            ("error", Some("ON"), Some("DRY"), Some(24.0), None, Some("x".to_string())),
        ];
        for (name, drive, mode, set, inlet, err) in cases {
            let s = DeviceState {
                drive: drive.map(Into::into),
                mode: mode.map(Into::into),
                set_temp: set,
                inlet_temp: inlet,
                error: err,
                ..Default::default()
            };
            std::fs::write(format!("{dir}/{name}.rgba"), render(Some(&s), false)).unwrap();
        }
    }

    #[test]
    fn renders_correct_size() {
        let s = DeviceState { drive: Some("ON".into()), mode: Some("COOL".into()), set_temp: Some(22.0), ..Default::default() };
        let px = render(Some(&s), false);
        assert_eq!(px.len(), (SIZE * SIZE * 4) as usize);
        // Mitte ist deckend
        let i = ((32 * SIZE + 2) * 4 + 3) as usize;
        assert_eq!(px[i], 255);
    }
}
