//! The things lying about, which here means pressed against whatever is over them: the rack by
//! the west wall, the toys on the water, the lanterns that hang in the air, and the bell.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::lantern::{adrift, in_the_boat, lantern};
use super::life::Added;
use super::loose::{self, Paint};
use super::toll::BEAT;
use super::{BELL, HIGH, Mats, Set, WEST, geo, valves};
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{Effect, EffectKind, Item, Mark, Nature, Pose3};
use crate::interact::things::{self, Stuff};
use crate::zone::Collider;

/// The rack: its middle, the underside things rest against, and its size.
const RACK: Vec3 = Vec3::new(WEST + 0.02, 1.92, 4.55);
const RACK_SIZE: Vec2 = Vec2::new(0.5, 2.5);
/// How far the things in a boat are over its bottom boards.
pub(super) const BOARDS: f32 = super::boat::BOARDS + 0.012;

/// The rack: five slats in an angle-iron frame, stayed from above, since that is the way it is
/// loaded.
pub(super) fn rack(set: &mut Set<'_, '_>, timber: StandardMaterial) {
    let up = Quat::IDENTITY;
    let mut wood = Parts::new();
    for k in 0..5 {
        let x = RACK.x - RACK_SIZE.x * 0.5 + 0.05 + k as f32 * 0.1;
        wood.block(
            Vec3::new(0.085, 0.022, RACK_SIZE.y - 0.02),
            0.004,
            Vec3::new(
                x,
                RACK.y + 0.011,
                RACK.z + geo::between(k + 70, -0.008, 0.008),
            ),
            Quat::from_rotation_y(geo::between(k + 60, -0.004, 0.004)),
        );
    }
    set.detail(wood.mesh(), timber, "rack-slats");
    let mut iron = Parts::new();
    let wall = WEST - 0.25;
    for s in [-1.0_f32, 0.0, 1.0] {
        let z = RACK.z + s * (RACK_SIZE.y * 0.5 - 0.12);
        iron.block(
            Vec3::new(0.56, 0.035, 0.006),
            0.002,
            Vec3::new(wall + 0.28, RACK.y + 0.04, z),
            up,
        )
        .block(
            Vec3::new(0.56, 0.006, 0.04),
            0.002,
            Vec3::new(wall + 0.28, RACK.y + 0.026, z + 0.017),
            up,
        )
        .rod(
            Vec3::new(wall + 0.5, RACK.y + 0.045, z),
            Vec3::new(wall + 0.01, RACK.y + 0.47, z),
            0.009,
            10,
        )
        .block(
            Vec3::new(0.014, 0.56, 0.05),
            0.003,
            Vec3::new(wall + 0.007, RACK.y + 0.25, z),
            up,
        );
        for y in [0.08, 0.28, 0.47] {
            iron.turned(
                &[
                    (0.0, 0.0),
                    (0.013, 0.0),
                    (0.013, 0.008),
                    (0.0075, 0.01),
                    (0.0075, 0.018),
                    (0.0, 0.02),
                ],
                6,
                Vec3::new(wall + 0.014, RACK.y + y, z),
                Quat::from_rotation_arc(Vec3::Y, Vec3::X),
            );
        }
    }
    iron.block(
        Vec3::new(0.005, 0.045, RACK_SIZE.y),
        0.002,
        Vec3::new(RACK.x + RACK_SIZE.x * 0.5 + 0.004, RACK.y + 0.012, RACK.z),
        up,
    );
    set.detail(iron.mesh(), set.mats.rust, "rack-iron");
    set.colliders.push(Collider::cuboid(
        Vec3::new(RACK.x, RACK.y + 0.02, RACK.z),
        Vec3::new(RACK_SIZE.x, 0.04, RACK_SIZE.y),
    ));
}

/// A place under the rack, `along` it, for something `half` as tall; upside down.
fn under(along: f32, off: f32, half: f32, yaw: f32) -> Pose3 {
    Pose3::new(
        Vec3::new(RACK.x + off, RACK.y - half - 0.002, RACK.z + along),
        Quat::from_rotation_y(yaw) * Quat::from_rotation_x(PI),
    )
}

/// Afloat on the ceiling at rest, for something `half` as tall that sinks in by `sunk` of its
/// height.
pub(super) fn afloat(x: f32, z: f32, half: f32, sunk: f32, yaw: f32) -> Pose3 {
    Pose3::new(
        Vec3::new(x, HIGH + half * (2.0 * sunk - 1.0), z),
        Quat::from_rotation_y(yaw) * Quat::from_rotation_x(PI),
    )
}

