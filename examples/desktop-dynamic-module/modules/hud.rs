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

#[compose(export)]
pub fn panel(t: model!(Telemetry)) {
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
            ) {
                Text (
                    id: "hud_title",
                    "MIRVM HOT-RELOAD HUD",
                    font_size: 15,
                    text_color: ColorToken::OnSurface
                )
                Text (
                    id: "hud_mode",
                    capacity: 12,
                    font_size: 13,
                    text_color: ColorToken::Primary,
                    ${ if t.sport_mode() { "SPORT" } else { "STREET" } }
                )
            }

            Column (
                width: Dimension::FULL,
                grow: 1.0,
                padding: Padding::all(16),
                row_gap: 8,
                justify: JustifyContent::Center,
                bg_color: ColorToken::SurfaceVariant,
                border: (ColorToken::Outline, 1),
                border_radius: 12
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
                Text (
                    "Edit modules/hud.rs and run `mircc compile modules/hud.rs` to hot-reload without losing RPM.",
                    font_size: 11,
                    text_color: ColorToken::OnSurfaceVariant
                )
            }

            Row (width: Dimension::FULL, column_gap: 10) {
                Button (id: "btn_rev", style: BTN_PRIMARY, grow: 1.2, height: 36, "+400 RPM") on Tap {
                    t.rev_up();
                }
                Button (id: "btn_mode", style: BTN_NEUTRAL, grow: 1.0, height: 36, "Mode") on Tap {
                    t.toggle_mode();
                }
                Button (id: "btn_reset", style: BTN_GHOST, grow: 1.0, height: 36, "Reset") on Tap {
                    t.reset();
                }
            }
        }
    }
}
