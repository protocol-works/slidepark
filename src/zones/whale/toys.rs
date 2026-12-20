//! Loose things to pick up and throw, and the things to push, spin and hit.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::air::{Clocks, Shared};
use super::hooter::{self, HOOTER};
use super::kit::{self, Eased, sheet, smooth};
use super::mixer::{MIXER, SPIN};
use super::puzzle::Props;
use super::site::{Site, TABLE};
use super::{Mats, deck, ladder, passage, tins, tools};
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Item, Mark, Nature, Pose3, Toy, Trigger};
use crate::interact::things;

/// How long the whale takes to answer the hooter, in seconds.
pub const ANSWER: f32 = 7.0;

/// What the whale comes for: the hooter, and the ladder that falls against it.
pub const CALLS: [Trigger; 2] = [Trigger::Struck(0), LEANS];
const LEANS: Trigger = Trigger::Toy { toy: 2, state: 1 };

/// The loose things after the lengths of pipe.
pub fn items(scene: &mut Scene, props: &Props) -> Vec<Item> {
    let Props {
        mats, stuff, foam, ..
    } = props;
    let yaw = Quat::from_rotation_y;
    let at = |x: f32, y: f32, z: f32, turn: f32| Pose3::new(Vec3::new(x, y, z), yaw(turn));
    let mut out = vec![
        hat(
            scene,
            stuff.plastic(0xe0aa1c),
            at(TABLE.x - 0.74, TABLE.y + 0.074, TABLE.z + 0.26, 0.7),
        ),
        hat(
            scene,
            stuff.plastic(0xe6e3da),
            at(3.1, 0.72 + 0.074, 10.75, -2.2),
        ),
    ];
    for (p, turn) in [
        (Vec3::new(-1.75, 0.15, 8.2), 0.2),
        (Vec3::new(-1.70, 0.45, 8.24), 0.45),
        (Vec3::new(-0.85, 0.15, 7.5), -0.6),
    ] {
        out.push(block(scene, *foam, Pose3::new(p, yaw(turn))));
    }
    for (p, long, turn) in [
        (Vec3::new(8.9, 0.03, 9.0), 0.52, 0.8),
        (Vec3::new(3.55, 0.03, 7.6), 0.38, -0.5),
    ] {
        out.push(offcut(scene, mats, long, Pose3::new(p, yaw(turn))));
    }
    let mut pail = things::bucket(scene, stuff, Pose3::new(Vec3::ZERO, yaw(0.4)));
    pail.home.position = Vec3::new(MIXER.x - 0.95, pail.half.y, MIXER.z - 0.75);
    place(scene, &pail);
    out.push(pail);
    let (middle, over) = passage::crossing();
    let by = middle - over * 2.75 + over.cross(Vec3::Y) * 1.5;
    out.push(cone(scene, props, Pose3::new(by.with_y(0.24), yaw(0.3))));
    // Two that are more air than ball: thrown, they sail up to the others.
    for (p, colours) in [
        (Vec3::new(-2.4, 0.2, 6.3), [0x2c6f9e, 0xc9402f]),
        (Vec3::new(-11.3, deck::TOP + 0.2, 4.6), [0xdba42a, 0x2c6f9e]),
    ] {
        let mut ball = things::beach_ball(
            scene,
            stuff,
            colours,
            Pose3::new(p, Quat::from_rotation_z(0.6)),
        );
        ball.nature = Nature::BALL.with_gravity(0.10).with_bounce(0.82);
        out.push(ball);
    }
    out.extend(tools::items(scene, stuff));
    out.extend(tins::items(scene, props.tins));
    out.push(things::chair(
        scene,
        stuff,
        0xc8602e,
        at(-12.3, deck::TOP + 0.4, 3.1, FRAC_PI_2 - 0.2),
    ));
    for item in &out {
        // A ball is all of its panels and a chair both its halves; of the rest the first part is
        // nearly all there is.
        if !matches!(item.name, "beach ball" | "chair" | "brush") {
            kit::shadowless(scene, item.parts.get(1..).unwrap_or_default());
        }
    }
    out
}

