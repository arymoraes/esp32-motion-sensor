use smart_leds::RGB8;
use ws2812_esp32_rmt_driver::{driver::color::LedPixelColorImpl, LedPixelEsp32Rmt, Ws2812Esp32Rmt};

use crate::error::AppError;

const LED_COUNT: usize = 30;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum LedState {
    On,
    Off,
}

pub struct LedStrip<'a> {
    inner: LedPixelEsp32Rmt<'a, RGB8, LedPixelColorImpl<3, 1, 0, 2, 255>>,
    on_color: RGB8,
    off_color: RGB8,
    state: LedState,
}

impl<'a> LedStrip<'a> {
    pub fn new(
        channel: esp_idf_hal::rmt::CHANNEL0,
        pin: esp_idf_hal::gpio::Gpio23,
    ) -> Result<Self, AppError> {
        log::info!("🔌 Initializing LedStrip on GPIO23 (WS2812B), LED_COUNT={}", LED_COUNT);

        let inner = Ws2812Esp32Rmt::new(channel, pin).map_err(|err| {
            log::error!("error initializing led strip: {:?}", err);
            AppError::Led
        })?;

        let on_color = RGB8 { r: 120, g: 120, b: 120 };
        let off_color = RGB8 { r: 0, g: 0, b: 0 };

        log::info!("✅ LedStrip initialized");

        Ok(Self {
            inner,
            on_color,
            off_color,
            state: LedState::Off,
        })
    }

    pub fn turn_on(&mut self) -> Result<(), AppError> {
        if self.state == LedState::On {
            log::debug!("💡 LedStrip::turn_on called but LEDs already ON (skipping write)");
            return Ok(());
        }

        log::info!("💡 Turning LEDs ON");
        self.write_solid(LED_COUNT, self.on_color)?;
        self.state = LedState::On;
        log::info!("✅ LEDs ON");
        Ok(())
    }

    pub fn turn_off(&mut self) -> Result<(), AppError> {
        if self.state == LedState::Off {
            log::debug!("💤 LedStrip::turn_off called but LEDs already OFF (skipping write)");
            return Ok(());
        }

        log::info!("💤 Turning LEDs OFF");
        self.write_solid(LED_COUNT, self.off_color)?;
        self.state = LedState::Off;
        log::info!("✅ LEDs OFF");
        Ok(())
    }

    pub fn is_on(&self) -> bool {
        self.state == LedState::On
    }

    fn write_solid(&mut self, n: usize, color: RGB8) -> Result<(), AppError> {
        log::debug!(
            "🧵 Writing {} LEDs (r={}, g={}, b={})",
            n,
            color.r,
            color.g,
            color.b
        );

        self.inner
            .write_nocopy((0..n).map(|_| color))
            .map_err(|err| {
                log::error!("error writing to led strip: {:?}", err);
                AppError::Led
            })?;

        Ok(())
    }
}
