//! Persisted settings (`OpenRGB.json`, key `KitchenSinkPlugin`).

use crate::devices::Kind;
use openrgb_plugin::ui::Event;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub strip_name: String,
    pub secret: String,
    pub fps: u32,
    pub animate: bool,
    /// Keys of demo devices the user removed.
    pub disabled: BTreeSet<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            strip_name: Kind::Strip.default_name().into(),
            secret: String::new(),
            fps: 20,
            animate: false,
            disabled: BTreeSet::new(),
        }
    }
}

impl Settings {
    pub fn enabled(&self, kind: Kind) -> bool {
        !self.disabled.contains(kind.key())
    }

    pub fn set_enabled(&mut self, kind: Kind, enabled: bool) {
        if enabled {
            self.disabled.remove(kind.key());
        } else {
            self.disabled.insert(kind.key().into());
        }
    }

    pub fn name(&self, kind: Kind) -> String {
        if kind == Kind::Strip && !self.strip_name.trim().is_empty() {
            self.strip_name.trim().to_owned()
        } else {
            kind.default_name().to_owned()
        }
    }

    /// Takes the form inputs from any tab event.
    pub fn apply_inputs(&mut self, event: &Event) {
        if let Some(v) = event.text("strip_name") {
            v.clone_into(&mut self.strip_name);
        }
        if let Some(v) = event.text("secret") {
            v.clone_into(&mut self.secret);
        }
        if let Some(v) = event.int("fps") {
            self.fps = u32::try_from(v.clamp(1, 60)).unwrap_or(20);
        }
        if let Some(v) = event.check("animate") {
            self.animate = v;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(json: &str) -> Event {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn inputs_are_applied_and_clamped() {
        let mut s = Settings::default();
        s.apply_inputs(&event(
            r#"{"id":"save","event":"clicked","values":
                {"strip_name":"Desk","secret":"x","fps":500,"animate":true}}"#,
        ));
        assert_eq!(s.strip_name, "Desk");
        assert_eq!(s.secret, "x");
        assert_eq!(s.fps, 60);
        assert!(s.animate);
        assert_eq!(s.name(Kind::Strip), "Desk");
        assert_eq!(s.name(Kind::Bulb), Kind::Bulb.default_name());
    }

    #[test]
    fn blank_strip_name_falls_back() {
        let s = Settings {
            strip_name: "  ".into(),
            ..Settings::default()
        };
        assert_eq!(s.name(Kind::Strip), Kind::Strip.default_name());
    }

    #[test]
    fn enable_disable_and_old_json() {
        let mut s: Settings = serde_json::from_str(r#"{"fps": 5}"#).unwrap();
        assert_eq!(s.fps, 5);
        assert!(s.enabled(Kind::Fan));
        s.set_enabled(Kind::Fan, false);
        assert!(!s.enabled(Kind::Fan));
        s.set_enabled(Kind::Fan, true);
        assert!(s.disabled.is_empty());
    }
}
