//! The floors, walls and ceilings of the rooms.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::kit::{Frame, Hole, Panel, Sheet, arc, sweep};
use super::pools::{LONG, PLUNGE, SPLASH};
use super::skin::{self, Kind};
use super::slide::{COLLAR, IN_Y};
use super::tiling::{Side, Strip, Tiling, slab};
use super::{ARCH, Baths, HALL_H, HALL_X, HALL_Z, ROOM_A, ROOM_C, SPRING, VAULT};
use super::{plant, signs, wrong};

/// The lane on the floors, as `(x, z)` strips, from under the staff door to the last mark. It starts
/// below, in the plant room (see [`super::works`]).
pub(super) const LANE_FLOOR: [Strip; 10] = [
    ((3.45, 3.55), (plant::FRONT, 8.7)),
    ((0.9, 3.55), (8.7, 8.8)),
    ((0.9, 1.0), (3.4, 8.7)),
    ((-5.0, 1.0), (3.3, 3.4)),
    ((-5.0, -4.9), (-2.4, 3.3)),
    ((-6.0, -4.9), (-2.5, -2.4)),
    ((-5.0, -4.9), (-11.1, -10.8)),
    ((-5.0, 0.1), (-11.2, -11.1)),
    ((0.0, 0.1), (-13.4, -11.2)),
    ((-3.4, 0.1), (-13.5, -13.4)),
];
/// The last of it, along the side of the plunge pool to the boat.
pub(super) const LANE_LAST: Strip = ((-3.4, -3.3), (-18.0, -13.5));
/// And over the ceiling from the pool on the wall to the ladder.
const LANE_OVER: [Strip; 2] = [
    ((-6.0, -4.95), (-2.5, -2.4)),
    ((-5.05, -4.95), (-9.6, -2.5)),
];

