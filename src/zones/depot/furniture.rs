//! Workshop furniture: the benches with what lies on them, oil drums and the lockers.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::clutter::{Bits, Drum};
use super::kit::{Local, Rng, Stage, place};
use crate::zone::Collider;

/// A workbench against the wall at `at` (its back edge), `len` long, with a shelf and a vice.
pub(super) fn bench(b: &mut Bits, stage: &mut Stage, at: Vec3, yaw: f32, len: f32, rng: &mut Rng) {
    let m = place(at, yaw);
    let mut w = Local {
        part: &mut b.wood,
        m,
    };
    let v = Vec3::new;
    // Top of thick planks, front apron, lower shelf, six legs. The planks are built end-on and
    // turned, so the grain runs along them.
    let along = Quat::from_rotation_y(FRAC_PI_2);
    for k in 0..4 {
        let sag = if k == 2 { -0.006 } else { 0.0 };
        let over = if k % 2 == 0 { 0.0 } else { 0.05 };
        w.bxr(
            v(0.0, 0.88 + sag, 0.11 + k as f32 * 0.2),
            v(0.19, 0.07, len + over),
            along,
        );
    }
    w.bxr(v(0.0, 0.76, 0.76), v(0.04, 0.16, len), along);
    for k in 0..3 {
        w.bxr(
            v(0.0, 0.25, 0.2 + k as f32 * 0.21),
            v(0.2, 0.03, len - 0.2),
            along,
        );
    }
    for x in [-len * 0.5 + 0.08, 0.0, len * 0.5 - 0.08] {
        for z in [0.08_f32, 0.72] {
            w.bx(v(x, 0.42, z), v(0.09, 0.85, 0.09));
        }
    }
    // Back board with tools hung on nails.
    w.bx(v(0.0, 1.45, 0.03), v(len, 1.2, 0.03));
    let mut x = -len * 0.5 + 0.2;
    while x < len * 0.5 - 0.2 {
        let tilt = Quat::from_rotation_z(rng.jitter(0.12));
        let kind = (rng.f() * 6.0) as u32;
        {
            let mut i = Local {
                part: &mut b.tin,
                m,
            };
            match kind {
                0 => i.bxr(v(x, 1.84, 0.075), v(0.12, 0.035, 0.035), tilt),
                1 => {
                    // Spanner.
                    i.bxr(v(x, 1.62, 0.055), v(0.028, 0.3, 0.008), tilt);
                    i.torus(v(x, 1.79, 0.055), Vec3::Z, 0.026, 0.009, (10, 4));
                    i.torus(v(x, 1.46, 0.055), Vec3::Z, 0.02, 0.008, (10, 4));
                }
                2 => {
                    // Hacksaw: a bowed frame and a thin blade.
                    i.pipe(
                        &[
                            v(x - 0.02, 1.5, 0.05),
                            v(x + 0.06, 1.52, 0.05),
                            v(x + 0.06, 1.82, 0.05),
                            v(x - 0.02, 1.84, 0.05),
                        ],
                        0.006,
                        5,
                    );
                    i.bx(v(x - 0.02, 1.67, 0.05), v(0.012, 0.34, 0.002));
                }
                3 => i.torus(v(x, 1.62, 0.07), Vec3::Z, 0.09, 0.014, (16, 5)),
                4 => {
                    // Pliers.
                    i.bxr(
                        v(x - 0.012, 1.66, 0.055),
                        v(0.014, 0.22, 0.01),
                        Quat::from_rotation_z(0.07),
                    );
                    i.bxr(
                        v(x + 0.012, 1.66, 0.055),
                        v(0.014, 0.22, 0.01),
                        Quat::from_rotation_z(-0.07),
                    );
                }
                _ => {}
            }
        }
        let mut w = Local {
            part: &mut b.wood,
            m,
        };
        match kind {
            0 => w.bxr(v(x, 1.68, 0.07), v(0.03, 0.3, 0.026), tilt),
            2 => w.bx(v(x - 0.03, 1.9, 0.05), v(0.035, 0.11, 0.03)),
            _ => {}
        }
        // The nail it hangs on.
        let mut i = Local {
            part: &mut b.iron,
            m,
        };
        i.rod(v(x, 1.86, 0.045), v(x, 1.87, 0.1), 0.004, 4);
        x += rng.range(0.2, 0.34);
    }
    // Vice at one end.
    let vx = len * 0.5 - 0.35;
    let mut i = Local {
        part: &mut b.rust,
        m,
    };
    i.bx(v(vx, 0.98, 0.66), v(0.13, 0.13, 0.18));
    i.bx(v(vx, 1.03, 0.79), v(0.15, 0.1, 0.035));
    i.bx(v(vx, 1.03, 0.72), v(0.15, 0.1, 0.035));
    let mut i = Local {
        part: &mut b.iron,
        m,
    };
    i.rod(v(vx, 0.97, 0.6), v(vx, 0.97, 0.95), 0.014, 6);
    i.rod(v(vx - 0.11, 0.97, 0.93), v(vx + 0.11, 0.97, 0.93), 0.008, 5);
    // An anvil block and a grinder wheel.
    i.bx(v(-vx + 0.1, 0.99, 0.45), v(0.3, 0.14, 0.12));
    i.bx(v(-vx + 0.1, 0.93, 0.45), v(0.16, 0.04, 0.16));
    // Tins, jars and an oil can on the top and the shelf.
    let mut t = Local {
        part: &mut b.tin,
        m,
    };
    for _ in 0..(len * 3.0) as u32 {
        let (x, z) = (rng.jitter(len * 0.42), rng.range(0.15, 0.6));
        let (r, h) = (rng.range(0.04, 0.08), rng.range(0.08, 0.2));
        let y = if rng.chance(0.6) { 0.915 } else { 0.265 };
        t.tube(v(x, y, z), v(x, y + h, z), r, r, 10, true);
    }
    let mut p = Local {
        part: &mut b.paper,
        m,
    };
    p.bxr(
        v(-len * 0.25, 0.925, 0.4),
        v(0.4, 0.01, 0.3),
        Quat::from_rotation_y(0.3),
    );
    p.bxr(
        v(-len * 0.22, 0.935, 0.43),
        v(0.21, 0.012, 0.15),
        Quat::from_rotation_y(-0.2),
    );
    // An open tool tray with a rod handle, and what was in it.
    let tray =
        Mat4::from_rotation_translation(Quat::from_rotation_y(0.18), v(len * 0.12, 0.915, 0.36));
    let mut w = Local {
        part: &mut b.wood,
        m: m * tray,
    };
    w.bx(v(0.0, 0.01, 0.0), v(0.56, 0.02, 0.24));
    for z in [-0.11_f32, 0.11] {
        w.bx(v(0.0, 0.07, z), v(0.56, 0.12, 0.018));
    }
    for x in [-0.27_f32, 0.27] {
        w.bx(v(x, 0.13, 0.0), v(0.018, 0.26, 0.24));
    }
    let mut i = Local {
        part: &mut b.iron,
        m: m * tray,
    };
    i.rod(v(-0.27, 0.23, 0.0), v(0.27, 0.23, 0.0), 0.012, 6);
    let mut t = Local {
        part: &mut b.tin,
        m: m * tray,
    };
    t.bxr(
        v(-0.05, 0.05, 0.03),
        v(0.36, 0.02, 0.03),
        Quat::from_rotation_y(0.1),
    );
    t.bxr(
        v(0.03, 0.06, -0.04),
        v(0.3, 0.018, 0.022),
        Quat::from_rotation_y(-0.15),
    );
    t.rod(v(-0.2, 0.05, -0.07), v(0.12, 0.09, -0.06), 0.009, 5);
    // Loose on the top: a big spanner, a hammer, nuts and bolts, an oil can.
    let mut t = Local {
        part: &mut b.tin,
        m,
    };
    t.bxr(
        v(-len * 0.1, 0.922, 0.62),
        v(0.42, 0.012, 0.04),
        Quat::from_rotation_y(0.35),
    );
    t.torus(
        v(-len * 0.1 + 0.2, 0.922, 0.55),
        Vec3::Y,
        0.035,
        0.012,
        (10, 4),
    );
    t.bxr(
        v(len * 0.3, 0.94, 0.56),
        v(0.11, 0.04, 0.04),
        Quat::from_rotation_y(0.9),
    );
    for _ in 0..14 {
        let (x, z) = (rng.jitter(len * 0.4), rng.range(0.12, 0.7));
        let r = rng.range(0.009, 0.016);
        t.tube(v(x, 0.915, z), v(x, 0.915 + r, z), r, r, 6, true);
    }
    let can = v(-len * 0.38, 0.915, 0.5);
    t.tube(can, can + Vec3::Y * 0.1, 0.055, 0.055, 12, true);
    t.tube(
        can + Vec3::Y * 0.1,
        can + Vec3::Y * 0.15,
        0.055,
        0.008,
        12,
        false,
    );
    t.rod(can + Vec3::Y * 0.15, can + v(0.16, 0.24, 0.02), 0.005, 5);
    let mut w = Local {
        part: &mut b.wood,
        m,
    };
    w.bxr(
        v(len * 0.3 - 0.1, 0.93, 0.44),
        v(0.3, 0.028, 0.028),
        Quat::from_rotation_y(0.9),
    );
    // An enamel mug and a rag.
    let mut r = Local {
        part: &mut b.red,
        m,
    };
    r.tube(
        v(len * 0.02, 0.915, 0.66),
        v(len * 0.02, 0.995, 0.66),
        0.04,
        0.042,
        12,
        false,
    );
    r.bxr(
        v(-len * 0.3, 0.925, 0.68),
        v(0.26, 0.018, 0.18),
        Quat::from_rotation_y(0.5),
    );
    // A wooden crate under the bench.
    let mut w = Local {
        part: &mut b.wood,
        m,
    };
    w.bxr(
        v(-len * 0.2, 0.45, 0.42),
        v(0.5, 0.34, 0.4),
        Quat::from_rotation_y(0.1),
    );
    let a = m.transform_point3(v(-len * 0.5, 0.0, 0.0));
    let c = m.transform_point3(v(len * 0.5, 0.95, 0.8));
    stage.solid(a.min(c), a.max(c));
}