/// Puts the meshes of `item` where its home is.
fn place(scene: &mut Scene, item: &Item) {
    for part in &item.parts {
        if let Some(t) = scene.transform_mut(*part) {
            t.position = item.home.position;
            t.rotation = item.home.rotation;
        }
    }
}

/// A builder's hard hat with its harness.
fn hat(scene: &mut Scene, shell_look: StandardMaterial, home: Pose3) -> Item {
    // About its middle: the rim is at -0.074.
    let dome = |thick: f32| {
        move |u: f32, v: f32| {
            let a = u * TAU;
            let (s, c) = a.sin_cos();
            let side = Vec3::new(c * 0.112, 0.0, s * 0.140);
            // Up from the rim to the crown, the brim turned out along the first part.
            let k = ((v - 0.22) / 0.78).max(0.0);
            let rise = (k * FRAC_PI_2).sin();
            let draw = (k * FRAC_PI_2).cos().max(0.0).powf(0.82);
            let peak = 0.012 + 0.030 * smooth(0.55, 1.0, s) + 0.006 * smooth(0.6, 1.0, -s);
            let brim = peak * (1.0 - v / 0.22).clamp(0.0, 1.0);
            let mut p = side * draw + side.normalize_or_zero() * (brim * (draw > 0.0) as u8 as f32);
            p.y = -0.074 + 0.145 * rise - 0.006 * (brim / peak.max(1e-4)) * smooth(0.5, 1.0, s);
            // Three ribs over the crown, from front to back.
            let rib = |x: f32| (-((p.x - x) / 0.0062).powi(2)).exp();
            p.y += 0.0045
                * (rib(0.0) + 0.7 * rib(0.034) + 0.7 * rib(-0.034))
                * smooth(0.45, 0.75, rise);
            (p - Vec3::new(c, 0.35, s) * thick, [u * 0.8, v * 0.2])
        }
    };
    let mut shell = Parts::new();
    shell.add(
        &super::shell::towards(sheet(56, 22, dome(0.0)), Vec3::Y),
        Mat4::IDENTITY,
    );
    let mut lining = Parts::new();
    lining.add(
        &super::shell::towards(sheet(36, 14, dome(0.0032)), Vec3::NEG_Y),
        Mat4::IDENTITY,
    );
    // The band round the head, the straps that carry it, the knob at the back.
    let band: Vec<Vec3> = (0..=28)
        .map(|k| {
            let a = k as f32 / 28.0 * TAU;
            Vec3::new(a.cos() * 0.090, -0.052, a.sin() * 0.112)
        })
        .collect();
    lining.strap(&band, Vec3::Y, 0.028, 0.0022);
    for a in [0.6_f32, 2.2, 3.8, 5.4] {
        let p = |r: f32, y: f32| Vec3::new(a.cos() * 0.098 * r, y, a.sin() * 0.122 * r);
        lining.strap(
            &[
                p(1.02, -0.045),
                p(0.82, 0.012),
                p(0.42, 0.036),
                p(0.04, 0.042),
            ],
            Vec3::new(-a.sin(), 0.0, a.cos()),
            0.016,
            0.0018,
        );
    }
    lining.rod(
        Vec3::new(0.0, -0.052, -0.112),
        Vec3::new(0.0, -0.052, -0.130),
        0.014,
        14,
    );
    let inside = StandardMaterial {
        roughness: 0.8,
        clearcoat: 0.0,
        ..shell_look
    };
    let parts = vec![
        shell.spawn(scene, shell_look, "hat-shell", home),
        lining.spawn(scene, inside, "hat-inside", home),
    ];
    Item {
        name: "hard hat",
        parts,
        half: Vec3::new(0.115, 0.074, 0.145),
        home,
        mass: 0.4,
        hold: Quat::from_rotation_y(0.3),
        nature: Nature::PLAIN.with_bounce(0.42).with_density(0.3),
    }
}

