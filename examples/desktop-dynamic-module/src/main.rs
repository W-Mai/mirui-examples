use std::path::PathBuf;

use mirui::prelude::*;
use mirui::render::wgpu::WgpuRendererFactory;
use mirui::surface::wgpu_surface::WgpuSurface;
use mirvm::{MirvmAppExt, ModuleResourcesPlugin};

#[path = "../modules/hud.bind.rs"]
#[rustfmt::skip]
mod hud_bind;

const INITIAL_HUD_MIRX: &[u8] = include_bytes!("../modules/hud.mirx");

fn build_module_plugin(mirx_path: PathBuf) -> ModuleResourcesPlugin {
    let loader_path = mirx_path.clone();
    ModuleResourcesPlugin::new()
        .with_byte_loader(move |token| {
            if token == hud_bind::MODULE_NAME {
                let bytes =
                    std::fs::read(&loader_path).unwrap_or_else(|_| INITIAL_HUD_MIRX.to_vec());
                Some(Ok::<Vec<u8>, std::convert::Infallible>(bytes))
            } else {
                None
            }
        })
        .watch_file(hud_bind::MODULE_NAME, mirx_path)
        .on_sync(|ev| {
            eprintln!("[mirvm] {ev:?}");
        })
}

fn main() {
    let mirx_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("modules/hud.mirx");
    let backend =
        WgpuSurface::new("mirui dynamic module", 520, 320).expect("WGPU initialization failed");
    let mut app = App::with_factory(backend, WgpuRendererFactory::new());
    app.with_default_widgets()
        .with_default_systems()
        .add_plugin(build_module_plugin(mirx_path));

    app.install_module(hud_bind::MODULE_NAME)
        .expect("install HUD");
    let root = app.spawn_root().id();
    app.compose(root, hud_bind::panel());
    app.run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use mirui::ui::{IdMap, Style};

    #[test]
    fn headless_mounts_and_hot_reloads_preserving_model_state() -> Result<(), mirvm::VmError> {
        let mut app = App::headless(480, 320);
        app.with_default_widgets()
            .with_default_systems()
            .add_plugin(ModuleResourcesPlugin::new().with_byte_loader(|token| {
                (token == hud_bind::MODULE_NAME)
                    .then(|| Ok::<_, std::convert::Infallible>(INITIAL_HUD_MIRX.to_vec()))
            }));
        app.add_resource(MonoClock::manual(0));

        let system_count = app.systems.iter().count();
        let mut handle = hud_bind::Module::from_token(&mut app, hud_bind::MODULE_NAME)?;
        handle.install(&mut app)?;
        assert_eq!(app.systems.iter().count(), system_count + 1);
        let root = app.spawn_root().id();
        app.compose(root, hud_bind::panel());
        app.step();

        let id = |app: &App<_, _>, name| app.world.resource::<IdMap>().unwrap().get(name).unwrap();
        let card = id(&app, "hud_card");
        assert_eq!(
            app.world.get::<Style>(card).unwrap().border_radius,
            Fixed::from_int(12)
        );
        let pulse = id(&app, "hud_pulse");
        let start = app.world.get::<Style>(pulse).unwrap().layout.width;
        app.world
            .resource_mut::<MonoClock>()
            .unwrap()
            .advance_ms(50);
        app.step();
        assert_ne!(app.world.get::<Style>(pulse).unwrap().layout.width, start);

        let telemetry = handle.telemetry(&app).expect("resolve Telemetry model");
        assert_eq!(telemetry.rpm(&app)?, 2400);

        telemetry.rev_up(&mut app)?;
        telemetry.rev_up(&mut app)?;
        telemetry.toggle_mode(&mut app)?;

        let reloaded = mirvm::Module::from_mirx(INITIAL_HUD_MIRX)?;
        handle.reload(&mut app, &reloaded)?;
        handle.install(&mut app)?;
        assert_eq!(app.systems.iter().count(), system_count + 1);
        app.world
            .resource_mut::<MonoClock>()
            .unwrap()
            .advance_ms(50);
        app.step();
        let telemetry_after = handle
            .telemetry(&app)
            .expect("resolve Telemetry after reload");
        assert_eq!(telemetry_after.rpm(&app)?, 3200);
        assert!(telemetry_after.sport_mode(&app)?);
        Ok(())
    }
}
