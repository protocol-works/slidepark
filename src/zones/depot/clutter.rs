//! Workshop furniture and what was left lying about: benches, tool racks, oil drums, the
//! hoist and its chains, lockers, signs, buffer stops, a spare wheelset.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::kit::{Emit, Local, Part, Rng, Stage, place};
use super::{EAVES, HALF_GAUGE, HALF_L, HALF_W, Mats, TRACKS};

/// Where the caged work lamp stands, by the working tram's leading bogie.
pub(super) const WORK_LAMP: Vec3 = Vec3::new(6.25, 0.92, -14.7);

/// The parts the clutter is built into.
struct Bits {
    wood: Part,
    iron: Part,
    rust: Part,
    drum: Part,
    tin: Part,
    red: Part,
    paper: Part,
    brass: Part,
    links: Vec<Mat4>,
}

/// A hanging chain from `top` down to `bottom`, as instanced links.
fn chain(links: &mut Vec<Mat4>, top: Vec3, bottom: Vec3) {
    const PITCH: f32 = 0.05;
    let d = bottom - top;
    let count = (d.length() / PITCH) as u32;
    let dir = d.normalize_or(Vec3::NEG_Y);
    let align = Quat::from_rotation_arc(Vec3::Y, dir);
    for i in 0..count {
        let turn = Quat::from_rotation_y(if i % 2 == 0 { 0.0 } else { FRAC_PI_2 });
        links.push(Mat4::from_scale_rotation_translation(
            Vec3::new(1.0, 1.55, 1.0),
            align * turn,
            top + dir * (i as f32 * PITCH),
        ));
    }
}

/// A workbench against the wall at `at` (its back edge), `len` long, with a shelf and a vice.
fn bench(b: &mut Bits, stage: &mut Stage, at: Vec3, yaw: f32, len: f32, rng: &mut Rng) {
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
fn drum(b: &mut Bits, stage: &mut Stage, at: Vec3, lying: Option<f32>, rng: &mut Rng) {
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
        &mut b.rust
    };
    part.tube(a, top, R, R, 20, false);
    // Recessed heads with a rolled chime, and two pressed ribs.
    b.rust.tube(
        a + axis * 0.02,
        a + axis * 0.021,
        R - 0.01,
        R - 0.01,
        20,
        true,
    );
    b.rust.tube(
        top - axis * 0.021,
        top - axis * 0.02,
        R - 0.01,
        R - 0.01,
        20,
        true,
    );
    for t in [0.0, 0.33, 0.67, 1.0] {
        b.rust.torus(a + axis * (H * t), axis, R, 0.012, (20, 5));
    }
    if lying.is_none() {
        b.iron.tube(
            top - axis * 0.02 + Vec3::X * 0.17,
            top + axis * 0.01 + Vec3::X * 0.17,
            0.035,
            0.035,
            8,
            true,
        );
        stage
            .colliders
            .push(crate::zone::Collider::cylinder(at, R, H));
    } else {
        let lo = a.min(top) - Vec3::new(R, 0.0, R);
        let hi = a.max(top) + Vec3::new(R, 0.0, R);
        stage.solid(Vec3::new(lo.x, 0.0, lo.z), Vec3::new(hi.x, R * 2.0, hi.z));
    }
}

