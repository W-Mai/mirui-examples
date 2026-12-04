use mirui::anim::{SNAPPY, Tween};
use mirui::app::Setup;
use mirui::prelude::*;
use mirui::ui::widgets::{Text, TransformOrigin};

#[model(export)]
pub struct Status {
    #[observe]
    pub active: bool,
}

#[model]
impl Status {
    pub fn new() -> Self {
        Self { active: true }
    }
}

#[animate(component = Pulse, export)]
fn pulse(value: motion!(), style: component!(mut Style)) {
    style.layout.width = Dimension::Px(value);
}

#[install(export)]
pub fn setup(app: &mut Setup<'_>) {
    app.with_style_sheet(StyleSheet::new().class("panel", style!(border_radius: 4)));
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
            padding: 8,
            gap: 5,
            bg_color: ColorToken::SurfaceVariant
        ) [
            TransformOrigin::CENTRE,
        ] {
            Text (font_size: 14, text_color: ColorToken::OnSurface, "Module status")
            Text (
                font_size: 11,
                text_color: ColorToken::OnSurface,
                ${ if status.active() { "ACTIVE" } else { "IDLE" } }
            )
            View (
                id: "pulse",
                width: 8,
                height: 7,
                bg_color: ${ if status.active() { ColorToken::Primary } else { ColorToken::Outline } },
                animate: (bg_color = SNAPPY)
            ) [
                Pulse(Tween::ease_to(Fixed::from_int(8), Fixed::from_int(96), 900).into()),
            ]
        }
    }
}
