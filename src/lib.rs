//! Kitchen-sink OpenRGB plugin: exercises every feature of openrgb-plugin-rs.
//!
//! - four virtual devices covering every zone layout (single, linear, matrix, multi-zone),
//! - colour callbacks from OpenRGB (counted per device),
//! - writing colours to devices and reading them back, renaming a device (`Device::update`),
//! - adding/removing devices at runtime (table checkboxes),
//! - settings persisted in OpenRGB.json,
//! - OpenRGB profile hooks (strip, animation and device visibility saved per profile),
//! - logging at every level,
//! - a settings tab using every item kind, updated from a background thread,
//! - a deliberate panic, to show that the SDK catches it and OpenRGB keeps running.

mod animator;
mod devices;
mod form;
mod profile;
mod settings;

use animator::Animator;
use devices::{Kind, Recorder, first_hex, rainbow};
use openrgb_plugin::ui::{Event, Form, Update};
use openrgb_plugin::{Device, Host, LogLevel, Plugin, PluginInfo, export_plugin};
use serde_json::Value;
use settings::Settings;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

struct Live {
    device: Arc<Device>,
    recorder: Arc<Recorder>,
    leds: usize,
}

#[derive(Default)]
struct State {
    host: Option<Host>,
    settings: Settings,
    devices: HashMap<Kind, Live>,
    animator: Option<Animator>,
}

#[derive(Default)]
struct KitchenSink {
    state: Mutex<State>,
}

fn log(host: &Host, level: LogLevel, message: &str) {
    host.log(level, format!("[Kitchen Sink] {message}"));
}

impl State {
    fn summaries(&self) -> Vec<(Kind, u64, String)> {
        self.devices
            .iter()
            .map(|(kind, live)| {
                // Updates counted from OpenRGB; LED 1 as the device holds it now, whoever set it.
                let (n, _) = live.recorder.summary();
                (*kind, n, first_hex(&live.device.colors()))
            })
            .collect()
    }

    /// Creates enabled devices that are missing and drops disabled ones.
    fn sync_devices(&mut self) {
        let Some(host) = self.host.clone() else {
            return;
        };
        let settings = &self.settings;
        self.devices.retain(|kind, _| settings.enabled(*kind));
        for kind in Kind::ALL {
            if !self.settings.enabled(kind) || self.devices.contains_key(&kind) {
                continue;
            }
            let spec = kind.spec(&self.settings.name(kind));
            let recorder = Arc::new(Recorder::new(host.clone(), kind));
            match host.create_device(&spec, recorder.clone()) {
                Ok(device) => {
                    let live = Live {
                        device: Arc::new(device),
                        recorder,
                        leds: spec.led_count(),
                    };
                    self.devices.insert(kind, live);
                }
                Err(e) => log(&host, LogLevel::Error, &e.to_string()),
            }
        }
        self.restart_animation();
    }

    fn restart_animation(&mut self) {
        self.animator = None; // stops and joins the old thread
        if let (true, Some(host), Some(strip)) = (
            self.settings.animate,
            self.host.clone(),
            self.devices.get(&Kind::Strip),
        ) {
            self.animator = Some(Animator::start(
                host,
                &strip.device,
                strip.leds,
                self.settings.fps,
            ));
        }
    }

    fn status(&self, text: impl Into<String>) {
        if let Some(host) = &self.host {
            host.update_ui(&Update::text(form::STATUS, text));
        }
    }

    fn refresh_table(&self) {
        if let Some(host) = &self.host {
            let rows = form::device_rows(&self.settings, &self.summaries());
            host.update_ui(&Update::rows(form::DEVICES, rows));
        }
    }

    fn save(&self) {
        if let Some(host) = &self.host {
            let result = host.save_settings(&self.settings);
            self.status(match result {
                Ok(()) => "Settings saved.".to_owned(),
                Err(e) => format!("Saving failed: {e}"),
            });
        }
    }

    fn rainbow(&self) {
        for live in self.devices.values() {
            live.device.set_colors(&rainbow(live.leds));
        }
        self.status(format!(
            "Painted {} devices (set_colors does not call the handlers).",
            self.devices.len()
        ));
        // set_colors bypasses the colour handlers, so the table has to be refreshed here.
        self.refresh_table();
    }

    fn read_back(&self) {
        let mut parts: Vec<String> = self
            .devices
            .iter()
            .map(|(kind, live)| {
                let colors = live.device.colors();
                let c = colors.first().copied().unwrap_or_default();
                format!(
                    "{kind:?}: {} LEDs, first #{:02X}{:02X}{:02X}",
                    colors.len(),
                    c.r,
                    c.g,
                    c.b
                )
            })
            .collect();
        parts.sort();
        self.status(parts.join(" | "));
        self.refresh_table();
    }

    fn rename_strip(&self) {
        let name = self.settings.name(Kind::Strip);
        if let Some(strip) = self.devices.get(&Kind::Strip) {
            strip.device.update(&Kind::Strip.spec(&name));
            self.status(format!("Strip renamed to '{name}'."));
        }
    }