pub(super) fn build(baths: &mut Baths<'_, '_>) {
    let mut t = Tiling::default();
    let arch = |u: f32| Hole::Door {
        u: (u - ARCH.0 - 0.05, u + ARCH.0 + 0.05),
        v: (-1.0, ARCH.1 + 0.05),
        r: ARCH.2 + 0.05,
    };

    // The bath hall.
    let (z0, z1) = HALL_Z;
    let vault = Some(VAULT);
    let left = Frame::wall_x(-HALL_X, 1.0);
    let right = Frame::wall_x(HALL_X, -1.0);
    let far = Frame::wall_z(z0, 1.0);
    let lane = |v: (f32, f32)| Hole::rect(wrong::LANE_U, v);
    for (frame, u, holes, patches) in [
        (
            left,
            (-z1, -z0),
            vec![],
            vec![
                wrong::UPRIGHT.hole(),
                lane((0.0, HALL_H)),
                signs::SHALLOW,
                signs::DEEP,
            ],
        ),
        (right, (z0, z1), vec![], vec![wrong::LOUNGER.hole()]),
        (
            far,
            (-HALL_X, HALL_X),
            vec![arch(0.0)],
            vec![wrong::BOARD.hole()],
        ),
        (
            Frame::wall_z(z1, -1.0),
            (-HALL_X, HALL_X),
            vec![arch(0.0)],
            vec![],
        ),
    ] {
        let hollow = [Hole::rect(wrong::UPRIGHT.u, wrong::UPRIGHT.v)];
        let hollow = if frame.n.x > 0.5 { &hollow[..] } else { &[] };
        let side = Side {
            frame,
            u,
            height: HALL_H,
            vault: None,
            holes: &holes,
            patches: &patches,
            hollow,
            thick: 0.3,
            bare: false,
        };
        t.side(&side, true, baths);
    }
    wrong::LOUNGER.add_to(&mut t.dado, &right);
    wrong::BOARD.add_to(&mut t.wall, &far);
    let mut line = Sheet::new();
    let mut tank = Sheet::new();
    wrong::upright(&mut tank, &mut line, &mut t.trim);
    for v in [
        (0.0, wrong::UPRIGHT.v.0 - 0.3),
        (wrong::UPRIGHT.v.1 + 0.3, HALL_H),
    ] {
        Panel {
            frame: left,
            u: wrong::LANE_U,
            v,
            holes: &[],
            vault: None,
        }
        .add_to(&mut line);
    }
    // The lunettes over the end walls, between the kerbs of the vault.
    for frame in [Frame::wall_z(z0, 1.0), Frame::wall_z(z1, -1.0)] {
        let panel = |v, vault| Panel {
            frame,
            u: (-VAULT.0, VAULT.0),
            v,
            holes: &[],
            vault,
        };
        panel((HALL_H, SPRING), None).add_to(&mut t.wall);
        panel((SPRING, SPRING), vault).add_to(&mut t.wall);
    }
    for side in [-1.0_f32, 1.0] {
        let x = (side * VAULT.0, side * HALL_X);
        let over = Frame::ceiling(HALL_H);
        let x = (x.0.min(x.1), x.0.max(x.1));
        if side < 0.0 {
            let patch = wrong::LADDER;
            let mut holes = LANE_OVER.to_vec();
            holes.push((patch.u, patch.v));
            slab(&mut t.wall, over, x, HALL_Z, &holes);
            patch.add_to(&mut t.wall, &over);
            for (x, z) in LANE_OVER {
                slab(&mut line, over, x, z, &[]);
            }
        } else {
            slab(&mut t.wall, over, x, HALL_Z, &[]);
        }
        // The kerb the vault stands on.
        let frame = Frame::wall_x(side * VAULT.0, -side);
        let u = if side < 0.0 { (-z1, -z0) } else { (z0, z1) };
        Panel {
            frame,
            u,
            v: (HALL_H + 0.08, SPRING),
            holes: &[],
            vault: None,
        }
        .add_to(&mut t.wall);
        let (a, b) = (frame.at(u.0, HALL_H, 0.0), frame.at(u.1, HALL_H, 0.0));
        let mut section = vec![(0.0, -0.082), (0.0, -0.03)];
        section.extend(arc((0.03, -0.026), 0.03, PI, FRAC_PI_2, 6));
        section.extend([(0.147, 0.004), (0.15, -0.002)]);
        // Seen from below, with the opening on the right.
        let path = [b, a];
        sweep(&mut t.trim, &path, false, Vec3::NEG_Y, &section);
    }
    t.deck(&mut line, (-HALL_X, HALL_X), HALL_Z, &[LONG.hole()]);

    // The changing room.
    let (half, (a0, a1), height) = ROOM_A;
    let mouth = Hole::Round {
        centre: Vec2::new(0.0, IN_Y),
        radius: COLLAR,
    };
    for (frame, u, holes) in [
        (Frame::wall_x(-half, 1.0), (-a1, -a0), vec![]),
        (Frame::wall_x(half, -1.0), (plant::FRONT, a1), vec![]),
        (
            Frame::wall_z(a0, 1.0),
            (-half, plant::CHEEK),
            vec![arch(0.0)],
        ),
        (Frame::wall_z(a1, -1.0), (-half, half), vec![mouth]),
    ] {
        let side = Side {
            frame,
            u,
            height,
            vault: None,
            holes: &holes,
            patches: &[],
            hollow: &[],
            thick: 0.3,
            bare: false,
        };
        t.side(&side, true, baths);
    }
    t.boxed_in(baths);
    let lobby = ((plant::CHEEK, half), (a0, plant::FRONT));
    t.deck(&mut line, (-half, half), (a0, a1), &[SPLASH.hole(), lobby]);
    slab(
        &mut t.wall,
        Frame::ceiling(height),
        (-half, half),
        (a0, a1),
        &[super::roof::LIGHT_A.hole()],
    );

    // The plunge room, all in the pools' own tile.
    let (half, (c0, c1), height) = ROOM_C;
    let mut c = Tiling::default();
    let left = Frame::wall_x(-half, 1.0);
    for (frame, u, holes, patches) in [
        (left, (-c1, -c0), vec![], vec![wrong::BOAT.hole()]),
        (Frame::wall_x(half, -1.0), (c0, c1), vec![], vec![]),
        (
            Frame::wall_z(c0, 1.0),
            (-half, half),
            vec![arch(0.0)],
            vec![],
        ),
        (
            Frame::wall_z(c1, -1.0),
            (-half, half),
            vec![arch(0.0)],
            vec![],
        ),
    ] {
        let side = Side {
            frame,
            u,
            height,
            vault: None,
            holes: &holes,
            patches: &patches,
            hollow: &[],
            thick: 0.3,
            bare: false,
        };
        c.side(&side, false, baths);
    }
    wrong::BOAT.add_to(&mut c.wall, &left);
    t.deck(&mut line, (-half, half), (c0, c1), &[PLUNGE.hole()]);
    slab(
        &mut t.wall,
        Frame::ceiling(height),
        (-half, half),
        (c0, c1),
        &[super::roof::LIGHT_C.hole()],
    );
    let Tiling {
        wall: plunge, cove, ..
    } = c;
    skin::lay(baths, &plunge, baths.mats.pool, Kind::Small);
    baths.tiled("plunge-walls", plunge, baths.mats.pool);
    baths.tiled("plunge-cove", cove, baths.mats.trim);

    // The openings, and the strips of floor in them.
    let u = (-ARCH.0, ARCH.0);
    for (front, deep) in [
        (Frame::wall_z(a0, 1.0), a0 - z1),
        (Frame::wall_z(z0, 1.0), z0 - c1),
        (Frame::wall_z(c0, 1.0), 0.45),
    ] {
        t.opening(front, u, ARCH.1, deep);
        let z = front.o.z;
        t.deck(
            &mut line,
            (-ARCH.0 - 0.06, ARCH.0 + 0.06),
            (z - deep, z),
            &[],
        );
    }

    beyond(baths);

    let mats = baths.mats;
    for (sheet, material, kind) in [
        (&t.wall, mats.wall, Kind::Wall),
        (&t.dado, mats.dado, Kind::Dado),
        (&t.deck, mats.deck, Kind::Deck),
    ] {
        skin::lay(baths, sheet, material, kind);
    }
    baths.tiled("walls", t.wall, mats.wall);
    baths.tiled("dado", t.dado, mats.dado);
    baths.tiled("deck", t.deck, mats.deck);
    skin::basin(baths, &[&t.trim], true);
    baths.tiled("mouldings", t.trim, mats.trim);
    baths.tiled("cove", t.cove, mats.trim);
    baths.tiled("lane", line, mats.navy);
    baths.tiled("upright", tank, mats.pool);
    ground(baths);
    super::earth::build(baths);
}

