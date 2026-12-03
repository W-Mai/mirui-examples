use mirui::{
    app::{App, RendererFactory},
    ecs::Entity,
    surface::Surface,
};
use mirvm::MirvmAppExt;

const PANEL_MIRX: &[u8] = include_bytes!("../modules/panel.mirx");

pub fn build<S: Surface, F: RendererFactory<S>>(app: &mut App<S, F>) -> Entity {
    let module = mirvm::Module::from_mirx(PANEL_MIRX).expect("valid panel MIRX");
    let panel = app.load_module(&module).expect("load panel");
    app.install_module(&panel).expect("install panel");
    let root = app.spawn_root().id();
    app.compose(root, panel.mount("panel"))
}

#[cfg(all(test, not(target_os = "nuttx")))]
mod tests {
    use super::*;
    use mirui::{
        ecs::MonoClock,
        types::Fixed,
        ui::{ComputedRect, IdMap},
    };

    #[test]
    fn embedded_panel_installs_animates_and_renders() {
        let mut app = App::headless(160, 80);
        app.with_default_widgets().with_default_systems();
        app.add_resource(MonoClock::manual(0));
        build(&mut app);
        app.step();
        let pulse = app.world.resource::<IdMap>().unwrap().get("pulse").unwrap();
        for _ in 0..5 {
            app.world
                .resource_mut::<MonoClock>()
                .unwrap()
                .advance_ms(16);
            app.step();
        }
        assert!(app.world.get::<ComputedRect>(pulse).unwrap().0.w > Fixed::from_int(8));
        assert!(app.snapshot().unwrap().is_some());
    }
}
