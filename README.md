<p align="center"><img src="docs/banner.png" alt="OpenRGB Kitchen Sink plugin (Rust)" width="100%"></p>

<p align="center">
  <a href="https://github.com/Bluscream/openrgb-kitchen-sink-plugin-rs/releases/latest"><img src="https://img.shields.io/github/v/release/Bluscream/openrgb-kitchen-sink-plugin-rs" alt="Latest release"></a>
  <a href="https://github.com/Bluscream/openrgb-kitchen-sink-plugin-rs/releases"><img src="https://img.shields.io/github/downloads/Bluscream/openrgb-kitchen-sink-plugin-rs/total" alt="Downloads"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Bluscream/openrgb-kitchen-sink-plugin-rs" alt="Licence"></a>
  <a href="https://github.com/Bluscream/openrgb-kitchen-sink-plugin-rs/commits/main"><img src="https://img.shields.io/github/last-commit/Bluscream/openrgb-kitchen-sink-plugin-rs" alt="Last commit"></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/Rust-2024_edition-CE422B?logo=rust" alt="Rust"></a>
  <a href="https://openrgb.org"><img src="https://img.shields.io/badge/OpenRGB_plugin_API-5-5B2C83" alt="OpenRGB plugin API 5"></a>
  <a href="#install"><img src="https://img.shields.io/badge/platform-Windows_x64_(Linux_pending)-0078D6" alt="Platform: Windows x64, Linux pending"></a>
</p>

# OpenRGB Kitchen Sink plugin (Rust)

