use anyhow::Result;
use esp_idf_hal::gpio::PinDriver;
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_sys as _;
use smart_leds::{SmartLedsWrite, RGB8};
use std::time::{Duration, Instant};
use ws2812_esp32_rmt_driver::Ws2812Esp32Rmt;

fn write_solid(strip: &mut Ws2812Esp32Rmt, n: usize, color: RGB8) -> Result<()> {
    strip.write((0..n).map(|_| color))?;
    Ok(())
}

fn main() -> Result<()> {
esp_idf_sys::link_patches();


    let peripherals = Peripherals::take().unwrap();

    // PIR / motion sensor on GPIO4
    let motion = PinDriver::input(peripherals.pins.gpio4)?;

    // WS2812B data on GPIO18 (RMT channel 0)
    let mut strip = Ws2812Esp32Rmt::new(peripherals.rmt.channel0, peripherals.pins.gpio18)?;

    const LED_COUNT: usize = 30; // <-- change this
    let on = RGB8 { r: 120, g: 120, b: 120 };
    let off = RGB8 { r: 0, g: 0, b: 0 };

    write_solid(&mut strip, LED_COUNT, off)?;

    let mut off_at: Option<Instant> = None;

    loop {
        if motion.is_high() {
            write_solid(&mut strip, LED_COUNT, on)?;
            off_at = Some(Instant::now() + Duration::from_secs(5));
            println!("✅ Motion -> LEDs ON");
        }

        if let Some(t) = off_at {
            if Instant::now() >= t {
                write_solid(&mut strip, LED_COUNT, off)?;
                off_at = None;
                println!("💤 LEDs OFF");
            }
        }

        std::thread::sleep(Duration::from_millis(50));
    }
}
