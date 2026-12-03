#[cfg(target_os = "nuttx")]
extern crate alloc;

#[cfg(target_os = "nuttx")]
#[allow(dead_code)]
mod color_probe;
#[cfg(all(feature = "dynamic-module", any(target_os = "nuttx", test)))]
mod dynamic_module;
#[cfg(target_os = "nuttx")]
#[allow(dead_code)]
mod lite;
#[cfg(all(target_os = "nuttx", not(feature = "dynamic-module")))]
mod widgets;

#[cfg(all(target_os = "nuttx", feature = "dynamic-module"))]
use mirui::app::App;
#[cfg(target_os = "nuttx")]
use mirui::surface::nuttx::{NuttxConfig, NuttxFbSurface};

#[cfg(target_os = "nuttx")]
#[unsafe(no_mangle)]
pub extern "C" fn mirui_main(_argc: i32, _argv: *const *const u8) -> i32 {
    let backend = match NuttxFbSurface::open(NuttxConfig::default()) {
        Ok(b) => b,
        Err(err) => {
            eprintln!("mirui-nuttx-demo: open backend failed: {err}");
            return 1;
        }
    };
    #[cfg(feature = "dynamic-module")]
    let mut app = {
        let mut app = App::new(backend);
        app.with_default_widgets().with_default_systems();
        dynamic_module::build(&mut app);
        app
    };
    #[cfg(not(feature = "dynamic-module"))]
    let mut app = {
        let mut app = mirui::gallery::demos::widgets::app_builder(backend).build();
        app.with_default_systems();
        widgets::build(&mut app);
        app
    };
    app.run();
    0
}