An [OpenRGB](https://openrgb.org) plugin that exercises **every feature** of
[openrgb-plugin-rs](https://github.com/Bluscream/openrgb-plugin-rs), the SDK for writing OpenRGB
plugins in safe Rust. Created from
[openrgb-plugin-template-rs](https://github.com/Bluscream/openrgb-plugin-template-rs). Use it as a
reference for what the SDK can do, or as a smoke test after changing the SDK.

<details><summary><b>Click to show the screenshots</b></summary>

<table>
<tr><td width="50%" valign="top"><sub>Plugin tab</sub><br><b>After 'Paint a rainbow on every device'</b><br><a href="docs/screenshots/tab-kitchen-sink-rainbow.png"><img src="docs/screenshots/tab-kitchen-sink-rainbow.png" alt="After 'Paint a rainbow on every device'" width="100%"></a></td><td width="50%" valign="top"><sub>Plugin tab</sub><br><b>Kitchen Sink tab</b><br><a href="docs/screenshots/tab-kitchen-sink.png"><img src="docs/screenshots/tab-kitchen-sink.png" alt="Kitchen Sink tab" width="100%"></a></td></tr>
<tr><td width="50%" valign="top"><sub>OpenRGB</sub><br><b>The plugin's devices in OpenRGB's Devices tab</b><br><a href="docs/screenshots/devices.png"><img src="docs/screenshots/devices.png" alt="The plugin's devices in OpenRGB's Devices tab" width="100%"></a></td><td width="50%" valign="top"><sub>OpenRGB</sub><br><b>The plugin's entry in Settings > Plugins</b><br><a href="docs/screenshots/plugin-list.png"><img src="docs/screenshots/plugin-list.png" alt="The plugin's entry in Settings > Plugins" width="100%"></a></td></tr>
</table>

Regenerate with `pwsh tools/screenshots.ps1` after a release build. It runs a separate OpenRGB with a throwaway configuration and placeholder data (`tools/screenshots/`), so nothing personal shows up.

</details>

> [!NOTE]
> This project was written largely by AI coding agents (Anthropic's Claude) under the maintainer's direction and review. It has unit tests and was tested live (see *Tested*), but expect rough edges; issues and reports are welcome.

## Features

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
| OpenRGB profile hooks (`on_profile_save` / `on_profile_about_to_load` / `on_profile_load`) | `src/profile.rs` |

## Profiles

Tick *Kitchen Sink Rust Plugin* under *Include In Profile* when saving an OpenRGB profile and
the profile stores the strip name, the animation speed and on/off state, and which demo devices
are shown. Loading the profile restores them (devices are added or removed, the tab updates)
and writes them to `OpenRGB.json`, so they survive a restart. The *Secret* field is never
stored in a profile. Profile data from an unknown or newer format is ignored and logged.

## Install

One line, from the latest release (Windows x64 builds only so far; on other systems the script
says so and stops):

```powershell
# PowerShell (Windows PowerShell 5.1 or PowerShell 7)
irm https://raw.githubusercontent.com/Bluscream/openrgb-kitchen-sink-plugin-rs/main/tools/install.ps1 | iex
```

```sh
# sh (Git Bash / MSYS2 on Windows; Linux and macOS once builds exist)
curl -fsSL https://raw.githubusercontent.com/Bluscream/openrgb-kitchen-sink-plugin-rs/main/tools/install.sh | sh
```

The scripts verify the download against the release's `SHA256SUMS` and copy the DLL into OpenRGB's
plugins folder (`%APPDATA%\OpenRGB\plugins`, elsewhere `$XDG_CONFIG_HOME/OpenRGB/plugins` or
`~/.config/OpenRGB/plugins`). If OpenRGB is running they ask whether to restart it (default no;
it is closed gracefully, then started again with the same arguments). Options:

| PowerShell | sh | Environment | Effect |
|---|---|---|---|
| `-PluginsDir <dir>` | `--plugins-dir <dir>` | `OPENRGB_PLUGINS_DIR` | install into another folder |
| `-Yes` | `--yes` | `OPENRGB_RESTART=yes` | restart a running OpenRGB without asking |
| `-NoRestart` | `--no-restart` | `OPENRGB_RESTART=no` | never restart; only warn |

Options with the one-liners: `& ([scriptblock]::Create((irm <url>))) -Yes` and
`curl -fsSL <url> | sh -s -- --yes`. Without a terminal (CI, no `/dev/tty`) they never ask.

Or by hand:

Download **[openrgb_kitchen_sink_plugin-windows-x64.zip](https://github.com/Bluscream/openrgb-kitchen-sink-plugin-rs/releases/latest/download/openrgb_kitchen_sink_plugin-windows-x64.zip)**
from the [latest release](https://github.com/Bluscream/openrgb-kitchen-sink-plugin-rs/releases/latest)
(Windows x64, OpenRGB 1.1+, Qt 6.8.3), put `openrgb_kitchen_sink_plugin.dll` into
`%APPDATA%\OpenRGB\plugins` and restart OpenRGB.

## Build

MSVC Rust toolchain on Windows (GCC/Clang on Linux) and Qt 6 matching your OpenRGB (official
OpenRGB 1.1 for Windows: Qt 6.8.3, `win64_msvc2022_64`):

```sh
QMAKE=/path/to/Qt/6.8.3/<kit>/bin/qmake cargo build --release
```

Copy `target/release/openrgb_kitchen_sink_plugin.dll` (Linux: `libopenrgb_kitchen_sink_plugin.so`) into
`%APPDATA%\OpenRGB\plugins` (Linux: `~/.config/OpenRGB/plugins`).

Unit tests link the Qt shim, so Qt's `bin` directory must be on `PATH` (Windows) or the Qt
libraries findable (Linux): `cargo test`.

## Tested

Windows, OpenRGB 1.1+ (Qt 6.8.3, MSVC): all four devices register; every button works, including the
panic button (logged as `plugin panicked in on_ui_event`, OpenRGB stays up); settings persist; the
animation runs and updates the tab from its thread.

## Logos and trademarks

The plugin icon (`docs/icon.png`, regenerated by `tools/icon/make-icon.ps1`) combines:

- The OpenRGB logo (256 px image of `qt/OpenRGB.ico` from [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB), GPL-2.0), unmodified apart from scaling. It belongs to the OpenRGB project and is used here only to identify what the plugin is for; this plugin is not an official OpenRGB plugin.
- The [Rust logo](https://github.com/rust-lang/rust-artwork/tree/master/logo) (`rust-logo.svg`) by the Rust Foundation, licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/); changed: recoloured to Rust orange (#CE422B), rotated and scaled (`tools/icon/make-badge.ps1`). Rust and the Rust logo are trademarks of the Rust Foundation; this project is not official or endorsed by the Rust Project.

## License

The source is [0BSD](LICENSE): use it for anything, no attribution needed. The logos in `tools/icon` and `docs/icon.png` keep their own licences (see *Logos and trademarks*).

Built plugins are a different matter: the DLL / .so links OpenRGB's GPL-2.0-or-later plugin interface (vendored in [openrgb-plugin-rs](https://github.com/Bluscream/openrgb-plugin-rs)) and Qt (LGPL-3.0), and is loaded into OpenRGB (GPL-2.0-or-later). Whoever distributes a built plugin should treat the binary as GPL-2.0-or-later and comply with the Qt licence. This is a summary, not legal advice.