/// Two more rooms behind the gate, under water to the sills, with daylight in the last.
fn beyond(baths: &mut Baths<'_, '_>) {
    let mut t = Tiling::default();
    let mut floor = Sheet::new();
    let (half, height) = (ROOM_C.0, 3.0);
    let arch = |low: f32| Hole::Door {
        u: (-ARCH.0 - 0.05, ARCH.0 + 0.05),
        v: (low, ARCH.1 + 0.05),
        r: ARCH.2 + 0.05,
    };
    // Each room with how strong its daylight is, so that each is a step darker or lighter.
    let rooms = [
        ((-27.0, -20.55), 2.2),
        ((-33.9, -27.45), 13.0),
        ((-39.5, -34.35), 5.0),
    ];
    for (k, ((z0, z1), strength)) in rooms.into_iter().enumerate() {
        let last = k + 1 == rooms.len();
        for (frame, u, holes) in [
            (Frame::wall_x(-half, 1.0), (-z1, -z0), vec![]),
            (Frame::wall_x(half, -1.0), (z0, z1), vec![]),
            (
                Frame::wall_z(z0, 1.0),
                (-half, half),
                if last { vec![] } else { vec![arch(-1.0)] },
            ),
            (Frame::wall_z(z1, -1.0), (-half, half), vec![arch(-1.0)]),
        ] {
            let panel = |v| Panel {
                frame,
                u,
                v,
                holes: &holes,
                vault: None,
            };
            panel((0.9, height)).add_to(&mut t.wall);
            panel((-0.6, 0.9)).add_to(&mut t.dado);
        }
        slab(&mut floor, Frame::floor(-0.6), (-half, half), (z0, z1), &[]);
        slab(
            &mut t.wall,
            Frame::ceiling(height),
            (-half, half),
            (z0, z1),
            &[],
        );
        if !last {
            t.opening(Frame::wall_z(z0, 1.0), (-ARCH.0, ARCH.0), ARCH.1, 0.45);
        }
        // A lamp of daylight high in one corner.
        let middle = (z0 + z1) * 0.5;
        let x = if k == 0 { -2.4 } else { 1.2 };
        let at = Vec3::new(x, height - 0.05, middle);
        baths.baked.rects.push(RectAreaLight::look_at(
            at,
            at - Vec3::Y,
            0xdce8ee,
            strength,
            1.6,
            2.4,
        ));
    }
    let mats = baths.mats;
    baths.tiled("far-walls", t.wall, mats.wall);
    baths.tiled("far-dado", t.dado, mats.dado);
    baths.tiled("far-mouldings", t.trim, mats.trim);
    baths.tiled("far-floor", floor, mats.pool);
}

/// What the visitor walks on and under.
fn ground(baths: &mut Baths<'_, '_>) {
    let rooms = [
        ((-HALL_X, HALL_X), HALL_Z, Some(LONG)),
        ((-ROOM_A.0, ROOM_A.0), ROOM_A.1, Some(SPLASH)),
        ((-ROOM_C.0, ROOM_C.0), ROOM_C.1, Some(PLUNGE)),
    ];
    for (x, z, pool) in rooms {
        let Some(pool) = pool else { continue };
        let (px, pz) = pool.hole();
        for (x, z) in [
            (x, (z.0 - 0.5, pz.0)),
            (x, (pz.1, z.1 + 0.5)),
            ((x.0, px.0), pz),
            ((px.1, x.1), pz),
        ] {
            baths.solid(Vec3::new(x.0, -0.22, z.0), Vec3::new(x.1, 0.0, z.1));
        }
    }
    // Ceilings, so that nothing thrown leaves.
    for side in [-1.0_f32, 1.0] {
        let (a, b) = (side * super::VAULT.0, side * HALL_X);
        baths.solid(
            Vec3::new(a.min(b), HALL_H, HALL_Z.0),
            Vec3::new(a.max(b), HALL_H + 0.8, HALL_Z.1),
        );
    }
    for (half, z, height) in [ROOM_A, ROOM_C] {
        baths.solid(
            Vec3::new(-half, height, z.0),
            Vec3::new(half, height + 0.4, z.1),
        );
    }
}
