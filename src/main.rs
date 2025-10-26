use esp_idf_hal::gpio::PinDriver;
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_sys as _;
use std::{thread, time::Duration};

mod http;
mod wifi;

fn main() {
    // It is necessary to call this function once. Otherwise some patches to the runtime
    // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
    esp_idf_svc::sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();

    // Initialize Wi-fi related functionality
    wifi::init();

    let peripherals = Peripherals::take().unwrap();
    // Motion sensor is wired at GPI04
    let motion_sensor = PinDriver::input(peripherals.pins.gpio4).unwrap();

    println!("Motion sensor initialized on GPIO4");

    loop {
        // Read the motion sensor pin state
        let motion_detected = motion_sensor.is_high();

        if motion_detected {
            http::handle_movement();
        } else {
            println!("No motion detected.");
        }

        // Delay for 1 second
        thread::sleep(Duration::from_secs(1));
    }
}
