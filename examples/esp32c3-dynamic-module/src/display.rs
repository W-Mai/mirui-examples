use embedded_hal::spi::SpiBus;
use esp_hal::{delay::Delay, gpio::Output};
use mirui::prelude::PhysicalRect;

pub const WIDTH: u16 = 160;
pub const HEIGHT: u16 = 80;

pub struct Display<'a, S> {
    spi: S,
    cs: Output<'a>,
    dc: Output<'a>,
}

impl<'a, S: SpiBus<u8>> Display<'a, S> {
    pub fn new(spi: S, cs: Output<'a>, dc: Output<'a>, mut reset: Output<'_>) -> Self {
        let delay = Delay::new();
        reset.set_low();
        delay.delay_millis(10);
        reset.set_high();
        delay.delay_millis(120);

        let mut display = Self { spi, cs, dc };
        display.command(0x11, &[]); // Sleep out.
        delay.delay_millis(120);
        display.command(0x36, &[0xa8]); // Landscape, BGR.
        display.command(0x3a, &[0x05]); // RGB565.
        display.command(0x21, &[]); // Display inversion on.
        display.command(0x13, &[]); // Normal mode.
        display.command(0x29, &[]); // Display on.
        delay.delay_millis(100);
        display
    }

    fn write(&mut self, bytes: &[u8]) {
        self.spi.write(bytes).expect("write LCD SPI");
        self.spi.flush().expect("flush LCD SPI");
    }

    fn command(&mut self, command: u8, data: &[u8]) {
        self.cs.set_low();
        self.dc.set_low();
        self.write(&[command]);
        self.dc.set_high();
        if !data.is_empty() {
            self.write(data);
        }
        self.cs.set_high();
    }

    pub fn flush(&mut self, pixels: &[u8], rect: PhysicalRect) {
        if rect.width() == 0 || rect.height() == 0 {
            return;
        }
        let x = rect.x() as usize;
        let y = rect.y() as usize;
        let w = rect.width() as usize;
        let h = rect.height() as usize;
        // ST7735S landscape RAM offsets for a 160 × 80 panel.
        self.address(0x2a, x as u16 + 1, (x + w) as u16);
        self.address(0x2b, y as u16 + 26, (y + h) as u16 + 25);
        self.cs.set_low();
        self.dc.set_low();
        self.write(&[0x2c]);
        self.dc.set_high();
        for row in y..y + h {
            let start = (row * usize::from(WIDTH) + x) * 2;
            self.write(&pixels[start..start + w * 2]);
        }
        self.cs.set_high();
    }

    fn address(&mut self, command: u8, start: u16, end: u16) {
        let [start_hi, start_lo] = start.to_be_bytes();
        let [end_hi, end_lo] = end.to_be_bytes();
        self.command(command, &[start_hi, start_lo, end_hi, end_lo]);
    }
}
