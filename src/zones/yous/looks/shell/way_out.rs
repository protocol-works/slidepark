//! The way out under the iris: a short tiled passage with a round light in its roof, where everybody has hung up their
//! robe, a bench, and the round mouth of the slide.

use super::*;
use crate::zones::yous::plan::{GUTTER, MOUTH};

/// Half as wide as it is, how high, and where it begins and ends.
pub const WIDE: f32 = 1.5;
pub const HIGH: f32 = 2.9;
pub const BACK: f32 = 3.0;
/// The light in the roof, by its middle, and how large it is.
pub const LIGHT: Vec3 = Vec3::new(GUTTER.x + 0.15, HIGH, -1.7);
pub const ACROSS: f32 = 0.85;
/// How thick the roof is round it.
const DEEP: f32 = 0.35;
/// Where the robes hang along it, and how high the board is with their hooks.
pub const HOOKS: [f32; 3] = [-1.05, -1.95, -2.85];
const BOARD: f32 = 2.16;
/// How wide the mouth of the slide is.
const HOLE: f32 = 0.86;
/// How high the band of teal goes round it.
const BELT: f32 = 1.0;

pub fn way_out(s: &mut Shapes) {
    let end = MOUTH.z;
    let long = BACK - end;
    let z = (BACK + end) * 0.5;
    let x = GUTTER.x;
    let rect = |w: f32, h: f32| Path2D::rect(Vec2::ZERO, Vec2::new(w, h));
    let face = |at: Vec3, right: Vec3, up: Vec3, half: Vec2| Face {
        at,
        right,
        up,
        half,
    };
    // The floor, with a line of gold along each side.
    let floor = face(
        Vec3::new(x, 0.0, z),
        Vec3::X,
        Vec3::NEG_Z,
        Vec2::new(WIDE, long * 0.5),
    );
    let inner = Path2D::rect(Vec2::ZERO, Vec2::new(WIDE * 2.0 - 0.36, long - 0.36));
    let whole = Shape2D::new(rect(WIDE * 2.0, long)).with_hole(inner.clone());
    s.piece(Of::Mosaic, &floor, &whole, 4, 0.0);
    s.piece(Of::Tile, &floor, &Shape2D::new(inner), 4, 0.0);
    // The roof, and the light in it.
    let roof = Face {
        at: floor.at + Vec3::Y * HIGH,
        up: Vec3::Z,
        ..floor
    };
    let hole = Path2D::circle(roof.flat(LIGHT) - roof.flat(roof.at), ACROSS);
    s.piece(
        Of::Tile,
        &roof,
        &Shape2D::new(rect(WIDE * 2.0, long)).with_hole(hole),
        LARGE,
        0.0,
    );
    s.bore(Of::Gold, LIGHT, Vec3::Y, ACROSS, (0.0, DEEP), SMALL);
    s.ring(Of::Brass, LIGHT, Vec3::Y, ACROSS, 0.04);
    let glass = LIGHT + Vec3::Y * (DEEP - 0.08);
    s.ring(Of::Thin, glass, Vec3::Y, ACROSS * 0.42, 0.02);
    for k in 0..8 {
        let out = Quat::from_rotation_y(k as f32 * TAU / 8.0) * Vec3::X;
        s.of(Of::Thin)
            .rod(glass + out * ACROSS * 0.42, glass + out * ACROSS, 0.018, 6);
    }
    // The two long walls and the one behind: tiles over a belt of teal.
    for (at, right, half) in [
        (Vec3::new(x - WIDE, 0.0, z), Vec3::NEG_Z, long * 0.5),
        (Vec3::new(x + WIDE, 0.0, z), Vec3::Z, long * 0.5),
        (Vec3::new(x, 0.0, BACK), Vec3::NEG_X, WIDE),
    ] {
        for (of, from, to) in [
            (Of::Mosaic, 0.0, BELT),
            (Of::Gold, BELT, BELT + LINE),
            (Of::Tile, BELT + LINE, HIGH),
        ] {
            let wall = face(
                at + Vec3::Y * (from + to) * 0.5,
                right,
                Vec3::Y,
                Vec2::new(half, (to - from) * 0.5),
            );
            s.piece(
                of,
                &wall,
                &Shape2D::new(rect(half * 2.0, to - from)),
                4,
                0.0,
            );
        }
    }
    // The end, with the mouth in it.
    let last = face(
        Vec3::new(x, HIGH * 0.5, end),
        Vec3::X,
        Vec3::Y,
        Vec2::new(WIDE, HIGH * 0.5),
    );
    let middle = Vec2::new(0.0, MOUTH.y - HIGH * 0.5);
    let ring =
        Shape2D::new(Path2D::circle(middle, HOLE + 0.34)).with_hole(Path2D::circle(middle, HOLE));
    s.piece(Of::Mosaic, &last, &ring, LARGE, 0.003);
    s.piece(
        Of::Tile,
        &last,
        &Shape2D::new(rect(WIDE * 2.0, HIGH)).with_hole(Path2D::circle(middle, HOLE)),
        LARGE,
        0.0,
    );
    s.bore(Of::Gold, MOUTH, Vec3::NEG_Z, HOLE, (0.0, 0.4), SMALL);
    s.ring(Of::Brass, MOUTH, Vec3::Z, HOLE, 0.055);
    // The hooks for the robes of everybody who has gone before, on a white board with brass edge trim.
    let wall = x - WIDE;
    s.of(Of::White).cuboid(
        Vec3::new(0.03, 0.13, 3.3),
        Vec3::new(wall + 0.015, BOARD, HOOKS[1]),
        Quat::IDENTITY,
    );
    for dy in [-0.068, 0.068] {
        s.of(Of::Thin).cuboid(
            Vec3::new(0.036, 0.012, 3.32),
            Vec3::new(wall + 0.018, BOARD + dy, HOOKS[1]),
            Quat::IDENTITY,
        );
    }
    for z in HOOKS {
        let at = |out: f32, up: f32| Vec3::new(wall + out, BOARD + up, z);
        s.of(Of::Thin)
            .bent(&[at(0.03, 0.0), at(0.11, -0.03), at(0.16, 0.04)], 0.012, 8);
        s.of(Of::Thin).bead(0.02, at(0.16, 0.04), Quat::IDENTITY);
    }
    // A bench across from them.
    for k in 0..3 {
        s.of(Of::Wood).cuboid(
            Vec3::new(0.115, 0.04, 1.9),
            Vec3::new(x + WIDE - 0.10 - k as f32 * 0.13, 0.44, HOOKS[1]),
            Quat::IDENTITY,
        );
    }
    for z in [HOOKS[1] - 0.75, HOOKS[1] + 0.75] {
        s.of(Of::Wood).cuboid(
            Vec3::new(0.36, 0.05, 0.06),
            Vec3::new(x + WIDE - 0.22, 0.395, z),
            Quat::IDENTITY,
        );
        for out in [0.07, 0.36] {
            s.of(Of::Wood).cuboid(
                Vec3::new(0.05, 0.37, 0.05),
                Vec3::new(x + WIDE - out, 0.185, z),
                Quat::IDENTITY,
            );
        }
    }
}
