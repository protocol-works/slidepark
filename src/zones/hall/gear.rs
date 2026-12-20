//! What belongs to this hall and no other: the foam mats one slides on, the mop bucket on its
//! castors, and the attendant's whistle, which still hangs on its hook.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::NEAR;
use super::air::AIR;
use super::geo::{Point, Sheets, hash};
use super::motion::Cues;
use super::shell::{COLUMN, COLUMNS};
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Item, Nature, Pose3, Toy, Trigger};
use crate::interact::things::{self, Stuff};

/// Half the size of a foam mat, its long side along `z`.
const MAT: Vec3 = Vec3::new(0.25, 0.024, 0.46);
const COLOURS: [u32; 3] = [0x2f6a9c, 0xb8452f, 0xc9a23a];
/// Half the size of the bucket on its castors.
const PAIL: Vec3 = Vec3::new(0.17, 0.23, 0.215);
/// The hook the whistle hangs on, on the side of a column one passes on the way in.
const HOOK: Vec3 = Vec3::new(COLUMNS[6].x, 1.74, COLUMNS[6].y);

/// One mat, bowed by so much over its length: closed foam with a hand hole at the front.
fn mat(to: &mut Sheets, bow: f32, place: Mat4) {
    const AROUND: usize = 28;
    let edge = |k: usize, shrink: f32| {
        let a = k as f32 / AROUND as f32 * TAU;
        // A rectangle whose corners have been sat on for years.
        let (c, s) = (a.cos(), a.sin());
        let round = |v: f32| v.signum() * v.abs().powf(0.24);
        Vec2::new(round(c) * (MAT.x - shrink), round(s) * (MAT.z - shrink))
    };
    let lie = |p: Vec2, y: f32| -> Point {
        let up = bow * ((p.y / MAT.z).powi(2) - 0.4);
        let at = place.transform_point3(Vec3::new(p.x, y + up, p.y));
        (at, p)
    };
    let rows: Vec<Vec<Point>> = [
        (0.0, 1.0),
        (0.5, 1.0),
        (0.0, 1.0),
        (0.004, 0.6),
        (0.004, -0.6),
        (0.0, -1.0),
        (0.5, -1.0),
        (0.0, -1.0),
    ]
    .into_iter()
    .enumerate()
    .map(|(r, (shrink, y))| {
        (0..=AROUND)
            .map(|k| {
                let whole = edge(k, 0.0);
                let p = match r {
                    0 | 7 => Vec2::ZERO,
                    1 | 6 => whole * shrink,
                    2 | 5 => edge(k, 0.012),
                    _ => edge(k, shrink * 0.5),
                };
                lie(p, y * MAT.y)
            })
            .collect()
    })
    .collect();
    to.whole(&rows, true);
}

/// The mats: two that float where they were let go, and the rest in their stack by the near wall.
pub(super) fn mats(scene: &mut Scene, stuff: &Stuff) -> Vec<Item> {
    let foam = |hex: u32| stuff.matt(hex).with_double_sided(true);
    let mut piles = [Sheets::new(), Sheets::new(), Sheets::new()];
    for k in 0..9 {
        let h = |salt: u32| hash(k, 6, 1000 + salt);
        let slid = if k == 8 { 0.16 } else { 0.035 };
        let at = Vec3::new(
            -9.35 + slid * (h(0) - 0.5) * 2.0,
            MAT.y + 0.004 + k as f32 * (MAT.y * 2.0 + 0.0015),
            NEAR - 0.62 + slid * (h(1) - 0.5),
        );
        let turn = Quat::from_rotation_y(PI / 2.0 + slid * 2.4 * (h(2) - 0.5));
        let place = Mat4::from_rotation_translation(turn, at);
        mat(&mut piles[k as usize % 3], 0.0, place);
    }
    for (pile, hex) in piles.into_iter().zip(COLOURS) {
        for node in pile.lay(scene, foam(hex), "hall-mats") {
            things::unshadowed(scene, node);
        }
    }
    let nature = Nature::PLAIN.with_bounce(0.12).with_density(0.1).kicked();
    [(-6.55, 3.15, 0.5, 0), (-7.6, 2.35, 1.25, 1)]
        .into_iter()
        .map(|(x, z, yaw, which): (f32, f32, f32, usize)| {
            let home = Pose3::new(
                Vec3::new(x, AIR + MAT.y * 0.8, z),
                Quat::from_rotation_y(yaw),
            );
            let mut own = Sheets::new();
            mat(&mut own, 0.012, Mat4::IDENTITY);
            let parts = own.lay(scene, foam(COLOURS[which]), "foam-mat");
            for part in &parts {
                if let Some(t) = scene.transform_mut(*part) {
                    (t.position, t.rotation) = (home.position, home.rotation);
                }
            }
            Item {
                name: "foam mat",
                parts,
                half: MAT,
                home,
                mass: 0.7,
                hold: Quat::from_rotation_y(PI / 2.0),
                nature,
            }
        })
        .collect()
}

