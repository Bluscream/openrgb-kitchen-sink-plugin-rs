//! The four demo devices, one per zone layout, and a handler that remembers what OpenRGB sent.

use openrgb_plugin::{
    Color, DeviceHandler, DeviceSpec, DeviceType, Host, LogLevel, Matrix, ZoneKind, ZoneSpec,
};
use std::sync::{Mutex, PoisonError};

/// Which demo device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Bulb,
    Strip,
    Keypad,
    Fan,
}

impl Kind {
    pub const ALL: [Self; 4] = [Self::Bulb, Self::Strip, Self::Keypad, Self::Fan];

    /// Stable key, used as serial and as table row key.
    pub fn key(self) -> &'static str {
        match self {
            Self::Bulb => "ks-bulb",
            Self::Strip => "ks-strip",
            Self::Keypad => "ks-keypad",
            Self::Fan => "ks-fan",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.key() == key)
    }

    pub fn layout(self) -> &'static str {
        match self {
            Self::Bulb => "single LED",
            Self::Strip => "linear, 16 LEDs",
            Self::Keypad => "matrix 3x4 with a gap",
            Self::Fan => "two zones: ring + logo",
        }
    }

    pub fn spec(self, name: &str) -> DeviceSpec {
        let (device_type, zones) = match self {
            Self::Bulb => (DeviceType::Light, vec![ZoneSpec::single("Bulb")]),
            Self::Strip => (DeviceType::Ledstrip, vec![ZoneSpec::linear("Strip", 16)]),
            Self::Keypad => (DeviceType::Keypad, vec![keypad_zone()]),
            Self::Fan => (
                DeviceType::Cooler,
                vec![ZoneSpec::linear("Ring", 12), ZoneSpec::single("Logo")],
            ),
        };
        DeviceSpec {
            name: name.to_owned(),
            vendor: "Kitchen Sink".into(),
            description: format!("Kitchen-sink demo device ({})", self.layout()),
            version: env!("CARGO_PKG_VERSION").into(),
            serial: self.key().into(),
            location: "openrgb-kitchen-sink-plugin-rs".into(),
            device_type,
            zones,
        }
    }

    pub fn default_name(self) -> &'static str {
        match self {
            Self::Bulb => "Kitchen Sink Bulb",
            Self::Strip => "Kitchen Sink Strip",
            Self::Keypad => "Kitchen Sink Keypad",
            Self::Fan => "Kitchen Sink Fan",
        }
    }
}

/// 3 rows x 4 columns, 11 keys: the bottom-right cell is empty.
fn keypad_zone() -> ZoneSpec {
    const EMPTY: u32 = u32::MAX;
    let names = ["7", "8", "9", "-", "4", "5", "6", "+", "1", "2", "3"];
    ZoneSpec {
        name: "Keys".into(),
        kind: ZoneKind::Matrix,
        leds: 11,
        led_names: names.iter().map(|n| format!("Key: {n}")).collect(),
        matrix: Some(Matrix {
            height: 3,
            width: 4,
            map: vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, EMPTY],
        }),
    }
}

/// Remembers the latest colours and counts updates; logs every 50th.
pub struct Recorder {
    host: Host,
    kind: Kind,
    state: Mutex<(u64, Vec<Color>)>,
}

impl Recorder {
    pub fn new(host: Host, kind: Kind) -> Self {
        Self {
            host,
            kind,
            state: Mutex::new((0, Vec::new())),
        }
    }

    /// (number of updates, first LED colour)
    pub fn summary(&self) -> (u64, Color) {
        let s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        (s.0, s.1.first().copied().unwrap_or_default())
    }
}

impl DeviceHandler for Recorder {
    fn on_colors(&self, colors: &[Color]) {
        let count = {
            let mut s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            s.0 += 1;
            colors.clone_into(&mut s.1);
            s.0
        };
        if count % 50 == 1 {
            self.host.log(
                LogLevel::Debug,
                format!("[Kitchen Sink] {:?} update #{count}", self.kind),
            );
        }
    }
}

/// Hue (0..360) to a fully saturated colour.
/// One colour per LED around the hue wheel, starting at red.
pub fn rainbow(leds: usize) -> Vec<Color> {
    (0..leds)
        .map(|i| hue(u32::try_from(i * 360 / leds.max(1)).unwrap_or(0)))
        .collect()
}

/// `#RRGGBB` of the first LED, black when there is none.
pub fn first_hex(colors: &[Color]) -> String {
    let c = colors.first().copied().unwrap_or_default();
    format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)
}

pub fn hue(degrees: u32) -> Color {
    let h = degrees % 360;
    let x = u8::try_from((h % 60) * 255 / 60).unwrap_or(u8::MAX);
    match h / 60 {
        0 => Color::new(255, x, 0),
        1 => Color::new(255 - x, 255, 0),
        2 => Color::new(0, 255, x),
        3 => Color::new(0, 255 - x, 255),
        4 => Color::new(x, 0, 255),
        _ => Color::new(255, 0, 255 - x),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs_have_the_led_counts_their_zones_promise() {
        assert_eq!(Kind::Bulb.spec("x").led_count(), 1);
        assert_eq!(Kind::Strip.spec("x").led_count(), 16);
        assert_eq!(Kind::Keypad.spec("x").led_count(), 11);
        assert_eq!(Kind::Fan.spec("x").led_count(), 13);
    }

    #[test]
    fn keypad_map_references_every_key_once() {
        let zone = keypad_zone();
        let matrix = zone.matrix.unwrap();
        let mut used: Vec<u32> = matrix.map.into_iter().filter(|&i| i != u32::MAX).collect();
        used.sort_unstable();
        assert_eq!(used, (0..zone.leds).collect::<Vec<_>>());
    }

    #[test]
    fn keys_round_trip() {
        for k in Kind::ALL {
            assert_eq!(Kind::from_key(k.key()), Some(k));
        }
    }

    #[test]
    fn hue_wheel() {
        assert_eq!(hue(0), Color::new(255, 0, 0));
        assert_eq!(hue(120), Color::new(0, 255, 0));
        assert_eq!(hue(240), Color::new(0, 0, 255));
        assert_eq!(hue(360), hue(0));
    }

    #[test]
    fn rainbow_starts_red_and_shows_in_the_led_column() {
        let colors = rainbow(16);
        assert_eq!(colors.len(), 16);
        assert_eq!(first_hex(&colors), "#FF0000");
        assert_eq!(colors[8], hue(180));
        assert_eq!(first_hex(&[]), "#000000");
    }
}
