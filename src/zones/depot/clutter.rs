//! Workshop furniture and what was left lying about: benches, tool racks, oil drums, the
//! hoist and its chains, lockers, signs, buffer stops, a spare wheelset.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::furniture::{bench, drum, lockers};
use super::kit::{Emit, Local, Part, Rng, Stage};
use super::{EAVES, HALF_GAUGE, HALF_L, HALF_W, Mats, TRACKS};

/// Where the caged work lamp stands, by the working tram's leading bogie.
pub(super) const WORK_LAMP: Vec3 = Vec3::new(6.25, 0.92, -14.7);

/// The parts the clutter is built into.
pub(super) struct Bits {
    pub(super) wood: Part,
    pub(super) iron: Part,
    pub(super) rust: Part,
    pub(super) drum: Part,
    /// What of a drum is not its side: these are taken away with it.
    pub(super) lids: Part,
    pub(super) caps: Part,
    pub(super) tin: Part,
    pub(super) red: Part,
    pub(super) paper: Part,
    pub(super) brass: Part,
    pub(super) links: Vec<Mat4>,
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

/// Where the oil drums are, `(x, z)`: the first [`GROUPED`] in groups, and then strays, the first of which lies.
pub(super) const DRUMS: [(f32, f32); 10] = [
    (-6.3, -5.4),
    (-6.25, -4.7),
    (-5.7, -5.0),
    (-6.3, -3.9),
    (6.3, 7.6),
    (6.25, 8.3),
    (5.7, 7.9),
    (-5.3, -3.5),
    (5.6, 9.6),
    (1.3, 12.4),
];
const GROUPED: usize = 7;

/// One of them: its middle, how it is turned from upright, and what one walks into.
pub(super) struct Drum {
    pub(super) middle: Vec3,
    pub(super) turn: Quat,
    pub(super) solid: crate::zone::Collider,
}

/// Builds all the clutter. Returns the drums with their meshes: they have not got a floor to stand on in every
/// year, and whoever takes them has to make them solid.
pub(super) fn build(stage: &mut Stage, mats: &Mats) -> (Vec<Drum>, Vec<NodeId>) {
    let mut b = Bits {
        wood: Part::new(),
        iron: Part::new(),
        rust: Part::new(),
        drum: Part::new(),
        lids: Part::new(),
        caps: Part::new(),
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
    let mut drums = Vec::with_capacity(DRUMS.len());
    for (k, (x, z)) in DRUMS.into_iter().enumerate() {
        let at = if k < GROUPED {
            v(x, 0.0, z) + v(rng.jitter(0.05), 0.0, rng.jitter(0.05))
        } else {
            v(x, 0.0, z)
        };
        // One of them has fallen over.
        let lying = (k == GROUPED).then_some(0.5);
        drums.push(drum(&mut b, at, lying, &mut rng));
    }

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
        // Round at its ends, or one would stick on corners that nobody looks down at.
        stage.solid(v(x - 0.88, 0.0, z - 0.2), v(x + 0.88, 1.1, z + 0.2));
        for side in [-1.0_f32, 1.0] {
            let end = x + side * 1.0;
            stage.solid(v(end - 0.12, 0.0, z - 0.09), v(end + 0.12, 1.1, z + 0.09));
        }
    }

    // A spare wheelset on baulks in the west aisle, under the hoist.
    let wheels = v(-5.5, 0.0, 4.4);
    for side in [-1.0_f32, 1.0] {
        let c = wheels + v(0.0, 0.5, side * HALF_GAUGE);
        // Flange, coned tread, the wheel centre dished in behind the tyre, and the hub.
        let z = |d: f32| c + Vec3::Z * side * d;
        b.rust.tube(z(-0.05), z(-0.036), 0.386, 0.396, 44, true);
        b.rust.tube(z(-0.036), z(-0.018), 0.396, 0.372, 44, false);
        b.rust.tube(z(-0.018), z(0.1), 0.372, 0.36, 44, false);
        b.rust.tube(z(0.1), z(0.112), 0.36, 0.352, 44, true);
        b.rust.tube(z(0.112), z(0.085), 0.31, 0.3, 44, false);
        b.iron.tube(z(0.07), z(0.086), 0.3, 0.3, 44, true);
        b.iron.torus(z(0.088), Vec3::Z, 0.305, 0.012, (44, 6));
        b.iron.tube(z(0.085), z(0.15), 0.17, 0.14, 24, true);
        b.iron.tube(z(0.15), z(0.19), 0.1, 0.09, 18, true);
        for k in 0..8 {
            let a = k as f32 * PI / 4.0;
            let at = z(0.086) + Vec3::new(a.cos(), a.sin(), 0.0) * 0.235;
            b.iron
                .tube(at, at + Vec3::Z * side * 0.018, 0.016, 0.014, 6, true);
        }
        b.wood
            .bx(wheels + v(0.0, 0.07, side * HALF_GAUGE), v(0.9, 0.14, 0.2));
        // Timber wedge chocks fore and aft of each tread so the wheelset cannot roll off the baulks.
        for end in [-1.0_f32, 1.0] {
            b.wood.bxr(
                wheels + v(end * 0.26, 0.185, side * (HALF_GAUGE + 0.04)),
                v(0.16, 0.1, 0.16),
                Quat::from_rotation_z(-end * 0.36),
            );
        }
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

    // A ladder leaning against the east wall.
    let ladder = Mat4::from_rotation_translation(Quat::from_rotation_z(-0.22), v(5.95, 0.0, -4.2));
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
    stage.solid(v(5.9, 0.0, -4.5), v(7.0, 2.0, -3.9));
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

    // Fire buckets hanging on curved iron hooks from a wall rail, plus a fuse cupboard.
    for k in 0..3 {
        let bz = -13.0 + k as f32 * 0.42;
        let c = v(HALF_W - 0.2, 1.24, bz);
        b.red.tube(c, c + Vec3::Y * 0.3, 0.1, 0.15, 12, false);
        b.red.tube(c, c + Vec3::Y * 0.005, 0.1, 0.1, 12, true);
        b.iron
            .torus(c + Vec3::Y * 0.36, Vec3::Z, 0.13, 0.008, (12, 4));
        // Wall hook connecting the rail to the top of the bucket handle.
        b.iron.pipe(
            &[
                v(HALF_W - 0.06, 1.72, bz),
                v(HALF_W - 0.2, 1.72, bz),
                v(HALF_W - 0.23, 1.75, bz),
            ],
            0.011,
            6,
        );
    }
    b.iron
        .bx(v(HALF_W - 0.06, 1.72, -12.58), v(0.04, 0.05, 1.4));
    // The cupboard, below the ledge of the window: a board on the wall, a box on that, and a door with two hinges, a
    // knob and a plate.
    let cup = v(HALF_W, 1.28, -6.3);
    b.wood.bx(cup + v(-0.012, 0.0, 0.0), v(0.034, 0.86, 0.64));
    b.tin.bx(cup + v(-0.095, 0.0, 0.0), v(0.15, 0.70, 0.48));
    b.tin.bx(cup + v(-0.179, 0.0, 0.0), v(0.014, 0.65, 0.43));
    for y in [-0.22_f32, 0.22] {
        b.iron.bx(cup + v(-0.189, y, 0.135), v(0.006, 0.035, 0.16));
        b.iron.tube(cup + v(-0.187, y - 0.03, 0.222), cup + v(-0.187, y + 0.03, 0.222), 0.011, 0.011, 8, true);
    }
    b.brass.tube(cup + v(-0.186, 0.0, -0.17), cup + v(-0.215, 0.0, -0.17), 0.017, 0.021, 12, true);
    b.paper.bx(cup + v(-0.1865, 0.17, 0.0), v(0.002, 0.075, 0.15));
    b.iron.pipe(&[cup + v(-0.07, -0.34, 0.12), cup + v(-0.07, -1.26, 0.12)], 0.016, 8);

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
                0.20,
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

    // The enamel board between the doors, and its twin on the end wall by the tank,
    // each backed by a rusted steel plate with four corner mounting bolts.
    let mut sign = Part::new();
    for (center, right, up, normal) in [
        (
            v(0.0, 3.0, -HALF_L + 0.05),
            v(1.05, 0.0, 0.0),
            v(0.0, 0.7, 0.0),
            Vec3::Z,
        ),
        (
            v(2.3, 2.7, HALF_L - 0.05),
            v(-0.9, 0.0, 0.0),
            v(0.0, 0.6, 0.0),
            Vec3::NEG_Z,
        ),
    ] {
        sign.card(center, right, up, [0.0, 0.0, 1.0, 1.0]);
        b.rust.bx(
            center - normal * 0.014,
            v(right.x.abs() * 2.0 + 0.04, up.y * 2.0 + 0.04, 0.022),
        );
        for sx in [-0.92_f32, 0.92] {
            for sy in [-0.88_f32, 0.88] {
                let bolt = center + right * sx + up * sy;
                b.iron.tube(
                    bolt - normal * 0.005,
                    bolt + normal * 0.016,
                    0.018,
                    0.015,
                    6,
                    true,
                );
            }
        }
    }
    stage.emit(b.wood, mats.wood, Emit::GHOST.no_mirror());
    stage.emit(b.iron, mats.iron, Emit::GHOST.no_mirror());
    stage.emit(b.rust, mats.rust, Emit::GHOST.no_mirror());
    let mut nodes = stage.emit(b.drum, mats.drum, Emit::PROP);
    nodes.extend(stage.emit(b.lids, mats.rust, Emit::GHOST.no_mirror()));
    nodes.extend(stage.emit(b.caps, mats.iron, Emit::GHOST.no_mirror()));
    stage.emit(b.tin, mats.tin, Emit::GHOST.no_mirror());
    stage.emit(b.red, mats.red, Emit::GHOST.no_mirror());
    stage.emit(b.paper, mats.paper, Emit::GHOST.no_mirror());
    stage.emit(b.brass, mats.brass_dull, Emit::GHOST.no_mirror());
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
    .with_reflect_in_mirrors(false)
    .with_pickable(false);
    stage.scene.add_instanced_mesh(links);
    stage.emit(sign, mats.sign, Emit::GHOST);
    (drums, nodes)
}
