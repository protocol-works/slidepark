//! The lighthouse itself.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::v;
use crate::interact::kit::Parts;
use crate::zone::Collider;
use crate::zones::pier::plan::{FLOOR, GIRTH, LANDINGS, LANTERN, TOWER};
use crate::zones::pier::shell::Set;

/// How thick the tower is at height `y`.
pub fn girth(y: f32) -> f32 {
    let k = (y / 5.6).clamp(0.0, 1.0);
    // A little hollow, as they are.
    GIRTH.0
        + (GIRTH.1 - GIRTH.0) * (1.0 - (1.0 - k) * (1.0 - k)) * 0.9
        + (GIRTH.1 - GIRTH.0) * 0.1 * k
}

/// Builds the tower with its lamp room, its painted door and the lines the sea has left on it.
pub fn tower(set: &mut Set<'_>) {
    let bands = 5_u8;
    let top = 5.75;
    let mut parts = [Parts::new(), Parts::new()];
    for band in 0..bands {
        let (a, b) = (
            top * f32::from(band) / f32::from(bands),
            top * f32::from(band + 1) / f32::from(bands),
        );
        parts[usize::from(band % 2)].sheet(48, 4, |u, k| {
            let y = a + (b - a) * k;
            let r = girth(y);
            let turn = u * TAU;
            let p = TOWER + v(turn.cos() * r, y, -turn.sin() * r);
            (p, [u * 9.0, -y])
        });
    }
    let [white, red] = parts;
    let skin = set.skins.tower;
    set.put(white, skin, "tower-white");
    set.put(red, skin.with_color_hex(0xb03a2a), "tower-red");
    set.colliders
        .push(Collider::cylinder(TOWER.with_y(FLOOR), 1.38, 14.5));

    // The gallery and the lantern room.
    let mut iron = Parts::new();
    let base = v(TOWER.x, top, TOWER.z);
    iron.turned(
        &[
            (0.9, -0.3),
            (1.02, -0.26),
            (1.35, -0.06),
            (1.42, -0.04),
            (1.42, 0.03),
            (0.8, 0.04),
        ],
        40,
        base,
        Quat::IDENTITY,
    );
    for k in 0..16_u8 {
        let a = f32::from(k) / 16.0 * TAU;
        let (s, c) = a.sin_cos();
        let p = base + v(c * 1.36, 0.0, s * 1.36);
        iron.rod(p, p + Vec3::Y * 0.62, 0.014, 6);
        // Cast-iron gallery corbel bracket supporting the deck overhang.
        iron.bent(
            &[
                base + v(c * 1.00, -0.46, s * 1.00),
                base + v(c * 1.12, -0.26, s * 1.12),
                base + v(c * 1.36, -0.05, s * 1.36),
            ],
            0.018,
            6,
        );
    }
    iron.ring(base + Vec3::Y * 0.62, Vec3::Y, 1.36, 0.02)
        .ring(base + Vec3::Y * 0.33, Vec3::Y, 1.36, 0.011)
        .ring(base + Vec3::Y * 0.04, Vec3::Y, 1.40, 0.016);
    for k in 0..8_u8 {
        let a = (f32::from(k) + 0.5) / 8.0 * TAU;
        let p = base + v(a.cos() * 0.72, 0.03, a.sin() * 0.72);
        iron.cuboid(
            v(0.05, 1.45, 0.05),
            p + Vec3::Y * 0.72,
            Quat::from_rotation_y(-a),
        );
    }
    // Horizontal lantern-room glazing astragal rings & cornice bead.
    for y in [0.46_f32, 0.98, 1.42] {
        iron.ring(base + Vec3::Y * y, Vec3::Y, 0.72, 0.013);
    }
    iron.turned(
        &[
            (0.001, 1.44),
            (0.84, 1.44),
            (0.88, 1.48),
            (0.86, 1.52),
            (0.62, 1.68),
            (0.3, 1.95),
            (0.11, 2.08),
            (0.14, 2.18),
            (0.11, 2.28),
            (0.035, 2.34),
            (0.014, 2.66),
            (0.001, 2.72),
        ],
        40,
        base,
        Quat::IDENTITY,
    );
    let metal = set.skins.iron.with_color_hex(0x8a8f8c);
    set.trim(iron, metal, "lantern-room");

    // Where the sea has stood: a line at every landing, washed out above and green below.
    let mut stain = Parts::new();
    let mut salt = Parts::new();
    for (index, landing) in LANDINGS.iter().enumerate() {
        let n = index as f32;
        let line = |turn: f32, k: f32| {
            let ragged = 0.02 * (turn * 4.0 + n).sin()
                + 0.018 * (turn * 11.0 + 2.0 * n).sin()
                + 0.012 * (turn * 26.0).sin();
            let y = landing + 0.62 - k * (0.08 + ragged);
            let r = girth(y) + 0.004;
            TOWER + v(turn.cos() * r, y, -turn.sin() * r)
        };
        stain.sheet(64, 1, |u, k| (line(u * TAU, 1.0 - k), [u * 9.0, k * 0.08]));
        salt.sheet(64, 1, |u, k| {
            (
                line(u * TAU, 0.2 * (1.0 - k)) + Vec3::Y * 0.02,
                [u * 9.0, k * 0.03],
            )
        });
    }
    set.trim(stain, skin.with_color_hex(0x58604a), "waterline");
    set.trim(salt, skin.with_color_hex(0xe9e6da), "flat-waterline");
    // The door is paint, its lantern a cut-out nailed beside it.
    let mut door = Parts::new();
    let face = |turn: f32, y: f32, off: f32| {
        let r = girth(y) + off;
        TOWER + v(turn.cos() * r, y, turn.sin() * r)
    };
    let side = std::f32::consts::PI * 0.75;
    door.sheet(10, 8, |a, b| {
        let turn = side + 0.62 - (a - 0.5) * 0.62;
        let arch = 1.0 - 0.16 * ((a - 0.5) * 2.0).powi(2);
        let y = 0.03 + 1.95 * b * arch;
        (face(turn, y, 0.012), [a * 0.9, y])
    });
    let painted = set.skins.tower.with_color_hex(0x3f5a56);
    set.trim(door, painted, "painted-door");
    let mut lantern = Parts::new();
    let out = (LANTERN - TOWER).with_y(0.0).normalize_or(Vec3::X);
    let turn = Quat::from_rotation_arc(Vec3::Z, out);
    lantern
        .cuboid(v(0.3, 0.06, 0.03), LANTERN - Vec3::Y * 0.24, turn)
        .cuboid(v(0.34, 0.05, 0.03), LANTERN + Vec3::Y * 0.2, turn)
        .cuboid(v(0.2, 0.08, 0.03), LANTERN + Vec3::Y * 0.27, turn)
        .cuboid(
            v(0.03, 0.4, 0.03),
            LANTERN + turn * v(-0.13, 0.0, 0.0),
            turn,
        )
        .cuboid(v(0.03, 0.4, 0.03), LANTERN + turn * v(0.13, 0.0, 0.0), turn)
        // Cross-mullions on the cut-out lantern pane & diagonal scroll brace to the tower.
        .cuboid(v(0.26, 0.018, 0.022), LANTERN - Vec3::Y * 0.02, turn)
        .cuboid(v(0.018, 0.38, 0.022), LANTERN - Vec3::Y * 0.02, turn)
        .ring(LANTERN + Vec3::Y * 0.35, out, 0.05, 0.01)
        .rod(
            LANTERN - out * 0.3 + Vec3::Y * 0.4,
            LANTERN + Vec3::Y * 0.4,
            0.013,
            8,
        )
        .bent(
            &[
                LANTERN - out * 0.3 + Vec3::Y * 0.12,
                LANTERN - out * 0.14 + Vec3::Y * 0.26,
                LANTERN - out * 0.03 + Vec3::Y * 0.4,
            ],
            0.011,
            6,
        );
    // Iron strap hinges and ring handle on the painted lighthouse door.
    for y in [0.48_f32, 1.38] {
        let a0 = face(side + 0.90, y, 0.022);
        let a1 = face(side + 0.54, y, 0.022);
        lantern.rod(a0, a1, 0.014, 6);
    }
    let handle = face(side + 0.42, 0.96, 0.03);
    lantern.ring(handle, (handle - TOWER).with_y(0.0).normalize_or(Vec3::X), 0.045, 0.009);
    let mut pane = Parts::new();
    pane.cuboid(v(0.24, 0.36, 0.012), LANTERN - Vec3::Y * 0.02, turn);
    let glass = set.skins.tower.with_color_hex(0xf2cf74);
    set.trim(pane, glass, "painted-lantern");
    let iron = set.skins.iron;
    set.trim(lantern, iron, "painted-lantern");
}
