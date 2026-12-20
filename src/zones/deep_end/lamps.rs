//! The bulkhead lamps on the walls: which of them still burn, what light they give, and their glass
//! in either year.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::dress::{STILL, fixed};
use super::kit::Frame;
use super::{Baths, HALL_X, HALL_Z, ROOM_A, door, plant};
use crate::interact::kit::Parts;
use crate::interact::things::Stuff;

/// Bulkhead lamps: the wall, along it, and how high. The second of a pair has lost its glass.
pub(super) fn lamps() -> [(Frame, f32, f32); 10] {
    let left = Frame::wall_x(-HALL_X, 1.0);
    let right = Frame::wall_x(HALL_X, -1.0);
    let changing = Frame::wall_x(-ROOM_A.0, 1.0);
    let far = Frame::wall_z(HALL_Z.0, 1.0);
    // Over the staff door, or over a piece of wall.
    let staff = Frame::wall_z(plant::FRONT, 1.0);
    [
        (left, 0.3, 3.35),
        (left, 5.35, 3.35),
        (left, 10.0, 3.35),
        (right, 2.35, 3.35),
        (right, -2.9, 3.35),
        (right, -7.0, 3.35),
        (far, -3.3, 3.35),
        (far, 3.3, 3.35),
        (changing, -11.0, 2.45),
        (staff, door::PLATE.0, 2.68),
    ]
}

/// Those of them that still burn today: over the hung terrace, over the valves, and the one over the
/// wall where the staff door was.
pub(super) const BURNING: [usize; 3] = [3, 5, 9];

/// The places of the burning ones, for the shaders whose water mirrors them.
pub(super) fn lit() -> String {
    let lamps = lamps();
    let at = BURNING.map(|k| {
        let (frame, u, v) = &lamps[k];
        let p = frame.at(*u, *v, 0.1);
        [p.x, p.y, p.z, 1.0]
    });
    format!(
        "{}const LIT_COUNT = {};\n",
        super::skin::places("LIT", &at),
        at.len()
    )
}

/// The light of the burning ones: nearly all of it baked with its bounce, and a little live, which
/// glints on glaze and brass.
pub(super) fn burn(baths: &mut Baths<'_, '_>) {
    let lamps = lamps();
    for k in BURNING {
        let (frame, u, v) = &lamps[k];
        let at = frame.at(*u, *v, 0.22);
        let light = |strength, reach| PointLight::new(at, 0xffa050, strength, reach);
        baths.baked.points.push(light(2.4, 9.0));
        baths.scene.add_point_light(light(0.8, 5.5));
    }
}

/// Their iron: a cast base and a cage of two hoops over an opal glass.
pub(super) fn iron(baths: &mut Baths<'_, '_>) {
    let (mut cast, mut far) = (Parts::new(), Parts::new());
    for (frame, u, v) in lamps() {
        let turn = Quat::from_rotation_arc(Vec3::Y, frame.n);
        let cast = if frame.n.z > 0.5 { &mut far } else { &mut cast };
        cast.turned(
            &[
                (0.135, 0.0),
                (0.135, 0.02),
                (0.12, 0.034),
                (0.118, 0.046),
                (0.104, 0.048),
                (0.102, 0.03),
                (0.0, 0.03),
            ],
            28,
            frame.at(u, v, 0.0),
            turn,
        );
        for k in 0..2 {
            let a = PI * 0.5 * k as f32 + 0.785;
            let side = frame.u * a.cos() + frame.v * a.sin();
            let hoop: Vec<Vec3> = (0..=4)
                .map(|j| {
                    let b = PI * j as f32 / 4.0;
                    frame.at(u, v, 0.04) + side * (0.112 * b.cos()) + frame.n * (0.098 * b.sin())
                })
                .collect();
            cast.bent(&hoop, 0.0042, 6);
        }
    }
    let iron = baths.mats.white;
    baths.fitting("lamp-cast", cast.mesh(), iron);
    // The probes behind the far wall are dark, so what hangs on it has a lightmap.
    fixed(baths, "lamp-cast", far, iron);
}

/// The glass of the lamps: alight, or blind with dust where it is not broken.
pub(super) fn glasses(scene: &mut Scene, stuff: &Stuff, alight: bool) -> Vec<NodeId> {
    let (mut opal, mut shards, mut hot) = (Parts::new(), Parts::new(), Parts::new());
    for (k, (frame, u, v)) in lamps().iter().enumerate() {
        let turn = Quat::from_rotation_arc(Vec3::Y, frame.n);
        let at = frame.at(*u, *v, 0.03);
        let burns = !alight && BURNING.contains(&k);
        if alight || burns || k % 3 != 1 {
            let dome: Vec<(f32, f32)> = (0..=8)
                .map(|j| {
                    let a = FRAC_PI_2 * j as f32 / 8.0;
                    (0.1 * a.cos(), 0.012 + 0.082 * a.sin())
                })
                .collect();
            let glass = if burns { &mut hot } else { &mut opal };
            glass.turned(&dome, 24, at, turn);
        } else {
            // A rim of teeth, and the stump of the bulb.
            for j in 0..9_u32 {
                let a = j as f32 / 9.0 * TAU;
                let out = frame.u * a.cos() + frame.v * a.sin();
                let high = 0.016 + 0.03 * ((j * 7 + k as u32) % 5) as f32 / 5.0;
                shards.cone(
                    at + out * 0.098,
                    at + out * 0.092 + frame.n * high,
                    0.02,
                    0.001,
                    4,
                );
            }
            shards.turned(
                &[
                    (0.018, 0.0),
                    (0.018, 0.03),
                    (0.008, 0.032),
                    (0.004, 0.05),
                    (0.0, 0.05),
                ],
                12,
                at,
                turn,
            );
        }
    }
    let glass = stuff.plastic(if alight { 0xfff2d8 } else { 0x77705a });
    let glass = if alight {
        glass.with_emissive(2.6)
    } else {
        glass.with_roughness(0.72).with_clearcoat(0.0, 0.5)
    };
    let mut nodes = vec![opal.spawn(scene, glass, "lamp-opal", STILL)];
    if !alight {
        nodes.push(shards.spawn(scene, stuff.matt(0x6f6a5a), "lamp-shards", STILL));
        let lit = stuff.plastic(0xffc98a).with_emissive(3.2);
        nodes.push(hot.spawn(scene, lit, "lamp-opal", STILL));
    }
    nodes
}