    fn log_all_levels(&self) {
        if let Some(host) = &self.host {
            for level in [
                LogLevel::Error,
                LogLevel::Warning,
                LogLevel::Info,
                LogLevel::Verbose,
                LogLevel::Debug,
                LogLevel::Trace,
            ] {
                log(host, level, &format!("log line at {level:?}"));
            }
            self.status("Wrote one line per log level (raise the log level to see all).");
        }
    }

    fn toggle_device(&mut self, event: &Event) {
        let (Some(kind), Some(checked)) =
            (event.key.as_deref().and_then(Kind::from_key), event.checked)
        else {
            return;
        };
        self.settings.set_enabled(kind, checked);
        self.sync_devices();
        self.save();
        self.refresh_table();
    }

    /// After a profile changed the settings: devices, strip name, animation, tab and
    /// OpenRGB.json all follow, so a restart keeps the profile's state.
    fn apply_profile(&mut self) {
        self.sync_devices(); // adds/removes devices and restarts the animation
        let name = self.settings.name(Kind::Strip);
        if let Some(strip) = self.devices.get(&Kind::Strip) {
            strip.device.update(&Kind::Strip.spec(&name));
        }
        if let Some(host) = &self.host {
            host.update_ui(&Update::value(
                "strip_name",
                self.settings.strip_name.clone(),
            ));
            host.update_ui(&Update::value("fps", self.settings.fps));
            host.update_ui(&Update::value("animate", self.settings.animate));
        }
        self.save();
        self.refresh_table();
        self.status("Profile loaded.");
    }
}

impl KitchenSink {
    fn state(&self) -> MutexGuard<'_, State> {
        // The panic button poisons nothing (it panics before locking), but be robust anyway.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Plugin-list icon, generated by `tools/icon/make-icon.ps1`.
const ICON_PNG: &[u8] = include_bytes!("../docs/icon.png");

impl Plugin for KitchenSink {
    fn info(&self) -> PluginInfo {
        PluginInfo {
            description: "Exercises every feature of openrgb-plugin-rs".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            url: "https://github.com/Bluscream/openrgb-kitchen-sink-plugin-rs".into(),
            tab_label: "Kitchen Sink".into(),
            icon_png: ICON_PNG.to_vec(),
            ..PluginInfo::new("KitchenSinkPlugin", "Kitchen Sink Rust Plugin")
        }
    }

    fn load(&self, host: Host) {
        let settings = host.settings::<Settings>().unwrap_or_else(|e| {
            log(&host, LogLevel::Warning, &format!("settings reset: {e}"));
            Settings::default()
        });
        log(&host, LogLevel::Info, "loaded");
        let mut state = self.state();
        state.host = Some(host);
        state.settings = settings;
        state.sync_devices();
    }

    fn unload(&self) {
        let mut state = self.state();
        state.animator = None;
        state.devices.clear(); // dropping devices removes them from OpenRGB
    }

    fn ui(&self) -> Option<Form> {
        let state = self.state();
        Some(form::build(&state.settings, &state.summaries()))
    }

    fn on_ui_event(&self, event: Event) {
        assert!(
            event.id != "panic",
            "kitchen-sink panic button: this panic is caught by openrgb-plugin"
        );
        let mut state = self.state();
        state.settings.apply_inputs(&event);
        match event.id.as_str() {
            "save" => {
                state.save();
                state.restart_animation();
                state.refresh_table();
            }
            "rainbow" => state.rainbow(),
            "read" => state.read_back(),
            "rename" => {
                state.rename_strip();
                state.refresh_table();
            }
            "log" => state.log_all_levels(),
            form::DEVICES => state.toggle_device(&event),
            _ => {}
        }
    }

    // Profile hooks: see src/profile.rs for what goes into a profile (and what never does).

    fn on_profile_about_to_load(&self) {
        // Nothing to tear down here; the hook is logged so it shows up in OpenRGB's log.
        if let Some(host) = &self.state().host {
            log(host, LogLevel::Debug, "profile about to load");
        }
    }

    fn on_profile_load(&self, data: Value) {
        let mut state = self.state();
        let Some(host) = state.host.clone() else {
            return;
        };
        match profile::load(&mut state.settings, &data) {
            Ok(profile::Loaded::Nothing) => {
                log(&host, LogLevel::Debug, "profile has no Kitchen Sink data");
            }
            Ok(profile::Loaded::Applied) => {
                state.apply_profile();
                log(&host, LogLevel::Info, "profile applied");
            }
            Err(e) => log(&host, LogLevel::Warning, &format!("profile ignored: {e}")),
        }
    }

    fn on_profile_save(&self) -> Value {
        profile::save(&self.state().settings)
    }
}

export_plugin!(KitchenSink::default());

#[cfg(test)]
mod icon_tests {
    /// The embedded plugin-list icon is a 525x525 RGBA PNG (the size the official OpenRGB
    /// Effects plugin uses).
    #[test]
    fn icon_is_525_rgba_png() {
        let png = super::ICON_PNG;
        assert_eq!(png.get(..8), Some(&b"\x89PNG\r\n\x1a\n"[..]));
        assert_eq!(png.get(12..16), Some(&b"IHDR"[..]));
        // Width, height (big-endian 525 = 0x020D), bit depth 8, colour type 6 (RGBA).
        assert_eq!(png.get(16..26), Some(&[0, 0, 2, 13, 0, 0, 2, 13, 8, 6][..]));
    }
}
