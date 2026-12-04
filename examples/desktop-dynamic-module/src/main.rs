use std::{cell::Cell, path::PathBuf, rc::Rc};

use mirui::prelude::*;
use mirui::render::wgpu::WgpuRendererFactory;
use mirui::surface::wgpu_surface::WgpuSurface;
use mirvm::{MirvmAppExt, ModuleResourcesPlugin};

#[path = "../modules/hud.bind.rs"]
#[rustfmt::skip]
mod hud_bind;

const INITIAL_HUD_MIRX: &[u8] = include_bytes!("../modules/hud.mirx");

fn build_module_plugin(mirx_path: PathBuf, reloaded: Rc<Cell<bool>>) -> ModuleResourcesPlugin {
    ModuleResourcesPlugin::new()
        .with_watched_file_fallback(hud_bind::MODULE_NAME, mirx_path, INITIAL_HUD_MIRX)
        .on_sync(move |ev| {
            eprintln!("[mirvm] {ev:?}");
            if ev.token == hud_bind::MODULE_NAME && ev.is_reload && ev.error.is_none() {
                reloaded.set(true);
            }
        })
}

fn main() {
    let mirx_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("modules/hud.mirx");
    let hud_reloaded = Rc::new(Cell::new(false));
    let backend =
        WgpuSurface::new("mirui dynamic module", 520, 320).expect("WGPU initialization failed");
    let mut app = App::with_factory(backend, WgpuRendererFactory::new());
    app.with_default_widgets()
        .with_default_systems()
        .add_plugin(build_module_plugin(mirx_path, Rc::clone(&hud_reloaded)));

    app.install_module(hud_bind::MODULE_NAME)
        .expect("install HUD");
    let root = app.spawn_root().id();
    app.compose(root, hud_bind::panel());
    while !app.tick() {
        if hud_reloaded.replace(false)
            && let Err(err) = app.install_module(hud_bind::MODULE_NAME)
        {
            eprintln!("[mirvm] reinstall HUD failed: {err:?}");
        }
    }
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
            .add_plugin(
                ModuleResourcesPlugin::new().with_mirx(hud_bind::MODULE_NAME, INITIAL_HUD_MIRX),
            );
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
