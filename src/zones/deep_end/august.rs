//! More of August 1988: what has been blown up and left on the water, cold drinks and sun hats by
//! the towels, strings of flags down both sides, and fresh paint where today there is rust.

use relic::prelude::*;

use super::flotsam;
use super::life::Bather;
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{Effect, EffectKind, Pose3, Trigger};
use crate::interact::things::{self, Stuff};

pub(super) const NO_SHADOW: [&str; 3] = ["cool", "hat-band", "glass"];

const STILL: Pose3 = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
const YEARS: (Trigger, Trigger) = (Trigger::Now, Trigger::Then);

/// What the visitor could not push about anyway: it goes up and down with the water and no more.
pub(super) fn afloat(scene: &mut Scene, stuff: &Stuff) -> Vec<Bather> {
    let tilt = Quat::from_rotation_x;
    let mut bathers = Vec::new();
    let mut add = |nodes: Vec<NodeId>, x: f32, z: f32, ride: f32, rest: f32, turn: Quat| {
        bathers.push(Bather {
            nodes,
            at: Vec2::new(x, z),
            ride,
            rest,
            turn,
        });
    };
    let turn = Quat::from_rotation_y;
    for (x, z, colour, yaw) in [
        (-0.15_f32, -0.5_f32, 0xe0a21e_u32, 0.3_f32),
        (-2.5, -1.5, 0x2479b8, 0.0),
    ] {
        let ring = things::swim_ring(scene, stuff, colour, STILL);
        add(ring.parts, x, z, 0.062, 0.115, turn(yaw));
    }
    for (x, z, colours, roll) in [
        (0.85_f32, 0.35_f32, [0xd8402c_u32, 0x1f74b5_u32], 0.8_f32),
        (-0.9, -5.6, [0xe8b021, 0x2e9c74], 2.1),
    ] {
        let ball = things::beach_ball(scene, stuff, colours, STILL);
        add(ball.parts, x, z, 0.165, 0.2, turn(roll) * tilt(roll));
    }
    let bed = flotsam::air_bed(scene, stuff, [0xe3ac22, 0xf0ead8], "ring-white");
    add(bed, 0.35, -3.9, 0.038, 0.064, turn(-0.9));
    bathers
}

/// Adds the rest, and says when all of it is there.
pub(super) fn build(scene: &mut Scene, stuff: &Stuff, bathers: &[Bather]) -> Vec<Effect> {
    let mut then: Vec<NodeId> = bathers.iter().flat_map(|b| b.nodes.clone()).collect();
    then.extend(drinks(scene, stuff));
    then.extend(hats(scene, stuff));
    let mut effects: Vec<Effect> = then
        .into_iter()
        .map(|node| Effect::new(Trigger::Then, 0.0, EffectKind::Show(node)))
        .collect();
    // What is afloat today from a rope that has come apart was still on it.
    for name in ["lane-float", "air-bed", "inner-tube"] {
        effects.extend(kit::only(scene, name, Trigger::Now));
    }
    // Fresh paint.
    let coats: [(&str, StandardMaterial); 7] = [
        ("lockers", stuff.paint(0x6fb59c)),
        ("locker-doors", stuff.paint(0x78bfa5)),
        ("bench-iron", stuff.paint(0x6fb59c)),
        ("pipes", stuff.paint(0x6fb59c)),
        ("ribs", stuff.paint(0xe9eee6)),
        ("purlins", stuff.paint(0xe9eee6)),
        ("bars", stuff.paint(0xe9eee6)),
    ];
    for (name, coat) in coats {
        effects.extend(kit::swap(scene, name, YEARS, |_| coat));
    }
    let varnish = stuff.paint(0x1c6b48).with_double_sided(true);
    effects.extend(kit::swap(scene, "boat", YEARS, |_| varnish));
    for (name, lighter) in [("dado", 1.12_f32), ("coping", 1.06)] {
        effects.extend(kit::swap(scene, name, YEARS, |m| kit::scrubbed(m, lighter)));
    }
    effects
}

