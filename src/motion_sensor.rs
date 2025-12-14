use esp_idf_hal::gpio::{Gpio4, Input, PinDriver, Pull};

use crate::error::AppError;

pub struct MotionSensor<'a> {
    inner: PinDriver<'a, Gpio4, Input>,
    prev_motion: bool,
}

impl<'a> MotionSensor<'a> {
    pub fn new(pin: Gpio4) -> Result<Self, AppError> {
        let mut inner = PinDriver::input(pin).map_err(|err| {
            log::error!("error initializing motion sensor: {:?}", err);
            AppError::MotionSensor
        })?;

        inner.set_pull(Pull::Down).map_err(|err| {
            log::error!("failed to set pull-down: {:?}", err);
            AppError::MotionSensor
        })?;

        log::info!("✅ Motion sensor initialized on GPIO4 (pull-down enabled)");

        Ok(Self {
            inner,
            prev_motion: false,
        })
    }

    /// Returns `true` only when *new* motion is detected (LOW -> HIGH).
    pub fn poll(&mut self) -> bool {
        let motion_now = self.inner.is_high();

        let rising_edge = motion_now && !self.prev_motion;

        if rising_edge {
            log::info!("🚶 Motion detected (rising edge)");
        }

        self.prev_motion = motion_now;

        rising_edge
    }

    /// Returns current raw state (HIGH/LOW) after the last poll.
    pub fn is_detecting(&self) -> bool {
        self.prev_motion
    }
}
