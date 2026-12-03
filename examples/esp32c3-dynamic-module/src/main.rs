#![no_std]
#![no_main]

use esp_hal::{
    gpio::{Level, Output, OutputConfig},
    spi::{
        Mode,
        master::{Config, Spi},
    },
    time::{Instant, Rate},
};
use mirui::{prelude::*, render::texture::ColorFormat, surface::framebuf::FramebufSurface};
use mirvm::MirvmAppExt;

mod display;

const PANEL_MIRX: &[u8] = include_bytes!("../modules/panel.mirx");

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal::main]
fn main() -> ! {
    let p = esp_hal::init(esp_hal::Config::default());
    esp_alloc::heap_allocator!(size: 72 * 1024);
    let spi = Spi::new(
        p.SPI2,
        Config::default()
            .with_frequency(Rate::from_mhz(32))
            .with_mode(Mode::_0),
    )
    .expect("initialize SPI2")
    .with_sck(p.GPIO5)
    .with_mosi(p.GPIO4);
    let mut lcd = display::Display::new(
        spi,
        Output::new(p.GPIO6, Level::High, OutputConfig::default()),
        Output::new(p.GPIO7, Level::Low, OutputConfig::default()),
        Output::new(p.GPIO3, Level::High, OutputConfig::default()),
    );
    let _backlight = Output::new(p.GPIO2, Level::High, OutputConfig::default());
    let surface = FramebufSurface::with_format(
        display::WIDTH,
        display::HEIGHT,
        ColorFormat::RGB565Swapped,
        move |pixels, rect| lcd.flush(pixels, rect),
    );
    mirui::core::time::set_clock(clock_ns);
    let mut app = App::new(surface);
    app.with_default_widgets().with_default_systems();
    app.add_resource(MonoClock::from_time_source());
    let module = mirvm::Module::from_mirx(PANEL_MIRX).expect("valid panel MIRX");
    let panel = app.load_module(&module).expect("load panel");
    app.install_module(&panel).expect("install panel");
    let root = app.spawn_root().id();
    app.compose(root, panel.mount("panel"));
    app.run();
    loop {
        core::hint::spin_loop();
    }
}

fn clock_ns() -> u64 {
    Instant::now()
        .duration_since_epoch()
        .as_micros()
        .saturating_mul(1000)
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    esp_println::println!("{info}");
    loop {
        core::hint::spin_loop();
    }
}
