//! The settings tab: uses every item kind the SDK offers.

use crate::devices::Kind;
use crate::settings::Settings;
use openrgb_plugin::ui::{Form, Item, Row};

pub const STATUS: &str = "status";
pub const FRAMES: &str = "frames";
pub const DEVICES: &str = "devices";

/// One table row per demo device: checkbox = device present in OpenRGB.
pub fn device_rows(settings: &Settings, summaries: &[(Kind, u64, String)]) -> Vec<Row> {
    Kind::ALL
        .into_iter()
        .map(|kind| {
            let (updates, color) = summaries
                .iter()
                .find(|(k, _, _)| *k == kind)
                .map_or((0, String::from("-")), |(_, n, c)| (*n, c.clone()));
            Row {
                key: kind.key().into(),
                checked: Some(settings.enabled(kind)),
                cells: vec![
                    settings.name(kind),
                    kind.layout().into(),
                    updates.to_string(),
                    color,
                ],
                tooltip: "Untick to remove the device from OpenRGB".into(),
            }
        })
        .collect()
}

fn text(id: &str, label: &str, value: &str, placeholder: &str, tooltip: &str) -> Item {
    Item::Text {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        placeholder: placeholder.into(),
        tooltip: tooltip.into(),
    }
}

fn button(id: &str, label: &str) -> Item {
    Item::Button {
        id: id.into(),
        label: label.into(),
    }
}

fn settings_group(s: &Settings) -> Item {
    Item::Group {
        title: "Settings (saved in OpenRGB.json)".into(),
        form: true,
        stretch: false,
        items: vec![
            text(
                "strip_name",
                "Strip name",
                &s.strip_name,
                "Kitchen Sink Strip",
                "Applied with 'Rename strip'",
            ),
            Item::Password {
                id: "secret".into(),
                label: "Secret".into(),
                value: s.secret.clone(),
                placeholder: "masked input".into(),
                tooltip: "Demonstrates the password field".into(),
            },
            Item::Int {
                id: "fps".into(),
                label: "Animation speed".into(),
                value: i64::from(s.fps),
                min: 1,
                max: 60,
                step: 1,
                suffix: " fps".into(),
                tooltip: "Frames per second of the strip animation".into(),
            },
            Item::Check {
                id: "animate".into(),
                label: "Animate the strip from a background thread".into(),
                value: s.animate,
                tooltip: "Updates colours and this tab from a non-GUI thread".into(),
            },
            button("save", "Save settings"),
        ],
    }
}

fn actions_group() -> Item {
    Item::Group {
        title: "Actions".into(),
        form: false,
        stretch: false,
        items: vec![
            button("rainbow", "Paint a rainbow on every device"),
            button("read", "Read colours back from OpenRGB"),
            button("rename", "Rename strip"),
            button("log", "Write a line at every log level"),
            button(
                "panic",
                "Panic inside the plugin (caught, OpenRGB keeps running)",
            ),
            Item::Label {
                id: STATUS.into(),
                text: "Ready.".into(),
            },
            Item::Label {
                id: FRAMES.into(),
                text: "Animation stopped.".into(),
            },
        ],
    }
}

pub fn build(settings: &Settings, summaries: &[(Kind, u64, String)]) -> Form {
    Form {
        items: vec![
            Item::Label {
                id: String::new(),
                text: "Every element on this tab is described in Rust (openrgb-plugin-rs) and \
                       drawn by the C++ shim."
                    .into(),
            },
            // Item::Columns puts items side by side; Item::Stack stacks them without a frame.
            Item::Columns {
                stretch: true,
                items: vec![
                    Item::Stack {
                        stretch: false,
                        items: vec![settings_group(settings), actions_group()],
                    },
                    Item::Group {
                        title: "Devices".into(),
                        form: false,
                        stretch: true,
                        items: vec![Item::Table {
                            id: DEVICES.into(),
                            columns: vec![
                                "Show".into(),
                                "Name".into(),
                                "Layout".into(),
                                "Updates from OpenRGB".into(),
                                "LED 1".into(),
                            ],
                            rows: device_rows(settings, summaries),
                            stretch: true,
                        }],
                    },
                ],
            },
        ],
    }
}
