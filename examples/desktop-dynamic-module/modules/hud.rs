use mirui::anim::{INTERACTIVE, SNAPPY, Tween};
use mirui::app::Setup;
use mirui::prelude::*;
use mirui::ui::OffscreenRender;
use mirui::ui::widgets::{Button, Text, TransformOrigin};

const BTN_PRIMARY: StylePreset<Button> = style! {
    normal_color: ColorToken::Primary,
    pressed_color: ColorToken::Secondary,
    text_color: ColorToken::OnPrimary,
    border_radius: 8,
    font_size: 13,
};

const BTN_NEUTRAL: StylePreset<Button> = style! {
    normal_color: ColorToken::SurfaceVariant,
    pressed_color: ColorToken::Outline,
    text_color: ColorToken::OnSurface,
    border: (ColorToken::Outline, 1),
    border_radius: 8,
    font_size: 13,
};

const BTN_GHOST: StylePreset<Button> = style! {
    normal_color: ColorToken::Surface,
    pressed_color: ColorToken::SurfaceVariant,
    text_color: ColorToken::OnSurfaceVariant,
    border: (ColorToken::Outline, 1),
    border_radius: 8,
    font_size: 13,
};

#[model(export)]
pub struct Telemetry {
    #[observe]
    pub rpm: i32,
    #[observe]
    pub sport_mode: bool,
}

#[model]
impl Telemetry {
    pub fn new() -> Self {
        Self {
            rpm: 2400,
            sport_mode: false,
        }
    }

    pub fn rev_up(&mut self) {
        if self.rpm < 8000 {
            self.rpm += 400;
        }
    }

    pub fn toggle_mode(&mut self) {
        self.sport_mode = !self.sport_mode;
    }

    pub fn reset(&mut self) {
        self.rpm = 2400;
        self.sport_mode = false;
    }
}

#[event]
fn select_mode(telemetry: model!(Telemetry)) {
    telemetry.toggle_mode();
}

#[animate(component = Pulse, export)]
fn pulse(value: motion!(), style: component!(mut Style)) {
    style.layout.width = Dimension::Px(value);
}

#[install(export)]
pub fn setup(app: &mut Setup<'_>) {
    app.with_style_sheet(StyleSheet::new().class("hud_card", style!(border_radius: 12)));
    app.add_system(Pulse::system());
}

#[compose(export)]
pub fn panel(t: model!(Telemetry)) -> Entity {
    ui! {
        Column (
            id: "hud_root",
            width: Dimension::FULL,
            height: Dimension::FULL,
            padding: @(id(hud_root).width) {
                if hud_root.width < Fixed::from_int(360) {
                    Padding::all(12)
                } else {
                    Padding::all(18)
                }
            },
            row_gap: 12,
            bg_color: ColorToken::Surface
        ) {
            Row (
                width: Dimension::FULL,
                justify: JustifyContent::SpaceBetween,
                align: AlignItems::Center
            ) [TransformOrigin::CENTER] {
                Text (
                    id: "hud_title",
                    "MIRVM HOT-RELOAD HUD",
                    font_size: 15,
                    text_color: ColorToken::OnSurface
                )
                Row (
                    padding: Padding::hv(8, 4),
                    border_radius: 6,
                    bg_color: ${ if t.sport_mode() { ColorToken::Primary } else { ColorToken::SurfaceVariant } },
                    animate: (bg_color = SNAPPY)
                ) {
                    Text (
                        id: "hud_mode",
                        capacity: 12,
                        font_size: 13,
                        text_color: ${ if t.sport_mode() { ColorToken::OnPrimary } else { ColorToken::OnSurface } },
                        ${ if t.sport_mode() { "SPORT" } else { "STREET" } }
                    )
                }
            }

            Column (
                id: "hud_card",
                class: "hud_card",
                width: Dimension::FULL,
                grow: 1.0,
                padding: Padding::all(16),
                row_gap: 8,
                justify: JustifyContent::Center,
                bg_color: ColorToken::SurfaceVariant,
                border: (ColorToken::Outline, 1)
            ) {
                Text (
                    id: "hud_rpm",
                    capacity: 16,
                    font_size: @(id(hud_root).width) {
                        if hud_root.width < Fixed::from_int(320) {
                            24_u16
                        } else if hud_root.width > Fixed::from_int(560) {
                            42_u16
                        } else {
                            32_u16
                        }
                    },
                    text_color: ColorToken::OnSurface,
                    ${ format_args!("{} RPM", t.rpm()) }
                )
                View (id: "hud_pulse", width: 8, height: 4, bg_color: ColorToken::Primary) [
                    Pulse(Tween::ease_to(Fixed::from_int(8), Fixed::from_int(104), 400).into())
                ]
                Stack (height: 24) {
                    if ${ t.sport_mode() } {
                        View (
                            padding: Padding::hv(8, 3),
                            bg_color: ColorToken::Surface,
                            enter: SNAPPY.slide_px(0, 6).fade(),
                            exit: INTERACTIVE.fade()
                        ) [OffscreenRender::new()] {
                            Text ("BOOST READY", font_size: 11, text_color: ColorToken::OnSurface)
                        }
                    }
                }
            }

            Row (width: Dimension::FULL, column_gap: 10) {
                Button (id: "btn_rev", style: BTN_PRIMARY, grow: 1.2, height: 36, "+400 RPM") on Tap {
                    t.rev_up();
                }
                Button (id: "btn_mode", style: BTN_NEUTRAL, grow: 1.0, height: 36, "Mode") on Tap(select_mode::callback(t.clone()))
                Button (id: "btn_reset", style: BTN_GHOST, grow: 1.0, height: 36, "Reset") on Tap {
                    t.reset();
                }
            }
        }
    }
}