/// A bank of steel lockers along the wall at `at`.
fn lockers(b: &mut Bits, stage: &mut Stage, at: Vec3, yaw: f32, count: u32, rng: &mut Rng) {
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

/// Builds all the clutter.
pub(super) fn build(stage: &mut Stage, mats: &Mats) {
    let mut b = Bits {
        wood: Part::new(),
        iron: Part::new(),
        rust: Part::new(),
        drum: Part::new(),
        tin: Part::new(),
        red: Part::new(),
        paper: Part::new(),
        brass: Part::new(),
        links: Vec::new(),
    };
    let mut rng = Rng::new(909);
    let v = Vec3::new;
    let west = -HALF_W + 0.3;
    let east = HALF_W - 0.3;

    // Benches along the west wall (their backs to it), one across the corner by the office.
    bench(&mut b, stage, v(west, 0.0, -12.6), FRAC_PI_2, 2.9, &mut rng);
    bench(&mut b, stage, v(west, 0.0, 0.2), FRAC_PI_2, 2.4, &mut rng);
    bench(&mut b, stage, v(east, 0.0, 5.2), -FRAC_PI_2, 2.2, &mut rng);

    // Drums: a group by the west wall, a group by the east wall, strays.
    for (x, z) in [
        (-6.3, -5.4),
        (-6.25, -4.7),
        (-5.7, -5.0),
        (-6.3, -3.9),
        (6.3, 7.6),
        (6.25, 8.3),
        (5.7, 7.9),
    ] {
        let wobble = v(rng.jitter(0.05), 0.0, rng.jitter(0.05));
        drum(&mut b, stage, v(x, 0.0, z) + wobble, None, &mut rng);
    }
    drum(&mut b, stage, v(-5.3, 0.0, -3.5), Some(0.5), &mut rng);
    drum(&mut b, stage, v(5.6, 0.0, 9.6), None, &mut rng);
    drum(&mut b, stage, v(1.3, 0.0, 12.4), None, &mut rng);

    // Lockers on the east wall.
    lockers(
        &mut b,
        stage,
        v(east - 0.02, 0.0, 0.2),
        -FRAC_PI_2,
        5,
        &mut rng,
    );

    // Buffer stops at the ends of both tracks: a timber baulk on bent rails.
    for (x, z) in [(TRACKS[0], 16.2_f32), (TRACKS[1], 11.0)] {
        b.wood.bx(v(x, 0.95, z), v(2.2, 0.28, 0.3));
        for side in [-1.0_f32, 1.0] {
            let rx = x + side * HALF_GAUGE;
            b.rust
                .beam(v(rx, 0.0, z - 1.3), v(rx, 0.95, z - 0.1), 0.07, 0.13);
            b.rust
                .beam(v(rx, 0.0, z + 0.1), v(rx, 0.95, z + 0.1), 0.07, 0.13);
            b.rust
                .beam(v(rx, 0.5, z - 0.68), v(rx, 0.05, z + 0.1), 0.05, 0.08);
        }
        stage.solid(v(x - 1.1, 0.0, z - 0.2), v(x + 1.1, 1.1, z + 0.2));
    }

    // A spare wheelset on baulks in the west aisle, under the hoist.
    let wheels = v(-5.5, 0.0, 4.4);
    for side in [-1.0_f32, 1.0] {
        let c = wheels + v(0.0, 0.5, side * HALF_GAUGE);
        b.rust.tube(
            c - Vec3::Z * side * 0.02,
            c + Vec3::Z * side * 0.11,
            0.36,
            0.355,
            26,
            true,
        );
        b.rust.tube(
            c - Vec3::Z * side * 0.045,
            c - Vec3::Z * side * 0.02,
            0.39,
            0.39,
            26,
            true,
        );
        b.iron.tube(
            c + Vec3::Z * side * 0.11,
            c + Vec3::Z * side * 0.17,
            0.12,
            0.1,
            12,
            true,
        );
        b.wood
            .bx(wheels + v(0.0, 0.07, side * HALF_GAUGE), v(0.9, 0.14, 0.2));
    }
    b.iron.rod(
        wheels + v(0.0, 0.5, -0.95),
        wheels + v(0.0, 0.5, 0.95),
        0.065,
        12,
    );
    b.iron.tube(
        wheels + v(0.0, 0.5, -0.3),
        wheels + v(0.0, 0.5, 0.3),
        0.2,
        0.2,
        16,
        true,
    );
    stage.solid(wheels + v(-0.45, 0.0, -0.95), wheels + v(0.45, 0.9, 0.95));

    // The hoist: a runway beam hung from the trusses, a travelling block, chains and a hook.
    let (hx, hy) = (-5.5_f32, 6.4_f32);
    b.rust.bx(v(hx, hy, 5.0), v(0.16, 0.02, 10.6));
    b.rust.bx(v(hx, hy + 0.14, 5.0), v(0.02, 0.28, 10.6));
    b.rust.bx(v(hx, hy + 0.28, 5.0), v(0.16, 0.02, 10.6));
    for z in [0.0_f32, 5.0, 10.0] {
        b.iron
            .rod(v(hx, hy + 0.28, z), v(hx, EAVES - 0.3, z), 0.016, 6);
        b.iron
            .beam(v(hx, EAVES - 0.3, z), v(-4.6, EAVES - 0.25, z), 0.03, 0.03);
    }
    let block = v(hx, hy - 0.22, 4.4);
    b.iron.bx(block + Vec3::Y * 0.14, v(0.26, 0.12, 0.34));
    for dz in [-0.12_f32, 0.12] {
        b.iron.tube(
            block + v(-0.11, 0.2, dz),
            block + v(0.11, 0.2, dz),
            0.05,
            0.05,
            10,
            true,
        );
    }
    b.iron.tube(
        block + v(-0.07, -0.05, 0.0),
        block + v(0.07, -0.05, 0.0),
        0.14,
        0.14,
        14,
        true,
    );
    b.iron.bx(block - Vec3::Y * 0.05, v(0.18, 0.34, 0.1));
    let hook = v(hx, 2.25, 4.4);
    chain(&mut b.links, block - Vec3::Y * 0.2, hook + Vec3::Y * 0.2);
    // The hand chain hangs in a long loop to one side.
    chain(
        &mut b.links,
        block + v(0.1, -0.1, 0.1),
        v(hx + 0.34, 1.15, 4.62),
    );
    chain(
        &mut b.links,
        block + v(0.1, -0.1, -0.06),
        v(hx + 0.3, 1.2, 4.5),
    );
    b.iron.bx(hook + Vec3::Y * 0.12, v(0.1, 0.16, 0.08));
    b.iron
        .torus(hook - Vec3::Y * 0.04, Vec3::Z, 0.075, 0.022, (12, 6));
    // More chain: slung over a truss tie near the benches, and across the half-shut door.
    chain(
        &mut b.links,
        v(-4.6, EAVES - 0.2, -10.2),
        v(-4.6, 2.6, -10.2),
    );
    chain(
        &mut b.links,
        v(-4.55, EAVES - 0.2, -10.1),
        v(-4.5, 4.1, -10.05),
    );
    chain(&mut b.links, v(4.6, EAVES - 0.2, 5.3), v(4.62, 3.3, 5.3));

    // A ladder against the east wall and a sack barrow in the aisle.
    let ladder = Mat4::from_rotation_translation(Quat::from_rotation_z(0.22), v(6.05, 0.0, -4.2));
    {
        let mut l = Local {
            part: &mut b.wood,
            m: ladder,
        };
        for z in [-0.22_f32, 0.22] {
            l.bx(v(0.0, 2.3, z), v(0.035, 4.6, 0.07));
        }
        for k in 0..15 {
            l.bx(v(0.0, 0.3 + k as f32 * 0.29, 0.0), v(0.03, 0.03, 0.44));
        }
    }
    stage.solid(v(5.2, 0.0, -4.5), v(6.2, 2.0, -3.9));
    // A caged work lamp on a crate beside the working tram, its flex run to the car.
    let mut bulb = Part::new();
    b.wood.bxr(
        WORK_LAMP - Vec3::Y * 0.67,
        v(0.55, 0.5, 0.45),
        Quat::from_rotation_y(0.2),
    );
    b.iron.tube(
        WORK_LAMP - Vec3::Y * 0.42,
        WORK_LAMP - Vec3::Y * 0.4,
        0.09,
        0.09,
        10,
        true,
    );
    b.iron.rod(
        WORK_LAMP - Vec3::Y * 0.4,
        WORK_LAMP - Vec3::Y * 0.1,
        0.02,
        6,
    );
    bulb.ball(WORK_LAMP, 0.045, 10);
    for k in 0..6 {
        let a = k as f32 / 6.0 * 2.0 * PI;
        let out = v(a.cos(), 0.0, a.sin());
        b.iron.pipe(
            &[
                WORK_LAMP + out * 0.03 - Vec3::Y * 0.1,
                WORK_LAMP + out * 0.085,
                WORK_LAMP + out * 0.03 + Vec3::Y * 0.11,
            ],
            0.004,
            4,
        );
    }
    // The flex: off the crate, in lazy curves across the floor, up to the solebar.
    let ctrl = [
        WORK_LAMP - Vec3::Y * 0.4 + v(-0.12, 0.0, 0.05),
        v(5.85, -0.15, -14.2),
        v(5.3, 0.012, -13.2),
        v(4.9, 0.012, -14.6),
        v(4.6, 0.012, -13.4),
        v(4.3, 0.2, -14.0),
        v(4.22, 0.62, -14.05),
    ];
    let mut flex = Vec::new();
    for w in 0..ctrl.len() - 1 {
        let p0 = ctrl[w.saturating_sub(1)];
        let (p1, p2) = (ctrl[w], ctrl[w + 1]);
        let p3 = ctrl[(w + 2).min(ctrl.len() - 1)];
        for k in 0..6 {
            let t = k as f32 / 6.0;
            let at = 0.5
                * (2.0 * p1
                    + (p2 - p0) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t
                    + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t * t * t);
            flex.push(Vec3::new(at.x, at.y.max(0.012), at.z));
        }
    }
    flex.push(ctrl[ctrl.len() - 1]);
    b.iron.pipe(&flex, 0.009, 5);
    stage.solid(v(5.95, 0.0, -14.95), v(6.55, 0.6, -14.45));
    stage.emit(bulb, mats.bulb, Emit::GHOST);

    // Fire buckets on a rail, the enamel board between the doors, a fuse cupboard.
    for k in 0..3 {
        let c = v(HALF_W - 0.2, 1.3, -13.0 + k as f32 * 0.42);
        b.red.tube(c, c + Vec3::Y * 0.3, 0.1, 0.15, 12, false);
        b.red.tube(c, c + Vec3::Y * 0.005, 0.1, 0.1, 12, true);
        b.iron
            .torus(c + Vec3::Y * 0.36, Vec3::Z, 0.13, 0.008, (12, 4));
    }
    b.iron
        .bx(v(HALF_W - 0.06, 1.72, -12.58), v(0.04, 0.05, 1.4));
    b.tin.bx(v(HALF_W - 0.12, 1.55, -6.4), v(0.22, 0.9, 0.6));
    b.iron.pipe(
        &[v(HALF_W - 0.12, 2.0, -6.4), v(HALF_W - 0.12, 5.95, -6.4)],
        0.02,
        6,
    );
    for k in 0..3 {
        b.iron.bx(
            v(HALF_W - 0.25, 1.3 + k as f32 * 0.22, -6.4),
            v(0.04, 0.12, 0.08),
        );
    }

    // Stacks: sleepers, a pallet of rail offcuts, crates, a pile of bricks.
    for k in 0..7 {
        let (row, col) = (k / 3, k % 3);
        b.wood.bxr(
            v(
                -5.9 + col as f32 * 0.29,
                0.09 + row as f32 * 0.16,
                16.8 + rng.jitter(0.06),
            ),
            v(0.26, 0.15, 2.4),
            Quat::from_rotation_y(rng.jitter(0.03)),
        );
    }
    stage.solid(v(-6.1, 0.0, 15.5), v(-5.1, 0.5, 18.1));
    for k in 0..5 {
        b.rust.bxr(
            v(
                5.4 + rng.jitter(0.25),
                0.2 + k as f32 * 0.01,
                -2.2 + k as f32 * 0.16,
            ),
            v(1.6 + rng.jitter(0.4), 0.13, 0.07),
            Quat::from_rotation_y(rng.jitter(0.12)),
        );
    }
    b.wood.bx(v(5.4, 0.07, -1.9), v(1.2, 0.13, 1.0));
    stage.solid(v(4.7, 0.0, -2.5), v(6.2, 0.35, -1.3));
    for (x, z, s, yaw) in [
        (-6.2, 9.9, 0.6, 0.1),
        (-5.6, 10.3, 0.45, 0.5),
        (-6.15, 9.95, 0.4, 0.3),
    ] {
        let y = if s < 0.42 { 0.6 + s * 0.5 } else { s * 0.5 };
        b.wood
            .bxr(v(x, y, z), Vec3::splat(s), Quat::from_rotation_y(yaw));
    }
    stage.solid(v(-6.6, 0.0, 9.5), v(-5.3, 0.9, 10.6));
    for _ in 0..46 {
        let (x, z) = (-6.2 + rng.jitter(0.6), 12.2 + rng.jitter(0.9));
        let lift = (0.5 - ((x + 6.2).abs() + (z - 12.2).abs() * 0.6)).max(0.0) * 0.6;
        b.red.bxr(
            v(x, 0.035 + lift * rng.f(), z),
            v(0.215, 0.065, 0.1),
            Quat::from_rotation_y(rng.f() * PI)
                * Quat::from_rotation_x(rng.jitter(0.25))
                * Quat::from_rotation_z(rng.jitter(0.25)),
        );
    }

    // Hand tools dropped where they were last used.
    b.iron.bxr(
        v(-2.0, 0.02, 5.1),
        v(0.5, 0.03, 0.05),
        Quat::from_rotation_y(0.6),
    );
    b.iron.bxr(
        v(2.2, 0.02, 5.7),
        v(0.9, 0.03, 0.035),
        Quat::from_rotation_y(-0.3),
    );
    b.tin.tube(
        v(-1.9, 0.0, 12.7),
        v(-1.9, 0.27, 12.7),
        0.14,
        0.15,
        12,
        false,
    );

    stage.emit(b.wood, mats.wood, Emit::PROP);
    stage.emit(b.iron, mats.iron, Emit::PROP);
    stage.emit(b.rust, mats.rust, Emit::PROP);
    stage.emit(b.drum, mats.drum, Emit::PROP);
    stage.emit(b.tin, mats.tin, Emit::GHOST);
    stage.emit(b.red, mats.red, Emit::GHOST);
    stage.emit(b.paper, mats.paper, Emit::GHOST);
    stage.emit(b.brass, mats.brass_dull, Emit::GHOST);
    let links = InstancedMesh::from_matrices(
        Geometry::Torus {
            radius: 0.021,
            tube: 0.0065,
            radial_segments: 5,
            tubular_segments: 10,
        },
        mats.chain,
        b.links,
    )
    .with_pickable(false);
    stage.scene.add_instanced_mesh(links);

    // The enamel board between the doors, and its twin on the end wall by the tank.
    let mut sign = Part::new();
    sign.card(
        v(0.0, 3.0, -HALF_L + 0.05),
        v(1.05, 0.0, 0.0),
        v(0.0, 0.7, 0.0),
        [0.0, 0.0, 1.0, 1.0],
    );
    sign.card(
        v(2.3, 2.7, HALF_L - 0.05),
        v(-0.9, 0.0, 0.0),
        v(0.0, 0.6, 0.0),
        [0.0, 0.0, 1.0, 1.0],
    );
    stage.emit(sign, mats.sign, Emit::GHOST);
}
