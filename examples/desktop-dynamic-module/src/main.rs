use std::path::PathBuf;

use mirui::prelude::*;
use mirui::render::wgpu::WgpuRendererFactory;
use mirui::surface::wgpu_surface::WgpuSurface;
use mirvm::ModuleResourcesPlugin;

#[path = "../modules/hud.bind.rs"]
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

    let root = app.spawn_root().id();
    app.compose(root, hud_bind::panel());
    app.run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headless_mounts_and_hot_reloads_preserving_model_state() {
        let mirx_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("modules/hud.mirx");
        let mut app = App::headless(480, 320);
        app.with_default_widgets()
            .with_default_systems()
            .add_plugin(build_module_plugin(mirx_path));

        let root = app.spawn_root().id();
        app.compose(root, hud_bind::panel());
        app.step();

        let mut handle = hud_bind::Module::from_token(&mut app, hud_bind::MODULE_NAME)
            .expect("resolve hud module");
        let telemetry = handle.telemetry(&app).expect("resolve Telemetry model");
        assert_eq!(telemetry.rpm(&app).unwrap(), 2400);

        telemetry.rev_up(&mut app).unwrap();
        telemetry.rev_up(&mut app).unwrap();
        assert_eq!(telemetry.rpm(&app).unwrap(), 3200);

        // Hot-reload with identical module bytes and verify exported model state survives.
        let reloaded = mirvm::Module::from_mirx(INITIAL_HUD_MIRX).expect("parse reload mirx");
        handle.reload(&mut app, &reloaded).expect("hot reload hud");
        app.step();
        let telemetry_after = handle
            .telemetry(&app)
            .expect("resolve Telemetry after reload");
        assert_eq!(telemetry_after.rpm(&app).unwrap(), 3200);
    }
}
