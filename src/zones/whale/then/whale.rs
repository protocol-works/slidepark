//! The whale of 1988, as she left the mould. She hangs from two trolleys on a rail under the beams,
//! carries a varnished gondola, and is just where today's whale is: both follow the same bones.

use super::*;
use crate::zones::whale::body::Skinned;
use crate::zones::whale::errand::SEAT;
use crate::zones::whale::swim::{self, ABOVE, HUNG, PALLET, TROLLEYS};
use crate::zones::whale::way::{PARTS, Way, rail};

/// Builds her, what she carries and what she hangs from.
pub(super) fn whale(past: &mut Past<'_>, props: &Props) {
    let (wood, white) = gondola();
    let mut steel = wrap::ironwork();
    if let Some(bolts) = wrap::collars().1.mesh {
        steel.add(bolts, |p| swim::along(p.z / body::LENGTH + 0.5));
    }
    trolleys(&mut steel);
    let canvas = props.stuff.matt(0xefe7d3).with_double_sided(true);
    for (skin, look, name, shadow) in [
        // What lies just under the skin throws her shadow.
        (beast::core(), props.green.whale, "then-whale-core", true),
        (beast::hide(), props.green.whale, "then-whale", false),
        (beast::limbs(), props.green.whale, "then-whale", false),
        (beast::eyes(), props.green.eye, "then-whale-eyes", false),
        (wrap::straps(), canvas, "then-whale-bands", false),
        (steel, props.mats.galv, "then-whale-steel", false),
        (wood, props.mats.glulam, "then-gondola", true),
        (
            white,
            props.stuff.paint(0xf3efe3),
            "then-gondola-white",
            false,
        ),
    ] {
        let Some(mesh) = skin.mesh else { continue };
        let bones = props.skeleton.clone();
        let node = past.scene.add_skinned_mesh(
            SkinnedMesh::new(mesh, skin.bones, skin.weights, bones, look)
                .with_name(name)
                .with_cast_shadow(shadow)
                .with_pickable(false),
        );
        past.show(node);
    }
    track(past, props);
    stop(past, props);
}

/// The gondola on the bone of today's pallet, and as large: a slatted floor, a white frame with a
/// rail round the side away from the deck, and two padded rests.
fn gondola() -> (Skinned, Skinned) {
    let home = swim::bind(PALLET);
    let (mut slats, mut white) = (Parts::new(), Parts::new());
    const HALF: Vec2 = Vec2::new(0.59, 1.19);
    let eased = |parts: &mut Parts, size: Vec3, at: Vec3| {
        parts.add(&kit::eased(size, 0.006), Mat4::from_translation(home + at));
    };
    for k in 0..11 {
        let x = (k as f32 - 5.0) * 0.105;
        // Their grain runs along `x` of the box.
        slats.add(
            &kit::eased(Vec3::new(2.34, 0.024, 0.092), 0.005),
            Mat4::from_rotation_translation(
                Quat::from_rotation_y(FRAC_PI_2),
                home + Vec3::new(x, -0.012, 0.0),
            ),
        );
    }
    for side in [-1.0_f32, 1.0] {
        eased(
            &mut white,
            Vec3::new(0.030, 0.130, 2.0 * HALF.y),
            Vec3::new(side * HALF.x, -0.062, 0.0),
        );
        eased(
            &mut white,
            Vec3::new(2.0 * HALF.x, 0.130, 0.030),
            Vec3::new(0.0, -0.062, side * HALF.y),
        );
        eased(
            &mut white,
            Vec3::new(2.0 * HALF.x - 0.04, 0.070, 0.06),
            Vec3::new(0.0, -0.060, side * 0.55),
        );
        // What lies on it lies in two rests.
        for (high, wide) in [(0.085, 0.30), (0.215, 0.10)] {
            eased(
                &mut white,
                Vec3::new(wide, if wide < 0.2 { 0.09 } else { 0.17 }, 0.10),
                SEAT.with_y(high) + Vec3::Z * (side * 0.30),
            );
        }
    }
    let corner = |z: f32, x: f32, y: f32| home + Vec3::new(x, y, z * (HALF.y - 0.03));
    let (near, far) = (0.30, -HALF.x + 0.03);
    for (y, r) in [(0.42, 0.017), (0.22, 0.010)] {
        white.bent(
            &[
                corner(-1.0, near, y),
                corner(-1.0, far + 0.10, y),
                corner(-0.97, far + 0.03, y),
                corner(-0.91, far, y),
                corner(0.91, far, y),
                corner(0.97, far + 0.03, y),
                corner(1.0, far + 0.10, y),
                corner(1.0, near, y),
            ],
            r,
            8,
        );
    }
    for (z, x) in [
        (-1.0, near),
        (-1.0, far + 0.10),
        (-0.30, far),
        (0.30, far),
        (1.0, far + 0.10),
        (1.0, near),
    ] {
        white.rod(corner(z, x, -0.01), corner(z, x, 0.42), 0.014, 8);
    }
    let held = |parts: Parts| {
        let mut skin = Skinned::default();
        skin.add(parts.mesh(), |_| {
            ([PALLET as u16, 0, 0, 0], [1.0, 0.0, 0.0, 0.0])
        });
        skin
    };
    (held(slats), held(white))
}