/// An oil drum standing at `at`, or lying on its side when `lying` gives a heading.
pub(super) fn drum(b: &mut Bits, at: Vec3, lying: Option<f32>, rng: &mut Rng) -> Drum {
    const R: f32 = 0.29;
    const H: f32 = 0.88;
    let (a, top) = match lying {
        None => (at, at + Vec3::Y * H),
        Some(yaw) => {
            let dir = Quat::from_rotation_y(yaw) * Vec3::X;
            (
                at + Vec3::Y * R - dir * H * 0.5,
                at + Vec3::Y * R + dir * H * 0.5,
            )
        }
    };
    let axis = (top - a).normalize();
    let part = if rng.chance(0.65) {
        &mut b.drum
    } else {
        &mut b.lids
    };
    part.tube(a, top, R, R, 20, false);
    // Recessed heads with a rolled chime, and two pressed ribs.
    b.lids.tube(
        a + axis * 0.02,
        a + axis * 0.021,
        R - 0.01,
        R - 0.01,
        20,
        true,
    );
    b.lids.tube(
        top - axis * 0.021,
        top - axis * 0.02,
        R - 0.01,
        R - 0.01,
        20,
        true,
    );
    for t in [0.0, 0.33, 0.67, 1.0] {
        b.lids.torus(a + axis * (H * t), axis, R, 0.012, (20, 5));
    }
    if lying.is_none() {
        b.caps.tube(
            top - axis * 0.02 + Vec3::X * 0.17,
            top + axis * 0.01 + Vec3::X * 0.17,
            0.035,
            0.035,
            8,
            true,
        );
    }
    let solid = if lying.is_none() {
        Collider::cylinder(at, R, H)
    } else {
        // Along the drum, and narrower than it at the top, where it is round.
        Collider::Box {
            center: (a + top) * 0.5,
            half_extents: Vec3::new(H * 0.5, R, R * 0.7),
            rotation: Quat::from_rotation_arc(Vec3::X, axis),
        }
    };
    Drum {
        middle: (a + top) * 0.5,
        turn: Quat::from_rotation_arc(Vec3::Y, axis),
        solid,
    }
}