/// `item` falling up at `pull` times the usual rate.
fn rising(mut item: Item, pull: f32) -> Item {
    item.nature = item.nature.with_gravity(-pull);
    item
}

/// The handwheel, at rest against the bottom boards of the boat at `boat`.
pub(super) fn handwheel(scene: &mut Scene, mats: &Mats, boat: Vec2) -> Item {
    let half = Vec3::new(valves::WHEEL, valves::WHEEL, 0.03);
    let home = Pose3::new(
        Vec3::new(boat.x + 0.02, HIGH - BOARDS - half.z, boat.y - 0.38),
        Quat::from_rotation_y(0.7) * Quat::from_rotation_x(FRAC_PI_2),
    );
    Item {
        name: "handwheel",
        parts: vec![valves::handwheel().spawn(scene, mats.red, "handwheel", home)],
        half,
        home,
        mass: 2.6,
        hold: Quat::from_rotation_x(-0.3),
        nature: Nature::RISES.with_density(0.5).with_bounce(0.15),
    }
}

/// How far below the water's level the things in the boats float.
pub(super) const IN_BOAT: f32 = BOARDS + 0.03;

/// A cast-iron weight with a ring in it.
fn weight(scene: &mut Scene, mats: &Mats, home: Pose3) -> Item {
    let mut iron = Parts::new();
    iron.turned(
        &[
            (0.0, -0.07),
            (0.066, -0.07),
            (0.074, -0.062),
            (0.076, -0.05),
            (0.076, 0.02),
            (0.07, 0.034),
            (0.034, 0.042),
            (0.026, 0.05),
            (0.026, 0.06),
            (0.0, 0.064),
        ],
        36,
        Vec3::ZERO,
        Quat::IDENTITY,
    )
    .ring(Vec3::Y * 0.078, Vec3::X, 0.024, 0.0065);
    Item {
        name: "iron weight",
        parts: vec![iron.spawn(scene, mats.rust, "weight", home)],
        half: Vec3::new(0.076, 0.07, 0.076),
        home,
        mass: 7.0,
        hold: Quat::from_rotation_x(PI),
        nature: Nature::RISES
            .with_gravity(-1.5)
            .with_density(6.0)
            .with_bounce(0.06),
    }
}

/// A hard blue brick with a frog in it.
fn brick(scene: &mut Scene, stuff: &Stuff, home: Pose3) -> Item {
    let mut clay = Parts::new();
    let size = Vec3::new(0.215, 0.05, 0.102);
    clay.block(size, 0.004, Vec3::Y * -0.0075, Quat::IDENTITY);
    for (at, size) in [
        (
            Vec3::new(0.0, 0.025, 0.0415),
            Vec3::new(0.215, 0.018, 0.019),
        ),
        (
            Vec3::new(0.0, 0.025, -0.0415),
            Vec3::new(0.215, 0.018, 0.019),
        ),
        (Vec3::new(0.095, 0.025, 0.0), Vec3::new(0.025, 0.018, 0.1)),
        (Vec3::new(-0.095, 0.025, 0.0), Vec3::new(0.025, 0.018, 0.1)),
    ] {
        clay.block(size, 0.004, at, Quat::IDENTITY);
    }
    Item {
        name: "brick",
        parts: vec![clay.spawn(scene, stuff.matt(0x57403c), "loose-brick", home)],
        half: Vec3::new(0.107, 0.034, 0.051),
        home,
        mass: 3.2,
        hold: Quat::from_rotation_y(FRAC_PI_2),
        nature: Nature::RISES
            .with_gravity(-1.25)
            .with_density(2.2)
            .with_bounce(0.1),
    }
}

