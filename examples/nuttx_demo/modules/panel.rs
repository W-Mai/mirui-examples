use mirui::anim::SNAPPY;
use mirui::app::Setup;
use mirui::prelude::*;
use mirui::ui::widgets::{Button, Text, TransformOrigin};

#[model(export)]
pub struct Status {
    #[observe]
    pub active: bool,
}

#[model]
impl Status {
    pub fn new() -> Self {
        Self { active: false }
    }

    pub fn toggle(&mut self) {
        self.active = !self.active;
    }
}

#[component]
struct AwaitingPulse;

#[system(export)]
fn start_pulse(rows: query!(Entity, AwaitingPulse), commands: commands!()) {
    for (entity, _) in rows {
        commands.insert(entity, Pulse(SNAPPY.motion(Fixed::from_int(8), Fixed::from_int(112))));
        commands.remove::<AwaitingPulse>(entity);
    }
}

#[animate(component = Pulse, export)]
fn pulse(value: motion!(), style: component!(mut Style)) {
    style.layout.width = Dimension::Px(value);
}

#[install(export)]
pub fn setup(app: &mut Setup<'_>) {
    app.with_style_sheet(StyleSheet::new().class("panel", style!(border_radius: 8)));
    app.add_system(start_pulse::system());
    app.add_system(Pulse::system());
}

#[compose(export)]
pub fn panel(status: model!(Status)) -> Entity {
    ui! {
        Column (
            id: "panel",
            class: "panel",
            width: Dimension::FULL,
            height: Dimension::FULL,
            padding: 12,
            gap: 8,
            bg_color: ColorToken::SurfaceVariant
        ) [
            TransformOrigin::CENTRE,
        ] {
            Text (font_size: 16, text_color: ColorToken::OnSurface, "NuttX module")
            View (
                id: "pulse",
                width: 8,
                height: 8,
                bg_color: ${ if status.active() { ColorToken::Primary } else { ColorToken::Outline } },
                animate: (bg_color = SNAPPY)
            ) [
                AwaitingPulse,
            ]
            Button (
                id: "status",
                frame: (112, 32),
                capacity: 8,
                ${ if status.active() { "ACTIVE" } else { "IDLE" } }
            ) on Tap { status.toggle(); }
        }
    }
}
