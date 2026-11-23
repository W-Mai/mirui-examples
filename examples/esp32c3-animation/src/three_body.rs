//! Sprite animation for the fixed-size LCD and its HiDPI modes.

mod simulation;
mod state;

use alloc::vec::Vec;
use mirui::prelude::*;
use mirui::ui::widgets::Image;
use simulation::BODY_SIZE;
use state::{
    KickPhase, LayoutOrigin, PhysicsBody, PhysicsScratch, PhysicsTime, SpringLength, Velocity,
    WorldBounds,
};

pub use simulation::{kick_system, physics_tick_system, sync_layout_system};

#[compose]
pub fn build_widgets(view_w: u16, view_h: u16, n_bodies: usize, equilibrium: Fixed) {
    let logical_w = view_w as i32;
    let logical_h = view_h as i32;

    let now_ms = res!(optional MonoClock).with(|clock| clock.map_or(0, |clock| clock.now_ms()));
    res!().insert(PhysicsTime {
        last_tick_ms: now_ms,
        accumulator_ms: 0,
    });
    res!().insert(WorldBounds {
        w: logical_w,
        h: logical_h,
    });
    res!().insert(SpringLength(equilibrium));
    let n = n_bodies.max(1);
    res!().insert(PhysicsScratch {
        entities: Vec::with_capacity(n),
        positions: Vec::with_capacity(n),
        velocities: Vec::with_capacity(n),
        ax: Vec::with_capacity(n),
        ay: Vec::with_capacity(n),
    });
    res!().insert(KickPhase(0));

    let iw = BODY_SIZE;
    let ih = BODY_SIZE;
    let center_x = Fixed::from_int(logical_w / 2);
    let center_y = Fixed::from_int(logical_h / 2);
    let r = Fixed::from_int(logical_w.min(logical_h) * 35 / 100);
    let orbital = Fixed::from_int(2);

    let mut init_pos: Vec<(Fixed, Fixed, Fixed, Fixed)> = Vec::with_capacity(n);
    for i in 0..n {
        let deg = Fixed::from_int(360) * Fixed::from_int(i as i32) / Fixed::from_int(n as i32);
        let c = Fixed::cos_deg(deg);
        let s = Fixed::sin_deg(deg);
        init_pos.push((
            center_x + c * r,
            center_y + s * r,
            Fixed::ZERO - s * orbital,
            c * orbital,
        ));
    }

    ui! {
        walk init_pos.iter() with pos {
            Image (
                position: Position::Absolute,
                left: pos.0.to_int() - iw / 2,
                top: pos.1.to_int() - ih / 2,
                width: iw,
                height: ih,
                src: "thumbs_up",
                bg_color: ColorToken::SurfaceVariant
            ) [
                PhysicsBody { x: pos.0, y: pos.1 },
                Velocity { vx: pos.2, vy: pos.3 },
                LayoutOrigin {
                    x: pos.0 - Fixed::from_int(iw / 2),
                    y: pos.1 - Fixed::from_int(ih / 2),
                },
            ]
        }
    };
}
