//! Compiles the OpenRGB plugin shim. Needs Qt 6 matching your OpenRGB: set `QMAKE`.

fn main() -> Result<(), openrgb_plugin_build::Error> {
    openrgb_plugin_build::PluginBuild::new("org.bluscream.openrgb-kitchen-sink", "Kitchen Sink")
        .url("https://github.com/Bluscream/openrgb-kitchen-sink-plugin-rs")
        .build()
}
