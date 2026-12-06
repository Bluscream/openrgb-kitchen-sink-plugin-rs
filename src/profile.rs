//! OpenRGB profile hooks: what this plugin stores in a profile and how it applies it.
//!
//! When the user saves a profile with "Kitchen Sink" ticked under "Include In Profile",
//! OpenRGB calls `on_profile_save` and stores the returned JSON in the profile file. Loading
//! that profile calls `on_profile_about_to_load` first, then `on_profile_load` with the same
//! JSON (or `null` when the profile was saved without this plugin).
//!
//! Only per-profile behaviour goes in: the strip name, the animation and which demo devices
//! are shown. The `secret` field is deliberately left out: profiles are plain files that get
//! copied and shared, so credentials never belong in them.

use crate::devices::Kind;
use crate::settings::Settings;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

/// Format version written into every snapshot; bump it when the layout changes.
pub const VERSION: u32 = 1;

/// The JSON stored in a profile. Every field is optional on load so that a snapshot written by
/// a later version with fewer fields still applies what it can.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Snapshot {
    version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    strip_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fps: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    animate: Option<bool>,
    /// Keys of the demo devices that are hidden (removed from OpenRGB) in this profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hidden: Option<BTreeSet<String>>,
}

/// What `on_profile_save` returns.
pub fn save(settings: &Settings) -> Value {
    let snapshot = Snapshot {
        version: VERSION,
        strip_name: Some(settings.strip_name.clone()),
        fps: Some(settings.fps),
        animate: Some(settings.animate),
        hidden: Some(settings.disabled.clone()),
    };
    serde_json::to_value(snapshot).unwrap_or(Value::Null)
}

/// Outcome of [`load`].
#[derive(Debug, PartialEq, Eq)]
pub enum Loaded {
    /// The profile has no data for this plugin; nothing changed.
    Nothing,
    /// The snapshot was applied to the settings.
    Applied,
}

/// Applies a profile snapshot to `settings`. Invalid or newer-format data leaves `settings`
/// untouched and returns the reason, for the log.
pub fn load(settings: &mut Settings, data: &Value) -> Result<Loaded, String> {
    if data.is_null() {
        return Ok(Loaded::Nothing);
    }
    let snapshot: Snapshot =
        serde_json::from_value(data.clone()).map_err(|e| format!("invalid profile data: {e}"))?;
    if snapshot.version == 0 || snapshot.version > VERSION {
        return Err(format!(
            "profile data version {} not supported (expected 1..={VERSION})",
            snapshot.version
        ));
    }
    if let Some(name) = snapshot.strip_name {
        settings.strip_name = name;
    }
    if let Some(fps) = snapshot.fps {
        settings.fps = fps.clamp(1, 60);
    }
    if let Some(animate) = snapshot.animate {
        settings.animate = animate;
    }
    if let Some(hidden) = snapshot.hidden {
        // Unknown keys (a device a later version added) are dropped.
        settings.disabled = hidden
            .into_iter()
            .filter(|k| Kind::from_key(k).is_some())
            .collect();
    }
    Ok(Loaded::Applied)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn custom() -> Settings {
        let mut s = Settings {
            strip_name: "Desk".into(),
            secret: "hunter2".into(),
            fps: 42,
            animate: true,
            ..Settings::default()
        };
        s.set_enabled(Kind::Fan, false);
        s
    }

    #[test]
    fn round_trip_keeps_everything_but_the_secret() {
        let saved = save(&custom());
        let mut restored = Settings {
            secret: "local".into(),
            ..Settings::default()
        };
        assert_eq!(load(&mut restored, &saved), Ok(Loaded::Applied));
        assert_eq!(
            restored,
            Settings {
                secret: "local".into(),
                ..custom()
            }
        );
    }

    #[test]
    fn secret_is_never_saved() {
        let saved = save(&custom());
        let keys: BTreeSet<&str> = saved
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            BTreeSet::from(["version", "strip_name", "fps", "animate", "hidden"])
        );
        assert!(!saved.to_string().contains("hunter2"));
    }

    #[test]
    fn null_changes_nothing() {
        let mut s = custom();
        assert_eq!(load(&mut s, &Value::Null), Ok(Loaded::Nothing));
        assert_eq!(s, custom());
    }

    #[test]
    fn invalid_or_newer_data_is_ignored() {
        for bad in [
            json!("text"),
            json!([1, 2]),
            json!({"strip_name": "x"}),
            json!({"version": 0, "fps": 5}),
            json!({"version": 2, "fps": 5}),
            json!({"version": 1, "fps": "fast"}),
        ] {
            let mut s = custom();
            assert!(load(&mut s, &bad).is_err(), "{bad}");
            assert_eq!(s, custom(), "{bad}");
        }
    }

    #[test]
    fn partial_data_clamps_and_drops_unknown_devices() {
        let mut s = custom();
        let data = json!({"version": 1, "fps": 500, "hidden": ["ks-bulb", "ks-toaster"]});
        assert_eq!(load(&mut s, &data), Ok(Loaded::Applied));
        assert_eq!(s.fps, 60);
        assert_eq!(s.strip_name, "Desk");
        assert!(!s.enabled(Kind::Bulb));
        assert!(s.enabled(Kind::Fan));
        assert_eq!(s.disabled.len(), 1);
    }
}
