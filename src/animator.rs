//! Background thread that animates the strip and reports to the tab, to show that both
//! `Device::set_colors` and `Host::update_ui` work off the GUI thread.

use crate::devices::hue;
use crate::form::FRAMES;
use openrgb_plugin::ui::Update;
use openrgb_plugin::{Color, Device, Host};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};
use std::thread::JoinHandle;
use std::time::Duration;

pub struct Animator {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Animator {
    /// Animates `device` (held weakly: the animation ends when the device is removed).
    pub fn start(host: Host, device: &Arc<Device>, leds: usize, fps: u32) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let device: Weak<Device> = Arc::downgrade(device);
        let frame_time = Duration::from_millis(1000 / u64::from(fps.clamp(1, 60)));
        let stop_flag = Arc::clone(&stop);

        let thread = std::thread::spawn(move || {
            let mut frame: u32 = 0;
            while !stop_flag.load(Ordering::Relaxed) {
                let Some(device) = device.upgrade() else {
                    break;
                };
                let colors: Vec<Color> = (0..leds)
                    .map(|i| hue(frame * 6 + u32::try_from(i * 360 / leds.max(1)).unwrap_or(0)))
                    .collect();
                device.set_colors(&colors);
                drop(device);
                frame = frame.wrapping_add(1);
                if frame.is_multiple_of(10) {
                    host.update_ui(&Update::text(
                        FRAMES,
                        format!("Animation running: {frame} frames"),
                    ));
                }
                std::thread::sleep(frame_time);
            }
            host.update_ui(&Update::text(FRAMES, "Animation stopped."));
        });
        Self {
            stop,
            thread: Some(thread),
        }
    }
}

impl Drop for Animator {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            // The loop checks the flag at least once per frame (<= 1 s).
            let _ = thread.join();
        }
    }
}
