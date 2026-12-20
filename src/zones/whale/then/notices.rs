//! Everything with words on it that was put up for that Sunday: enamel signs, what the bar has and
//! what it costs, when she swims, and the time.

use super::*;
use crate::zones::whale::shell;
use crate::zones::whale::works::TOWER;

/// Places in `sunday.jpg`: left, top, right, bottom, in its 2048ths.
pub(super) const PRICES: [f32; 4] = [0.0, 0.0, 1024.0, 768.0];
const SWIMS: [f32; 4] = [1024.0, 0.0, 2048.0, 384.0];
const RULES: [f32; 4] = [1024.0, 384.0, 2048.0, 768.0];
const GUARD: [f32; 4] = [0.0, 768.0, 1024.0, 960.0];
const SLIDE: [f32; 4] = [1024.0, 768.0, 2048.0, 960.0];
const DEPTH: [f32; 4] = [0.0, 960.0, 512.0, 1216.0];
const SHOWERS: [f32; 4] = [512.0, 960.0, 1024.0, 1216.0];
const SHOES: [f32; 4] = [1024.0, 960.0, 2048.0, 1216.0];
const CLOCK: [f32; 4] = [0.0, 1216.0, 384.0, 1600.0];

/// A point of `part`, `u` from its left and `v` from its top, just inside its edges.
pub(super) fn of(part: [f32; 4], u: f32, v: f32) -> [f32; 2] {
    let [x0, y0, x1, y1] = part;
    let inside = |a: f32, b: f32, k: f32| (a + 2.0 + (b - a - 4.0) * k) / 2048.0;
    [inside(x0, x1, u), inside(y0, y1, v)]
}

/// A flat card of `part`, `wide` along `right` and as high as the picture wants, facing
/// `right x up`.
pub(super) fn card(paper: &mut Batch, at: Vec3, right: Vec3, up: Vec3, wide: f32, part: [f32; 4]) {
    let high = wide * (part[3] - part[1]) / (part[2] - part[0]);
    let face = |u: f32, v: f32| {
        let p = at + right * ((u - 0.5) * wide) + up * ((0.5 - v) * high);
        (p, of(part, u, v))
    };
    paper.add(&towards(sheet(1, 1, face), right.cross(up)), Mat4::IDENTITY);
}

/// An enamel plate with a folded edge, four screws, and `part` on it. Returns its back.
fn plate(paper: &mut Batch, back: &mut Batch, at: Vec3, out: Vec3, wide: f32, part: [f32; 4]) {
    let high = wide * (part[3] - part[1]) / (part[2] - part[0]);
    let turn = Quat::from_rotation_arc(Vec3::Z, out);
    back.block(
        Vec3::new(wide + 0.012, high + 0.012, 0.020),
        0.006,
        at,
        turn,
    );
    let right = Vec3::Y.cross(out);
    card(paper, at + out * 0.0108, right, Vec3::Y, wide, part);
    for (x, y) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let screw = right * (x * (wide * 0.5 - 0.022)) + Vec3::Y * (y * (high * 0.5 - 0.022));
        back.rod(at + screw, at + screw + out * 0.014, 0.007, 10);
    }
}

/// Puts them up.
pub(super) fn notices(past: &mut Past<'_>) {
    let (mut paper, mut back, mut steel) = (Batch::new(), Batch::new(), Batch::new());
    let north = |x: f32, y: f32| Vec3::new(x, y, -WALL_Z + 0.022);
    let south = |x: f32, y: f32| Vec3::new(x, y, WALL_Z - 0.022);
    for (at, out, wide, part) in [
        (north(-2.75, 2.28), Vec3::Z, 1.55, SWIMS),
        (north(-3.95, 1.62), Vec3::Z, 0.98, SLIDE),
        (north(6.95, 2.22), Vec3::Z, 1.10, RULES),
        (south(-1.35, 1.62), Vec3::NEG_Z, 1.05, SHOES),
        (south(-6.4, 1.72), Vec3::NEG_Z, 0.62, SHOWERS),
    ] {
        plate(&mut paper, &mut back, at, out, wide, part);
    }
    // How deep it is, hung in the rail where one might climb over.
    for (x, side) in [(5.4_f32, -1.0_f32), (0.6, 1.0)] {
        let (p, _, across) = shell::bank(x, side * (HALF + 0.167));
        let out = across * side;
        let at = p.with_y(RIM + 0.72) + out * 0.030;
        plate(&mut paper, &mut back, at, out, 0.50, DEPTH);
        let right = Vec3::Y.cross(out);
        for x in [-0.17_f32, 0.17] {
            let from = at + right * x + Vec3::Y * 0.11 - out * 0.010;
            steel.rod(from, from + Vec3::Y * 0.17 - out * 0.016, 0.004, 6);
        }
    }
    // The lifeguard's, under his seat.
    let (foot, size, _) = TOWER;
    let at = foot + Vec3::new(-size.x * 0.5 - 0.004, 1.78, 0.0);
    plate(&mut paper, &mut back, at, Vec3::NEG_X, 0.98, GUARD);

    // Over the bar on two posts: what there is, to be read from both sides.
    let bar = Vec3::new(-7.95, 1.80, 0.95);
    for side in [-1.0_f32, 1.0] {
        let out = Vec3::Z * side;
        card(
            &mut paper,
            bar + out * 0.0185,
            Vec3::Y.cross(out),
            Vec3::Y,
            1.16,
            PRICES,
        );
        let x = bar + Vec3::X * (side * 0.62);
        steel.rod(x.with_y(1.04), x.with_y(2.28), 0.016, 14);
        let knob = [(0.016, -0.020), (0.026, 0.0), (0.019, 0.019), (0.0, 0.026)];
        steel.at(&kit::lathe(&knob, 14), x.with_y(2.30), Quat::IDENTITY);
    }
    back.block(Vec3::new(1.20, 0.91, 0.032), 0.010, bar, Quat::IDENTITY);

    // The clock: twenty five past two, all afternoon.
    let at = north(-4.32, 2.62);
    let dial = |u: f32, v: f32| {
        let a = u * TAU;
        let d = Vec2::new(a.cos(), a.sin()) * v;
        let p = at + Vec3::new(d.x * 0.29, d.y * 0.29, 0.040);
        (p, of(CLOCK, 0.5 + 0.47 * d.x, 0.5 - 0.47 * d.y))
    };
    paper.add(&towards(sheet(48, 1, dial), Vec3::Z), Mat4::IDENTITY);
    let rim = [
        (0.315, -0.02),
        (0.319, 0.045),
        (0.306, 0.058),
        (0.290, 0.052),
        (0.287, 0.038),
    ];
    let mut round = Batch::new();
    let face_on = Quat::from_rotation_x(FRAC_PI_2);
    round.at(&kit::lathe(&rim, 56), at, face_on);
    past.thin(round, 0xc8503a);
    past.paper.add_all(paper);
    past.coat(back, 0xe9e5d8);
    past.thin(steel, 0xf2f0ea);
}
