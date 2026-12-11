//! RGB LED Demo
//!
//! This example drives an SK68XX RGB LED, which is connected to a pin on the
//! official DevKits.
//!
//! The demo will leverage the [`smart_leds`](https://crates.io/crates/smart-leds)
//! crate functionality to circle through the HSV hue color space (with
//! saturation and value both at 255). Additionally, we apply a gamma correction
//! and limit the brightness to 10 (out of 255).
//!
//! The following wiring is assumed for ESP32:
//! - LED => GPIO33
//!
//! The following wiring is assumed for ESP32C3:
//! - LED => GPIO8
//!
//! The following wiring is assumed for ESP32C6, ESP32H2:
//! - LED => GPIO8
//!
//! The following wiring is assumed for ESP32S2:
//! - LED => GPIO18
//!
//! The following wiring is assumed for ESP32S3:
//! - LED => GPIO48
//!
//! The following wiring is assumed for ESP32S31:
//! - LED => GPIO60
//!
//! You might need to adjust the color order and timing types during the [`RmtSmartLeds`] initialization,
//! depending on what your board exactly has.

//% CHIPS: esp32 esp32c3 esp32c6 esp32h2 esp32s2 esp32s3

#![no_std]
#![no_main]

use core::cfg_select;
use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    rmt::{Rmt, RmtConfig, TxConfig},
    time::Rate,
};
use esp_hal_smartled::{RmtSmartLeds, buffer_size, color_order};
use smart_leds::{
    RGB8, SmartLedsWrite, brightness, gamma,
    hsv::{Hsv, hsv2rgb},
};

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal::main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    // Each devkit uses a unique GPIO for the RGB LED.
    cfg_select! {
        feature = "esp32" => {
            let led_pin = peripherals.GPIO33;
        }
        feature = "esp32c3" => {
            let led_pin = peripherals.GPIO8;
        }
        any(feature = "esp32c6", feature = "esp32h2") => {
            let led_pin = peripherals.GPIO8;
        }
        feature = "esp32s2" => {
            let led_pin = peripherals.GPIO18;
        }
        feature = "esp32s3" => {
            let led_pin = peripherals.GPIO48;
        }
        feature = "esp32s31" => {
            let led_pin = peripherals.GPIO60;
        }
    }

    // Configure RMT peripheral globally
    cfg_select! {
        feature = "esp32h2" => {
            let freq = Rate::from_mhz(32);
        }
        _ => {
            let freq = Rate::from_mhz(80);
        }
    }

    type LedColor = RGB8;
    let rmt = Rmt::new(peripherals.RMT, RmtConfig::default()).expect("Failed to initialize RMT0");
    // Configure color order and timing implementation as needed.
    let channel = rmt
        .tx_channel(
            // A tuple of adjacent channels gives the driver more RMT RAM blocks.
            (peripherals.RMT_CH0, peripherals.RMT_CH1),
            TxConfig::default().with_tick_rate(freq),
        )
        .expect("Failed to create an RMT channel");
    let mut led =
        RmtSmartLeds::<{ buffer_size::<LedColor>(1) }, _, LedColor, color_order::Grb>::new(
            esp_hal_smartled::WS2812_TIMING,
            channel,
            led_pin,
        )
        .unwrap();
    let delay = Delay::new();

    let mut color = Hsv {
        hue: 0,
        sat: 255,
        val: 255,
    };
    let mut data;

    loop {
        // Iterate over the rainbow!
        for hue in 0..=255 {
            color.hue = hue;
            // Convert from the HSV color space (where we can easily transition from one
            // color to the other) to the RGB color space that we can then send to the LED
            data = [hsv2rgb(color)];
            // When sending to the LED, we do a gamma correction first (see smart_leds
            // documentation for details) and then limit the brightness to 10 out of 255 so
            // that the output it's not too bright.
            led.write(brightness(gamma(data.iter().cloned()), 10))
                .unwrap();
            delay.delay_millis(20);
        }
    }
}