/// Everything loose but the handwheel, which lies in the boat at `boat`. `added` is told what to
/// watch.
pub(super) fn things(
    scene: &mut Scene,
    (stuff, mats, paint): (&Stuff, &Mats, &Paint),
    added: &mut Added,
    boat: Vec2,
) -> Vec<Item> {
    // A bottle floats on its side.
    let mut bottle = afloat(0.55, -6.6, 0.035, 0.45, 0.9);
    bottle.rotation *= Quat::from_rotation_z(FRAC_PI_2);
    let mut items = vec![
        loose::floats(scene, paint, afloat(1.05, 4.9, 0.052, 0.28, 0.4)),
        loose::floats(scene, paint, afloat(2.9, 0.6, 0.052, 0.28, 2.3)),
        loose::decoy(scene, paint, afloat(-0.85, -2.9, 0.10, 0.30, 0.6)),
        loose::rope(scene, paint, under(-1.07, 0.02, 0.036, 2.2)),
        weight(scene, mats, under(-0.79, -0.04, 0.07, 0.0)),
        loose::decoy(scene, paint, under(-0.50, 0.03, 0.10, 2.5)),
        loose::mug(scene, paint, under(-0.23, 0.06, 0.053, 0.9)),
        rising(
            things::bucket(scene, stuff, under(0.08, 0.03, 0.13, 1.1)),
            1.0,
        ),
        brick(scene, stuff, under(0.34, 0.04, 0.034, 0.25)),
        loose::belt(scene, paint, under(0.83, 0.02, 0.047, 2.6)),
        rising(things::bottle(scene, bottle), 1.0),
    ];
    for at in [
        Vec3::new(-0.85, 1.34, 5.3),
        Vec3::new(3.7, 1.5, 1.6),
        Vec3::new(-4.1, 1.22, -0.9),
        // By the bell, so that it is seen and its notice can be read.
        Vec3::new(1.12, 1.82, -3.05),
    ] {
        let home = Pose3::new(
            at,
            Quat::from_rotation_y(at.x) * Quat::from_rotation_z(0.12),
        );
        let (item, body) = lantern(scene, stuff, home);
        let light = scene.add_point_light(PointLight::new(at, 0xffa54f, 1.1, 4.5));
        added.lanterns.push((body, light));
        items.push(item);
    }
    items.push(in_the_boat(scene, stuff, boat, added));
    items.push(adrift(scene, stuff, Vec2::new(-5.2, -0.62), added));
    items
}

/// How much bigger it is than a ship's bell.
const BELL_SIZE: f32 = 1.5;

/// The boatman's bell, which hangs the way everything hangs here: up.
pub(super) fn bell(scene: &mut Scene, stuff: &Stuff, index: usize) -> (Mark, Vec<Effect>) {
    let out = Vec3::NEG_X;
    let over = Quat::from_axis_angle(out, PI);
    let (mut mark, mut effects) = things::bell(scene, stuff, BELL, out, index);
    for node in kit::find(scene, "bell-arm") {
        if let Some(t) = scene.transform_mut(node) {
            t.rotation = over;
            t.position = BELL - over * (BELL * BELL_SIZE);
            t.scale = Vec3::splat(BELL_SIZE);
        }
    }
    for node in ["bell-cup", "bell-clapper"]
        .map(|name| kit::find(scene, name))
        .concat()
    {
        if let Some(t) = scene.transform_mut(node) {
            t.rotation = over;
            t.scale = Vec3::splat(BELL_SIZE);
        }
    }
    // The cup, and the clapper inside it, which goes a little further, as far as the rim lets it.
    for (effect, wide) in effects.iter_mut().zip([0.75, 1.02]) {
        // Half a swing for every stroke of the toll.
        if let EffectKind::Swing {
            base,
            angle,
            swings,
            ..
        } = &mut effect.kind
        {
            *base = over;
            *angle = wide;
            effect.seconds = 6.0;
            *swings = 6.0 / (2.0 * BEAT);
        }
    }
    mark.centre = BELL + Vec3::Y * 0.14;
    // Wide things cannot get nearer than the pier lets them.
    mark.radius = 0.34;
    (mark, effects)
}

