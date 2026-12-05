# OpenRGB Kitchen Sink plugin (Rust)

An [OpenRGB](https://openrgb.org) plugin that exercises **every feature** of
[openrgb-plugin-rs](https://github.com/Bluscream/openrgb-plugin-rs), the SDK for writing OpenRGB
plugins in safe Rust. Created from
[openrgb-rust-plugin-template](https://github.com/Bluscream/openrgb-rust-plugin-template). Use it as a
reference for what the SDK can do, or as a smoke test after changing the SDK.

![The Kitchen Sink tab in OpenRGB](docs/tab.png)

| Feature | Where |
|---|---|
| Virtual devices of every zone layout: single LED, linear strip (16), matrix keypad (3x4 with an empty cell, named keys), two-zone fan | `src/devices.rs` |
| Colour callbacks from OpenRGB (picker, profiles, effects), counted per device | `Recorder` in `src/devices.rs` |
| Writing colours (`Device::set_colors`) and reading them back (`Device::colors`) | *Paint a rainbow*, *Read colours back* |
| Changing a device description at runtime (`Device::update`) | *Rename strip* |
| Adding and removing devices at runtime | *Show* checkboxes in the device table |
| Settings persisted in `OpenRGB.json` (`Host::settings` / `save_settings`) | *Save settings* |
| Logging at every level | *Write a line at every log level* |
| Every settings-tab item: group (form and plain), label, text, password, int, checkbox, button, table with checkboxes | `src/form.rs` |
| Updating colours and the tab from a background thread | *Animate the strip* (`src/animator.rs`) |
| Panic safety: a panic in plugin code is caught and logged, OpenRGB keeps running | *Panic inside the plugin* |

## Build

MSVC Rust toolchain on Windows (GCC/Clang on Linux) and Qt 6 matching your OpenRGB (official
OpenRGB 1.1 for Windows: Qt 6.8.3, `win64_msvc2022_64`):

```sh
QMAKE=/path/to/Qt/6.8.3/<kit>/bin/qmake cargo build --release
```

Copy `target/release/openrgb_kitchen_sink.dll` (Linux: `libopenrgb_kitchen_sink.so`) into
`%APPDATA%\OpenRGB\plugins` (Linux: `~/.config/OpenRGB/plugins`).

Unit tests link the Qt shim, so Qt's `bin` directory must be on `PATH` (Windows) or the Qt
libraries findable (Linux): `cargo test`.

## Tested

Windows, OpenRGB 1.1+ (Qt 6.8.3, MSVC): all four devices register; every button works, including the
panic button (logged as `plugin panicked in on_ui_event`, OpenRGB stays up); settings persist; the
animation runs and updates the tab from its thread.

## License

GPL-2.0-or-later, like OpenRGB.