/// A bank of steel lockers along the wall at `at`.
pub(super) fn lockers(
    b: &mut Bits,
    stage: &mut Stage,
    at: Vec3,
    yaw: f32,
    count: u32,
    rng: &mut Rng,
) {
    let m = place(at, yaw);
    let mut r = Local {
        part: &mut b.tin,
        m,
    };
    let v = Vec3::new;
    for k in 0..count {
        let x = (k as f32 - (count as f32 - 1.0) * 0.5) * 0.4;
        r.bx(v(x, 0.97, 0.22), v(0.39, 1.86, 0.02));
        r.bx(v(x - 0.19, 0.97, 0.22), v(0.015, 1.86, 0.44));
        r.bx(v(x + 0.19, 0.97, 0.22), v(0.015, 1.86, 0.44));
        r.bx(v(x, 1.9, 0.22), v(0.39, 0.02, 0.44));
        r.bx(v(x, 0.06, 0.22), v(0.39, 0.02, 0.44));
        r.bx(v(x, 1.45, 0.22), v(0.37, 0.015, 0.42));
        // The door: shut, ajar or hanging open.
        let swing = match (rng.f() * 4.0) as u32 {
            0 => rng.range(0.9, 1.9),
            1 => rng.range(0.1, 0.4),
            _ => 0.0,
        };
        let hinge =
            Mat4::from_rotation_translation(Quat::from_rotation_y(-swing), v(x - 0.19, 0.0, 0.44));
        r.m = m * hinge;
        r.bx(v(0.19, 0.97, 0.0), v(0.37, 1.82, 0.015));
        for y in [1.6_f32, 1.68, 1.76] {
            r.bx(v(0.19, y, 0.009), v(0.2, 0.02, 0.006));
        }
        r.m = m;
    }
    let w = count as f32 * 0.4;
    let a = m.transform_point3(v(-w * 0.5, 0.0, 0.0));
    let c = m.transform_point3(v(w * 0.5, 1.92, 0.46));
    stage.solid(a.min(c), a.max(c));
}