/// The switch for the lamps down the hall: an iron-clad box with a brass lever at its side.
/// Returns the lever, modelled about its pin.
pub(super) fn switch(set: &mut Set<'_, '_>, at: Vec3) -> NodeId {
    let up = Quat::IDENTITY;
    let mut iron = Parts::new();
    iron.block(Vec3::new(0.26, 0.36, 0.02), 0.008, at + Vec3::Z * 0.01, up)
        .block(Vec3::new(0.22, 0.31, 0.11), 0.02, at + Vec3::Z * 0.07, up)
        .block(
            Vec3::new(0.235, 0.025, 0.12),
            0.008,
            at + Vec3::new(0.0, 0.15, 0.07),
            up,
        )
        .block(
            Vec3::new(0.235, 0.025, 0.12),
            0.008,
            at + Vec3::new(0.0, -0.15, 0.07),
            up,
        )
        .turned(
            &[
                (0.0, 0.0),
                (0.038, 0.0),
                (0.038, 0.014),
                (0.02, 0.02),
                (0.016, 0.04),
                (0.0, 0.04),
            ],
            20,
            at + Vec3::new(0.11, 0.0, 0.07),
            Quat::from_rotation_arc(Vec3::Y, Vec3::X),
        )
        .rod(
            at + Vec3::new(0.0, 0.16, 0.05),
            at + Vec3::new(0.0, 1.9, 0.03),
            0.0125,
            10,
        )
        .rod(
            at + Vec3::new(-0.06, -0.16, 0.05),
            at + Vec3::new(-0.06, -1.2, 0.03),
            0.0125,
            10,
        );
    for (x, y) in [(-0.09, 0.12), (0.09, 0.12), (-0.09, -0.12), (0.09, -0.12)] {
        iron.egg(
            Vec3::new(0.009, 0.009, 0.005),
            at + Vec3::new(x, y, 0.126),
            up,
        );
    }
    set.detail(iron.mesh(), set.mats.iron, "switch-box");
    let mut lever = Parts::new();
    lever
        .turned(
            &[(0.0, 0.0), (0.02, 0.0), (0.02, 0.016), (0.0, 0.018)],
            16,
            Vec3::ZERO,
            Quat::from_rotation_arc(Vec3::Y, Vec3::X),
        )
        .block(
            Vec3::new(0.01, 0.15, 0.022),
            0.003,
            Vec3::new(0.01, 0.07, 0.0),
            up,
        )
        .turned(
            &[
                (0.0, 0.0),
                (0.011, 0.004),
                (0.016, 0.02),
                (0.015, 0.06),
                (0.011, 0.078),
                (0.0, 0.084),
            ],
            18,
            Vec3::new(0.01, 0.14, 0.0),
            up,
        );
    let pose = Pose3::new(at + Vec3::new(0.15, 0.0, 0.07), Quat::from_rotation_x(0.7));
    let node = lever.spawn(&mut set.scene, set.mats.brass, "switch-lever", pose);
    set.probe_lit.push(node);
    node
}

/// Chains that hang up from the floor grating into the water, and what is on the end of them.
pub(super) fn chains(set: &mut Set<'_, '_>) {
    let (mut iron, mut links) = (Parts::new(), geo::empty());
    for (n, foot) in [
        Vec3::new(-5.35, 0.0, -8.6),
        Vec3::new(5.2, 0.0, 6.2),
        Vec3::new(3.1, 0.0, -8.9),
    ]
    .into_iter()
    .enumerate()
    {
        iron.turned(
            &[
                (0.0, 0.0),
                (0.07, 0.0),
                (0.07, 0.012),
                (0.03, 0.02),
                (0.0, 0.022),
            ],
            20,
            foot,
            Quat::IDENTITY,
        );
        let high = 2.5 + 0.6 * n as f32;
        let link = 0.062;
        for k in 0..(high / link) as u32 {
            let t = k as f32 / 40.0;
            let sway = Vec3::new(
                (t * 2.1 + n as f32).sin() * 0.02,
                0.0,
                (t * 1.7).cos() * 0.02,
            );
            let turn = if k % 2 == 0 { 0.0 } else { FRAC_PI_2 } + n as f32;
            let (across, middle) = (
                Quat::from_rotation_y(turn) * Vec3::X,
                foot + sway + Vec3::Y * (0.05 + k as f32 * link),
            );
            geo::patch(&mut links, (10, 4), |a, b| {
                let (a, b) = (a * TAU, b * TAU);
                let out = (across * (a.cos() * 2.0) + Vec3::Y * a.sin()).normalize();
                let n = out * b.cos() + across.cross(Vec3::Y) * b.sin();
                let on = across * (a.cos() * 0.02) + Vec3::Y * (a.sin() * 0.04);
                (middle + on + n * 0.0058, n, [a * 0.03, b * 0.006])
            });
        }
        iron.ring(foot + Vec3::Y * (high + 0.09), Vec3::X, 0.05, 0.008);
    }
    iron.add(&links, Mat4::IDENTITY);
    set.detail(iron.mesh(), set.mats.rust, "chains");
}
