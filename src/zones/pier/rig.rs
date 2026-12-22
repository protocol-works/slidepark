//! The studio's lamps: hooded, with barn doors, hung from the trusses. The big one is where the hard
//! light of 1936 comes from; the others are dark, and hang there still.

use relic::prelude::*;

use super::shell::Set;
use crate::interact::kit::{Parts, plain};

/// Where the big lamp hangs, and what it points at.
pub const KEY: (Vec3, Vec3) = (Vec3::new(8.2, 7.7, 12.4), Vec3::new(-0.4, -0.6, -1.8));

/// The dark ones: where, what at, and how big.
const DARK: [(Vec3, Vec3, f32); 6] = [
    (Vec3::new(-7.2, 7.3, 10.6), Vec3::new(1.0, 0.0, -2.0), 1.0),
    (Vec3::new(-7.6, 7.2, 2.2), Vec3::new(3.0, 1.0, -8.0), 1.0),
    (Vec3::new(7.9, 7.2, 2.0), Vec3::new(-1.0, 0.0, -8.0), 1.0),
    (Vec3::new(-3.3, 7.7, 10.7), Vec3::new(0.0, 3.0, -10.0), 0.8),
    (Vec3::new(3.6, 7.8, 10.7), Vec3::new(0.0, 0.0, 0.0), 0.8),
    (Vec3::new(-7.9, 7.0, -7.4), Vec3::new(0.0, 5.0, -14.0), 0.8),
];

/// The housing of one: a drum with fins on its back, a yoke, a hook and four doors.
fn housing(parts: &mut Parts, at: Vec3, to: Vec3, size: f32) {
    let way = (to - at).normalize_or(Vec3::NEG_Y);
    let aim = Quat::from_rotation_arc(Vec3::Y, way);
    let s = size;
    // Round the axis, from the back to the rim and in again.
    parts.turned(
        &[
            (0.001, -0.42 * s),
            (0.13 * s, -0.40 * s),
            (0.15 * s, -0.30 * s),
            (0.24 * s, -0.22 * s),
            (0.24 * s, 0.10 * s),
            (0.27 * s, 0.10 * s),
            (0.27 * s, 0.14 * s),
            (0.235 * s, 0.14 * s),
            (0.225 * s, 0.05 * s),
            (0.001, 0.05 * s),
        ],
        20,
        at,
        aim,
    );
    for k in 0..4_u8 {
        let round = aim * Quat::from_rotation_y(f32::from(k) * std::f32::consts::FRAC_PI_2);
        let open = round * Quat::from_rotation_x(0.55);
        let hinge = at + round * Vec3::new(0.0, 0.14 * s, 0.26 * s);
        let long = if k % 2 == 0 { 0.34 } else { 0.26 } * s;
        parts.cuboid(
            Vec3::new(0.42 * s, long, 0.012),
            hinge + open * Vec3::new(0.0, long * 0.5, 0.0),
            open,
        );
    }
    // The yoke hangs straight down from the truss.
    let across = way.cross(Vec3::Y).normalize_or(Vec3::X);
    let top = at + Vec3::Y * 0.46 * s;
    for side in [-1.0_f32, 1.0] {
        let ear = at + across * (0.29 * s * side);
        parts.bent(
            &[
                ear,
                ear + Vec3::Y * 0.36 * s,
                top + across * (0.14 * s * side),
                top,
            ],
            0.014 * s,
            6,
        );
    }
    parts.rod(top, Vec3::new(top.x, 8.75, top.z), 0.016, 6);
}

/// Hangs them. Returns the glass of the big one, which burns in 1936.
pub fn build(set: &mut Set<'_>) -> NodeId {
    let mut hoods = Parts::new();
    let mut glass = Parts::new();
    for (at, to, size) in DARK {
        housing(&mut hoods, at, to, size);
        lens(&mut glass, at, to, size);
    }
    housing(&mut hoods, KEY.0, KEY.1, 1.5);
    let iron = set.skins.iron.with_color_hex(0x24252a);
    set.trim(hoods, iron, "lamps");
    set.trim(glass, plain(0x59605f, 0.12, 0.0), "lamp-glass");
    let mut big = Parts::new();
    lens(&mut big, KEY.0, KEY.1, 1.5);
    set.trim(big, plain(0xfff2d8, 0.2, 0.0), "key-glass")
}

/// The lens, a shallow dome in rings.
fn lens(parts: &mut Parts, at: Vec3, to: Vec3, size: f32) {
    let way = (to - at).normalize_or(Vec3::NEG_Y);
    let aim = Quat::from_rotation_arc(Vec3::Y, way);
    let mut line = Vec::with_capacity(10);
    for k in 0..5_u8 {
        let r = 0.215 * (1.0 - f32::from(k) / 5.0) * size;
        let y = (0.07 + 0.012 * f32::from(k)) * size;
        line.push((r, y));
        line.push((r - 0.03 * size, y + 0.022 * size));
    }
    line.push((0.001, 0.15 * size));
    parts.turned(&line, 20, at, aim);
}