/// The mop bucket. It is heavy, and stands on the floor whatever the air does; a push, and it runs
/// off on its castors.
pub(super) fn pail(scene: &mut Scene, stuff: &Stuff) -> Item {
    let home = Pose3::new(Vec3::new(-9.1, PAIL.y, -0.35), Quat::from_rotation_y(0.7));
    let low = -PAIL.y + 0.075;
    let mut tub = Parts::new();
    // An oval tub, wider at the top, with a rolled rim.
    let oval = Mat4::from_scale(Vec3::new(0.78, 1.0, 1.06));
    let mut round = Parts::new();
    round.turned(
        &[
            (0.0, low + 0.012),
            (0.138, low + 0.012),
            (0.14, low),
            (0.15, low),
            (0.186, 0.118),
            (0.2, 0.122),
            (0.2, 0.134),
            (0.184, 0.134),
            (0.146, low + 0.02),
            (0.0, low + 0.02),
        ],
        32,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    tub.add(&round.mesh(), oval);
    // The press for the mop, hooked over the back.
    tub.block(
        Vec3::new(0.2, 0.1, 0.012),
        0.005,
        Vec3::new(0.0, 0.165, -0.15),
        Quat::from_rotation_x(0.16),
    )
    .block(
        Vec3::new(0.2, 0.1, 0.012),
        0.005,
        Vec3::new(0.0, 0.165, -0.045),
        Quat::from_rotation_x(-0.16),
    );
    let mut steel = Parts::new();
    steel
        .rod(
            Vec3::new(0.108, 0.17, -0.1),
            Vec3::new(0.108, PAIL.y - 0.005, 0.06),
            0.008,
            10,
        )
        .bent(
            &[
                Vec3::new(-0.15, 0.12, 0.0),
                Vec3::new(-0.13, 0.17, 0.11),
                Vec3::new(0.0, 0.185, 0.19),
                Vec3::new(0.13, 0.17, 0.11),
                Vec3::new(0.15, 0.12, 0.0),
            ],
            0.0035,
            8,
        );
    let mut wheels = Parts::new();
    for (k, (x, z)) in [(-0.09, -0.13), (0.09, -0.13), (-0.09, 0.13), (0.09, 0.13)]
        .into_iter()
        .enumerate()
    {
        // Castors stop as they like.
        let turn = Quat::from_rotation_y(0.9 * k as f32 + 0.3);
        let hub = Vec3::new(x, -PAIL.y + 0.026, z);
        let axle = turn * Vec3::X * 0.0085;
        wheels.rod(hub - axle, hub + axle, 0.026, 18);
        steel
            .rod(hub + Vec3::Y * 0.03, hub + Vec3::Y * 0.055, 0.009, 10)
            .block(
                Vec3::new(0.028, 0.006, 0.03),
                0.002,
                hub + Vec3::Y * 0.031,
                turn,
            );
    }
    // What is left in it, grey.
    let mut water = Parts::new();
    let mut level = Parts::new();
    level.turned(
        &[(0.0, 0.0), (0.17, 0.0), (0.17, -0.004), (0.0, -0.004)],
        32,
        Vec3::new(0.0, 0.03, 0.0),
        Quat::IDENTITY,
    );
    water.add(&level.mesh(), oval);
    let tub = tub.spawn(
        scene,
        stuff.plastic(0xd2a425).with_double_sided(true),
        "mop-bucket",
        home,
    );
    let steel = steel.spawn(scene, stuff.metal(0x8f9492, 0.4), "mop-bucket-steel", home);
    let wheels = wheels.spawn(scene, stuff.matt(0x2b2c2e), "mop-bucket-castors", home);
    let grey = stuff.plastic(0x3c4440).with_roughness(0.06);
    let water = water.spawn(scene, grey, "mop-bucket-water", home);
    let parts = [steel, wheels, water].map(|node| things::unshadowed(scene, node));
    Item {
        name: "mop bucket",
        parts: [vec![tub], parts.to_vec()].concat(),
        half: PAIL,
        home,
        mass: 4.5,
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN.with_bounce(0.05).with_density(3.0).kicked(),
    }
}

/// The whistle on its cord. Blown, it wakes the lamps over the slides, one after the other.
pub(super) fn whistle(
    scene: &mut Scene,
    stuff: &Stuff,
    cues: &Cues,
    toy: usize,
) -> (Toy, Vec<Effect>) {
    // On the side of the column that whoever has landed sees.
    let out = Vec3::NEG_X;
    let hook = HOOK + out * (COLUMN * 0.5);
    let pin = Pose3::new(hook + out * 0.03, Quat::IDENTITY);
    let mut screw = Parts::new();
    screw.rod(hook, hook + out * 0.012, 0.016, 14).bent(
        &[
            hook + out * 0.01,
            hook + out * 0.032 - Vec3::Y * 0.004,
            hook + out * 0.044 + Vec3::Y * 0.012,
        ],
        0.0035,
        8,
    );
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let screw = screw.spawn(scene, stuff.metal(0x8f9492, 0.4), "whistle-hook", still);
    things::unshadowed(scene, screw);
    let drop = Vec3::NEG_Y * 0.3;
    let mut cord = Parts::new();
    let side = |s: f32| {
        vec![
            Vec3::Y * 0.002,
            Vec3::new(0.0, -0.07, s * 0.03),
            Vec3::new(0.0, -0.18, s * 0.026),
            drop + Vec3::Y * 0.02,
        ]
    };
    cord.bent(&side(1.0), 0.0028, 7)
        .bent(&side(-1.0), 0.0028, 7);
    let mut pea = Parts::new();
    // A round chamber with a flat mouthpiece, and the ring it hangs by.
    let mid = drop - Vec3::Y * 0.012;
    pea.rod(mid - Vec3::X * 0.0095, mid + Vec3::X * 0.0095, 0.0145, 24)
        .block(
            Vec3::new(0.018, 0.011, 0.034),
            0.002,
            mid + Vec3::new(0.0, 0.008, 0.024),
            Quat::IDENTITY,
        )
        .ring(drop + Vec3::Y * 0.01, Vec3::X, 0.007, 0.0014);
    let cord = cord.spawn(scene, stuff.matt(0xb5332a), "whistle-cord", pin);
    let pea = pea.spawn(scene, stuff.metal(0xcfd3d0, 0.18), "whistle", pin);
    let parts = [cord, pea].map(|node| things::unshadowed(scene, node));
    let mut effects: Vec<Effect> = parts
        .iter()
        .map(|node| {
            let swing = EffectKind::Swing {
                node: *node,
                base: Quat::IDENTITY,
                axis: Vec3::X,
                angle: 0.5,
                swings: 5.0,
            };
            Effect::new(Trigger::Used(toy), 5.0, swing)
        })
        .collect();
    effects.push(Effect::new(
        Trigger::Used(toy),
        AWAKE,
        EffectKind::Move {
            node: cues.whistle,
            from: Vec3::ZERO,
            to: Vec3::X,
        },
    ));
    let toy = Toy {
        name: "whistle",
        verb: "Blow",
        focus: pin.position + drop * 0.8,
        radius: 0.17,
        parts: parts.to_vec(),
        states: 1,
        start: 0,
        wheel: None,
    };
    (toy, effects)
}

/// Seconds the lamps stay awake after the whistle.
pub(super) const AWAKE: f32 = 7.0;
