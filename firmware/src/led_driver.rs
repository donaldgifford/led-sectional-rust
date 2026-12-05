use esp_idf_svc::hal::gpio::OutputPin;
use esp_idf_svc::hal::peripheral::Peripheral;
use esp_idf_svc::hal::rmt::RmtChannel;
use led_sectional_core::led::{Color, LedState};
use smart_leds::SmartLedsWrite;
use smart_leds::RGB8;
use ws2812_esp32_rmt_driver::{Ws2812Esp32Rmt, Ws2812Esp32RmtDriverError};

pub struct LedDriver<'d> {
    driver: Ws2812Esp32Rmt<'d>,
}

impl<'d> LedDriver<'d> {
    /// Create a driver on the given RMT channel and data pin, e.g.
    /// `LedDriver::new(peripherals.rmt.channel0, peripherals.pins.gpio2)`.
    pub fn new<C: RmtChannel>(
        channel: impl Peripheral<P = C> + 'd,
        pin: impl Peripheral<P = impl OutputPin> + 'd,
    ) -> Result<Self, Ws2812Esp32RmtDriverError> {
        let driver = Ws2812Esp32Rmt::new(channel, pin)?;
        Ok(Self { driver })
    }

    /// Write the current LED state to the hardware strip.
    pub fn write(&mut self, state: &LedState) -> Result<(), Ws2812Esp32RmtDriverError> {
        let buf = state.brightness_scaled_buffer();
        let pixels: Vec<RGB8> = buf.iter().map(|c| to_rgb8(*c)).collect();
        self.driver.write(pixels.into_iter())
    }
}

fn to_rgb8(c: Color) -> RGB8 {
    RGB8 {
        r: c.r,
        g: c.g,
        b: c.b,
    }
}