/// A moulded end of the whale's packing: a tray with a thick wall on three sides, ribs on its
/// outside and a step inside where something sat.
fn block(scene: &mut Scene, foam: StandardMaterial, home: Pose3) -> Item {
    let size = Vec3::new(0.62, 0.30, 0.42);
    let mut mesh = Parts::new();
    let mut put = |size: Vec3, at: Vec3| {
        mesh.eased(size, 0.014, at, Quat::IDENTITY);
    };
    put(Vec3::new(0.60, 0.10, 0.40), Vec3::new(0.0, -0.100, 0.0));
    for side in [-1.0_f32, 1.0] {
        put(
            Vec3::new(0.11, 0.30, 0.40),
            Vec3::new(side * 0.245, 0.0, 0.0),
        );
        put(
            Vec3::new(0.07, 0.07, 0.36),
            Vec3::new(side * 0.160, -0.025, 0.0),
        );
        for z in [-0.12_f32, 0.0, 0.12] {
            put(
                Vec3::new(0.04, 0.26, 0.055),
                Vec3::new(side * 0.290, 0.0, z),
            );
        }
    }
    put(Vec3::new(0.42, 0.24, 0.10), Vec3::new(0.0, -0.030, -0.150));
    for x in [-0.12_f32, 0.0, 0.12] {
        put(Vec3::new(0.055, 0.20, 0.04), Vec3::new(x, -0.040, -0.190));
    }
    Item {
        name: "foam block",
        parts: vec![mesh.spawn(scene, foam, "foam-block", home)],
        half: size * 0.5,
        home,
        mass: 0.35,
        hold: Quat::from_rotation_y(0.2),
        nature: Nature::PLAIN
            .with_bounce(0.30)
            .with_density(0.06)
            .with_gravity(0.75)
            .kicked(),
    }
}