/// Two strings of flags the length of the hall under the springing of the vault: from where to
/// where, and how far they sag.
pub(super) fn flags() -> Vec<(Vec3, Vec3, f32)> {
    let mut strings = Vec::new();
    for x in [-3.9_f32, 3.9] {
        for (a, b) in [(5.4_f32, -0.4_f32), (-0.4, -6.1), (-6.1, -11.85)] {
            strings.push((Vec3::new(x, 4.38, a), Vec3::new(x, 4.38, b), 0.30));
        }
    }
    strings
}

/// Bottles of lemonade in a pail of ice on the near deck, and a jug and glasses on the far one.
fn drinks(scene: &mut Scene, stuff: &Stuff) -> Vec<NodeId> {
    let mut pail = Parts::new();
    let mut ice = Parts::new();
    let mut glass = Parts::new();
    let mut caps = Parts::new();
    for at in [Vec3::new(-4.86, 0.0, 3.55), Vec3::new(4.95, 0.0, 1.35)] {
        pail.turned(
            &[
                (0.0, 0.004),
                (0.125, 0.004),
                (0.13, 0.0),
                (0.165, 0.25),
                (0.172, 0.256),
                (0.168, 0.262),
                (0.158, 0.25),
                (0.15, 0.20),
            ],
            32,
            at,
            Quat::IDENTITY,
        );
        for k in 0..16 {
            let a = k as f32 * 2.4;
            let r = 0.034 * (k as f32).sqrt();
            let turn = Quat::from_rotation_y(a) * Quat::from_rotation_x(0.6 * a.sin());
            ice.cuboid(
                Vec3::splat(0.045),
                at + Vec3::new(r * a.cos(), 0.205 + 0.012 * (a * 1.7).sin(), r * a.sin()),
                turn,
            );
        }
        for (k, (dx, dz, lean)) in [
            (0.05_f32, 0.03_f32, 0.2_f32),
            (-0.06, 0.02, -0.25),
            (0.0, -0.07, 0.12),
        ]
        .into_iter()
        .enumerate()
        {
            let turn = Quat::from_rotation_z(-lean) * Quat::from_rotation_x(0.1 * k as f32);
            let foot = at + Vec3::new(dx, 0.11, dz);
            glass.turned(
                &[
                    (0.0, 0.0),
                    (0.03, 0.0),
                    (0.032, 0.006),
                    (0.032, 0.12),
                    (0.026, 0.15),
                    (0.0125, 0.185),
                    (0.012, 0.222),
                    (0.0, 0.222),
                ],
                18,
                foot,
                turn,
            );
            caps.turned(
                &[(0.0145, 0.216), (0.0145, 0.228), (0.0, 0.23)],
                14,
                foot,
                turn,
            );
        }
    }
    vec![
        pail.spawn(scene, stuff.metal(0xc3c9c8, 0.28), "cool", STILL),
        ice.spawn(
            scene,
            stuff.plastic(0xdfeef2).with_clearcoat(1.0, 0.05),
            "cool",
            STILL,
        ),
        glass.spawn(
            scene,
            stuff.plastic(0xe39b24).with_clearcoat(1.0, 0.04),
            "glass",
            STILL,
        ),
        caps.spawn(scene, stuff.paint(0xc63b2b), "glass", STILL),
    ]
}

/// Straw hats, one on a chair's towel and two on the deck.
fn hats(scene: &mut Scene, stuff: &Stuff) -> Vec<NodeId> {
    let (mut straw, mut band) = (Parts::new(), Parts::new());
    for (x, z, yaw) in [
        (-4.5_f32, 0.95_f32, 0.2_f32),
        (4.75, -0.1, 1.0),
        (4.05, 3.1, 0.4),
    ] {
        let at = Vec3::new(x, 0.012, z);
        let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.04);
        straw.turned(
            &[
                (0.10, 0.004),
                (0.185, 0.0),
                (0.205, 0.006),
                (0.205, 0.010),
                (0.18, 0.006),
                (0.102, 0.012),
                (0.094, 0.075),
                (0.07, 0.102),
                (0.0, 0.108),
            ],
            26,
            at,
            turn,
        );
        band.turned(
            &[(0.1035, 0.014), (0.1005, 0.038), (0.0975, 0.038)],
            36,
            at,
            turn,
        );
    }
    vec![
        straw.spawn(scene, stuff.matt(0xd9bd82), "hat", STILL),
        band.spawn(scene, stuff.matt(0xb73a2c), "hat-band", STILL),
    ]
}