/// The trolleys and the cables she hangs from them by: their upper ends follow the trolley, their
/// lower ones her back.
fn trolleys(steel: &mut Skinned) {
    for (k, s) in HUNG.into_iter().enumerate() {
        let own = ([(TROLLEYS + k) as u16, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]);
        let at = swim::bind(TROLLEYS + k);
        let mut block = Parts::new();
        block.block(
            Vec3::new(0.09, 0.05, 0.30),
            0.008,
            at - Vec3::Y * 0.050,
            Quat::IDENTITY,
        );
        for x in [-0.072_f32, 0.072] {
            block.block(
                Vec3::new(0.010, 0.13, 0.26),
                0.003,
                at + Vec3::X * x,
                Quat::IDENTITY,
            );
            for z in [-0.08_f32, 0.08] {
                let axle = at + Vec3::new(x, 0.036, z);
                block.rod(axle, axle - Vec3::X * (x * 0.55), 0.028, 14);
            }
        }
        steel.add(block.mesh(), |_| own);
        let (lug, top) = (body::skin(s, 0.0) + Vec3::Y * 0.12, at - Vec3::Y * 0.07);
        let mut rope = Parts::new();
        rope.rod(lug, top, 0.0085, 8);
        steel.add(rope.mesh(), |p| {
            if p.y > 0.5 * (lug.y + ABOVE) {
                own
            } else {
                swim::along(s)
            }
        });
    }
}

/// The rail under the beams: her round, and the way along the deck that leaves it and comes back.
fn track(past: &mut Past<'_>, props: &Props) {
    let mut iron = Batch::new();
    let mut lay = |way: Way, from: f32, to: f32, cuts: u32| {
        // `(side, up)` of one face of it, from one edge to the other: the foot, its edges, the web.
        for (a, b) in [
            ((-0.050, 0.0), (0.050, 0.0)),
            ((-0.050, 0.010), (-0.050, 0.0)),
            ((0.050, 0.0), (0.050, 0.010)),
            ((-0.004, 0.12), (-0.004, 0.004)),
            ((0.004, 0.004), (0.004, 0.12)),
        ] {
            let face = |u: f32, v: f32| {
                let lap = from + (to - from) * u;
                let side = way.slope(lap).with_y(0.0).normalize_or(Vec3::X);
                let side = side.cross(Vec3::Y);
                let (x, y) = (a.0 + (b.0 - a.0) * v, a.1 + (b.1 - a.1) * v);
                (rail(way.at(lap)) + side * x + Vec3::Y * y, [u, v])
            };
            iron.add(&sheet(cuts, 1, face), Mat4::IDENTITY);
        }
        // A shoe under every beam it crosses.
        const STEPS: usize = 900;
        let at = |k: usize| from + (to - from) * k as f32 / STEPS as f32;
        for k in 0..STEPS {
            let (p, q) = (way.at(at(k)), way.at(at(k + 1)));
            if roof::BEAMS.iter().any(|z| (p.z - z) * (q.z - z) <= 0.0) {
                iron.block(
                    Vec3::new(0.16, 0.034, 0.20),
                    0.006,
                    rail(p) + Vec3::Y * 0.116,
                    Quat::IDENTITY,
                );
            }
        }
    };
    lay(Way(0.0), 0.0, 1.0, 120);
    lay(Way(1.0), PARTS.0, PARTS.1, 90);
    let look = props.stuff.paint(0xeee9dc).with_double_sided(true);
    for node in past.add(iron, look, "then-rail-above") {
        kit::shadowless(past.scene, &[node]);
    }
}

/// Where she comes to: two boards on the wall behind the deck.
fn stop(past: &mut Past<'_>, props: &Props) {
    let (mut faces, mut backs) = (Batch::new(), Batch::new());
    for (y, long, part) in [
        (deck::TOP + 3.30, 2.60_f32, 0.0_f32),
        (deck::TOP + 2.80, 1.50, 0.5),
    ] {
        let high = long * 120.0 / 512.0;
        let at = Vec3::new(-WALL_X + 0.05, y, 2.5);
        backs.block(
            Vec3::new(0.03, high + 0.02, long + 0.02),
            0.006,
            at,
            Quat::IDENTITY,
        );
        let face = |u: f32, v: f32| {
            (
                at + Vec3::new(0.0158, (0.5 - v) * high, (0.5 - u) * long),
                [part + 0.001 + 0.498 * u, (904.5 + 119.0 * v) / 1024.0],
            )
        };
        faces.add(&towards(sheet(1, 1, face), Vec3::X), Mat4::IDENTITY);
    }
    past.add(faces, props.signs, "then-stop");
    past.thin(backs, 0xe9e5d8);
}