/// An end sawn off a scaffold board.
fn offcut(scene: &mut Scene, mats: &Mats, long: f32, home: Pose3) -> Item {
    let mut mesh = Parts::new();
    mesh.eased(
        Vec3::new(long, 0.038, 0.225),
        0.004,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let mut hoop = Parts::new();
    hoop.cuboid(
        Vec3::new(0.028, 0.041, 0.228),
        Vec3::X * (long * 0.5 - 0.05),
        Quat::IDENTITY,
    );
    for x in [0.06_f32, -0.07] {
        hoop.rod(
            Vec3::new(long * 0.5 - 0.05, 0.02, x),
            Vec3::new(long * 0.5 - 0.05, 0.0225, x),
            0.006,
            8,
        );
    }
    Item {
        name: "offcut",
        parts: vec![
            mesh.spawn(scene, mats.plank, "offcut", home),
            hoop.spawn(scene, mats.galv, "offcut-iron", home),
        ],
        half: Vec3::new(long * 0.5, 0.021, 0.113),
        home,
        mass: 1.6,
        hold: Quat::from_rotation_y(0.4),
        nature: Nature::PLAIN.with_bounce(0.20).with_density(0.5),
    }
}

/// A traffic cone.
fn cone(scene: &mut Scene, props: &Props, home: Pose3) -> Item {
    let stuff = &props.stuff;
    let mut body = Parts::new();
    body.add(
        &kit::lathe(
            &[
                (0.128, -0.212),
                (0.122, -0.200),
                (0.034, 0.225),
                (0.027, 0.238),
                (0.019, 0.238),
                (0.024, 0.226),
                (0.112, -0.205),
            ],
            40,
        ),
        Mat4::IDENTITY,
    );
    let mut foot = Parts::new();
    foot.eased(
        Vec3::new(0.36, 0.026, 0.36),
        0.010,
        Vec3::Y * -0.226,
        Quat::IDENTITY,
    );
    let mut band = Parts::new();
    let r = |y: f32| 0.122 - 0.088 * (y + 0.200) / 0.425 + 0.0012;
    for (a, b) in [(-0.06_f32, 0.03_f32), (0.10, 0.15)] {
        band.add(&kit::lathe(&[(r(a), a), (r(b), b)], 40), Mat4::IDENTITY);
    }
    Item {
        name: "cone",
        parts: vec![
            body.spawn(scene, stuff.plastic(0xd9531e), "cone-body", home),
            foot.spawn(scene, stuff.matt(0x2a2522), "cone-foot", home),
            band.spawn(scene, stuff.plastic(0xe8e6de), "cone-bands", home),
        ],
        half: Vec3::new(0.18, 0.239, 0.18),
        home,
        mass: 1.1,
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN.with_bounce(0.28).with_density(0.6),
    }
}

/// The lamp, the mixer and the hooter with everything they set off.
pub fn toys(scene: &mut Scene, site: &Site, loose: &Shared) -> (Vec<Toy>, Vec<Mark>, Vec<Effect>) {
    let mut effects = Vec::new();
    let toys = vec![
        Toy {
            name: "lamp",
            verb: "Push",
            focus: super::site::bulb(),
            radius: 0.24,
            parts: site.lamp_parts.clone(),
            states: 1,
            start: 0,
            wheel: None,
        },
        Toy {
            name: "mixer",
            verb: "Spin",
            focus: site.drum.at,
            radius: 0.46,
            parts: site.drum.nodes.clone(),
            states: 1,
            start: 0,
            wheel: None,
        },
        Toy {
            name: "ladder",
            verb: "Push",
            focus: ladder::focus(),
            radius: 0.34,
            parts: site.ladder.parts.clone(),
            states: 2,
            start: 0,
            wheel: None,
        },
    ];
    effects.push(Effect::new(
        Trigger::Used(0),
        14.0,
        EffectKind::Swing {
            node: site.lamp,
            base: Quat::IDENTITY,
            axis: Vec3::new(0.35, 0.0, 0.94).normalize(),
            angle: 0.62,
            swings: 8.0,
        },
    ));
    for node in &site.drum.nodes {
        let base = scene.world_matrix(*node).to_scale_rotation_translation().1;
        effects.push(Effect::new(
            Trigger::Used(1),
            SPIN.0,
            EffectKind::Turn {
                node: *node,
                base,
                axis: site.drum.axis,
                angle: SPIN.1 * TAU,
            },
        ));
    }

    // The hooter: the plate jumps, the beacon flashes, and the whale answers.
    let mut clock = |name: &str| scene.add_group(name, Transform::IDENTITY);
    let [hail, knock, stir] = ["hail", "knock", "stir"].map(&mut clock);
    let beacon = scene.world_matrix(site.beacon).w_axis.truncate();
    let flash = scene.add_point_light(PointLight::new(
        beacon + Vec3::new(0.0, 0.10, 0.45),
        0xff2a14,
        0.0,
        13.0,
    ));
    loose.borrow_mut().clocks = Some(Clocks {
        hail,
        knock,
        stir,
        beacon: site.beacon,
        flash,
    });
    let run = |trigger, seconds, node| {
        let (from, to) = (Vec3::ZERO, Vec3::Y);
        Effect::new(trigger, seconds, EffectKind::Move { node, from, to })
    };
    effects.push(run(Trigger::Used(1), SPIN.0, stir));
    // The ladder goes over against the hooter and sets it off, or is stood up again.
    effects.push(Effect::new(
        LEANS,
        ladder::FALLS,
        EffectKind::Turn {
            node: site.ladder.turns,
            base: Quat::IDENTITY,
            axis: Vec3::NEG_Z,
            angle: ladder::over(),
        },
    ));
    effects.push(run(LEANS, ANSWER, knock).after(ladder::FALLS * 0.9));
    effects.push(
        Effect::new(
            Trigger::Used(2),
            1.6,
            EffectKind::Swing {
                node: site.ladder.rattles,
                base: Quat::IDENTITY,
                axis: Vec3::Z,
                angle: 0.022,
                swings: 9.0,
            },
        )
        .after(ladder::FALLS * 0.9),
    );
    let marks = vec![Mark {
        name: "hooter",
        centre: HOOTER,
        radius: hooter::REACH,
        step: None,
        parts: vec![site.plate],
    }];
    effects.push(run(Trigger::Struck(0), ANSWER, hail));
    effects.push(Effect::new(
        Trigger::Struck(0),
        1.1,
        EffectKind::Swing {
            node: site.plate,
            base: Quat::IDENTITY,
            axis: Vec3::X,
            angle: 0.16,
            swings: 7.0,
        },
    ));
    (toys, marks, effects)
}
