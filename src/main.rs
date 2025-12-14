use anyhow::Result;
use esp_idf_hal::gpio::{PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_sys as _;
use std::time::{Duration, Instant};

use crate::led_strip::LedStrip;

pub mod error;
pub mod led_strip;

fn main() -> Result<()> {
    // Required for esp-idf-sys runtime patches
    esp_idf_sys::link_patches();

    let peripherals = Peripherals::take().unwrap();

    println!("\n🔧 Initializing hardware...");

    // Motion sensor on GPIO4
    let mut motion = PinDriver::input(peripherals.pins.gpio4)?;
    motion.set_pull(Pull::Down)?;
    println!("✅ Motion sensor on GPIO4");

    // WS2812B data on GPIO23
    // let mut strip = Ws2812Esp32Rmt::new(peripherals.rmt.channel0, peripherals.pins.gpio23)?;
    let mut strip = LedStrip::new(peripherals.rmt.channel0, peripherals.pins.gpio23)?;
    println!("✅ LED strip on GPIO23");

    // Start with LEDs OFF
    strip.turn_off()?;
    println!("\n🚀 Motion-activated lighting ready!");
    println!("   Waiting for motion...\n");

    // Edge detection + timer state
    let mut prev_motion = false;
    // let mut leds_on = false;
    let mut off_at: Option<Instant> = None;

    loop {
        let motion_now = motion.is_high();

        // Rising edge: LOW -> HIGH (motion detected!)
        if motion_now && !prev_motion {
            strip.turn_on()?;
            off_at = Some(Instant::now() + Duration::from_secs(60));
            println!("✅ Motion detected! LEDs ON for 60 seconds");
        }

        // If motion stays high, extend the timer
        if motion_now && strip.is_on() {
            off_at = Some(Instant::now() + Duration::from_secs(60));
        }

        // Turn off when timer expires
        if let Some(t) = off_at {
            if Instant::now() >= t && strip.is_on() {
                strip.turn_off()?;
                off_at = None;
                println!("💤 LEDs OFF - waiting for motion...");
            }
        }

        prev_motion = motion_now;
        std::thread::sleep(Duration::from_millis(50));
    }
}
