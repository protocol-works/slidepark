//! The loose things of the loft. Each is modelled once, and hung in the scene twice: as big as it
//! is, and again outside, twenty times as big.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::core::Vertex;
use relic::glam::EulerRot;
use relic::prelude::*;

use super::ground;
use super::scale::TIMES;
use super::state::Stage;
use crate::interact::film::Thing;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::Stuff;

/// The things, by index.
pub const BALL: usize = 0;
pub const WHEEL: usize = 4;
pub const REEL: usize = 5;
pub const CAN: usize = 6;
pub const JUG: usize = 7;
pub const GLOBE: usize = 8;
pub const COUNT: usize = 11;

/// Radius of the beach balls, and of the wheel and the reel.
pub const BALL_R: f32 = 0.13;
pub const WHEEL_R: f32 = 0.28;

/// What the model's rules have to know of a thing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    /// How far its skin is from its middle, as it lies.
    pub radius: f32,
    /// Whether it rolls.
    pub round: bool,
    /// How far its colour reaches.
    pub glow: f32,
}

const fn size(radius: f32, round: bool, glow: f32) -> Size {
    Size {
        radius,
        round,
        glow,
    }
}

/// By item.
pub const SIZES: [Size; COUNT] = [
    size(BALL_R, true, 0.62),
    size(BALL_R, true, 0.62),
    size(BALL_R, true, 0.62),
    size(BALL_R, true, 0.62),
    size(0.06, false, 0.9),
    size(0.05, false, 0.9),
    size(0.105, false, 0.9),
    size(0.125, false, 0.7),
    size(0.09, false, 0.6),
    size(0.05, false, 0.5),
    size(0.13, false, 0.8),
];

/// The rack for the balls on the left wall: the middles of its rings.
pub const RINGS: [Vec3; 3] = [
    Vec3::new(-3.72, 1.10, 1.15),
    Vec3::new(-3.72, 1.10, 1.60),
    Vec3::new(-3.72, 1.10, 2.05),
];

/// The bench under the right eaves, where the jug and the globe stand: its middle and its size.
pub const BENCH: (Vec3, Vec3) = (Vec3::new(3.75, 0.42, 2.05), Vec3::new(0.62, 0.84, 1.5));

/// Where each of them starts.
pub fn homes() -> [Pose3; COUNT] {
    let at = |x: f32, y: f32, z: f32, yaw: f32| {
        Pose3::new(Vec3::new(x, y, z), Quat::from_rotation_y(yaw))
    };
    let bench = BENCH.0.y + BENCH.1.y * 0.5;
    let lean = Vec2::new(-1.40, 0.40);
    // Just inside the open panes, where the wheel hangs in the air.
    let window = Pose3::new(
        Vec3::new(0.10, 1.15, -2.30),
        Quat::from_rotation_y(0.5),
    );
    [
        at(-2.45, BALL_R, 1.75, 0.4),
        Pose3::new(RINGS[1] + Vec3::Y * 0.05, Quat::from_rotation_x(0.5)),
        Pose3::new(RINGS[2] + Vec3::Y * 0.05, Quat::from_rotation_z(0.8)),
        Pose3::new(
            ground::on(lean) + Vec3::Y * (BALL_R + 0.002),
            Quat::from_euler(EulerRot::XYZ, 0.7, 0.3, 1.2),
        ),
        window,
        window,
        Pose3::new(Vec3::new(0.82, 1.055, -2.765), Quat::IDENTITY),
        at(3.72, bench + 0.125, 1.62, 0.6),
        at(3.70, bench + 0.085, 2.25, 0.0),
        at(-0.3, 0.05, 2.9, 0.9),
        at(2.6, 0.13, 2.75, 0.2),
    ]
}

/// What the film knows of them.
pub fn things() -> Vec<Thing> {
    let glow = |i: usize| SIZES[i].glow;
    vec![
        Thing::today(glow(0)),
        Thing::prop(glow(1)),
        Thing::prop(glow(2)),
        Thing::prop(glow(3)),
        Thing::prop(glow(4)).waiting(),
        Thing::prop(glow(5)).waiting(),
        Thing::prop(glow(6)).waiting(),
        Thing::prop(glow(7)),
        Thing::prop(glow(8)),
        Thing::today(glow(9)),
        Thing::today(glow(10)),
    ]
}

/// The nodes of one thing: what the game moves, what turns in it, and the same outside.
#[derive(Clone, Copy, Debug)]
pub struct Pair {
    /// The group the game moves.
    pub near: NodeId,
    spin: NodeId,
    /// The giant.
    pub far: NodeId,
}

impl Pair {
    /// Draws item `index` of `stage`, and its twin outside.
    pub fn draw(&self, scene: &mut Scene, stage: &Stage, index: usize) {
        let (pose, there) = stage.items[index];
        if let Some(spin) = scene.transform_mut(self.spin) {
            spin.rotation = stage.spins[index];
        }
        let far = super::scale::outside(pose.position);
        let shown = there
            && stage.film
            && far.length() < 150.0
            && super::scale::has_twin(pose.position, SIZES[index].radius);
        scene.set_visible(self.far, shown);
        if let Some(giant) = scene.transform_mut(self.far) {
            giant.position = far;
            giant.rotation = pose.rotation * stage.spins[index];
        }
    }
}

type Made = Vec<(Parts, StandardMaterial)>;

/// Hangs `made` in the scene at both sizes.
fn hang(scene: &mut Scene, name: &str, made: Made, home: Pose3) -> Pair {
    let pose = |p: Pose3| Transform {
        position: p.position,
        rotation: p.rotation,
        ..Transform::IDENTITY
    };
    let near = scene.add_group(name, pose(home));
    let spin = scene.add_group_to(near, "spin", Transform::IDENTITY);
    let far = scene.add_group(
        "twin",
        Transform::IDENTITY
            .with_uniform_scale(TIMES)
            .with_visible(false),
    );
    for (index, (parts, material)) in made.into_iter().enumerate() {
        let geometry = Geometry::custom(parts.mesh());
        for group in [spin, far] {
            let mesh = Mesh::new(geometry.clone(), material)
                .with_name(name)
                .with_cast_shadow(index == 0);
            scene.add_mesh_to(group, mesh);
        }
    }
    Pair { near, spin, far }
}

/// One slice of a ball, seen from outside.
fn gore(radius: f32, from: f32, to: f32) -> MeshData {
    const UP: u16 = 20;
    const ROUND: u16 = 7;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=UP {
        let polar = f32::from(j) / f32::from(UP) * PI;
        for i in 0..=ROUND {
            let k = f32::from(i) / f32::from(ROUND);
            let a = from + (to - from) * k;
            let n = Vec3::new(polar.sin() * a.cos(), polar.cos(), polar.sin() * a.sin());
            let seam = ((k - 0.5).abs() * 2.0).powi(8);
            let r = radius * (1.0 - 0.012 * seam * polar.sin());
            (mesh.vertices).push(Vertex::new(
                (n * r).to_array(),
                n.to_array(),
                [a * r, polar * r],
            ));
        }
    }
    let across = ROUND + 1;
    for j in 0..UP {
        for i in 0..ROUND {
            let a = j * across + i;
            let (b, c, d) = (a + 1, a + across, a + across + 1);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    mesh
}

/// A beach ball in white and two colours.
fn ball(stuff: &Stuff, colours: [u32; 2]) -> Made {
    let mut panels = [Parts::new(), Parts::new(), Parts::new()];
    for k in 0..6 {
        let (a, b) = (k as f32 / 6.0 * TAU, (k + 1) as f32 / 6.0 * TAU);
        let which = [0, 1, 0, 2, 0, 1][k];
        panels[which].add(&gore(BALL_R, a, b), Mat4::IDENTITY);
        if which != 0 {
            panels[0].add(&gore(BALL_R * 0.97, a, b), Mat4::IDENTITY);
        }
    }
    for pole in [1.0, -1.0] {
        let cap = [(0.0, 0.0), (0.022, 0.0), (0.019, 0.0018), (0.0, 0.0026)];
        let up = Quat::from_rotation_arc(Vec3::Y, Vec3::Y * pole);
        panels[0].turned(&cap, 24, Vec3::Y * (pole * (BALL_R - 0.0012)), up);
    }
    let [white, one, two] = panels;
    vec![
        (white, stuff.plastic(0xe9e4d6)),
        (one, stuff.plastic(colours[0])),
        (two, stuff.plastic(colours[1])),
    ]
}

/// How many spokes the wheel has, and the reel.
pub const SPOKES: usize = 6;

/// A cartwheel on edge, its axle along `Z`.
fn wheel(stuff: &Stuff) -> Made {
    let (r, deep) = (WHEEL_R, 0.034);
    let mut wood = Parts::new();
    let lie = Quat::from_rotation_x(FRAC_PI_2);
    let rim = [
        (r - 0.045, -deep * 0.5),
        (r - 0.006, -deep * 0.5),
        (r - 0.006, deep * 0.5),
        (r - 0.045, deep * 0.5),
        (r - 0.045, -deep * 0.5),
    ];
    wood.turned(&rim, 48, Vec3::ZERO, lie);
    let hub = [
        (0.001, -0.052),
        (0.026, -0.052),
        (0.036, -0.030),
        (0.045, 0.0),
        (0.036, 0.030),
        (0.026, 0.052),
        (0.001, 0.052),
    ];
    wood.turned(&hub, 24, Vec3::ZERO, lie);
    for k in 0..SPOKES {
        let out = Quat::from_rotation_z(k as f32 / SPOKES as f32 * TAU) * Vec3::Y;
        wood.cone(out * 0.03, out * (r - 0.04), 0.015, 0.0115, 10);
    }
    let mut iron = Parts::new();
    let tyre = [
        (r - 0.007, -deep * 0.5 - 0.001),
        (r, -deep * 0.5 - 0.001),
        (r, deep * 0.5 + 0.001),
        (r - 0.007, deep * 0.5 + 0.001),
    ];
    iron.turned(&tyre, 48, Vec3::ZERO, lie);
    for z in [-0.034, 0.034] {
        iron.ring(Vec3::Z * z, Vec3::Z, 0.035, 0.004);
    }
    vec![
        (wood, stuff.timber(0x9a7448)),
        (iron, stuff.metal(0x4c4a47, 0.5)),
    ]
}

/// A reel of film as big as the wheel, with the same spokes.
fn reel(stuff: &Stuff, r: f32) -> Made {
    let lie = Quat::from_rotation_x(FRAC_PI_2);
    let s = r / WHEEL_R;
    let mut tin = Parts::new();
    for z in [-0.019 * s, 0.019 * s] {
        tin.ring(Vec3::Z * z, Vec3::Z, r - 0.004 * s, 0.004 * s);
        let band = [
            (r - 0.045 * s, z - 0.0012 * s),
            (r - 0.004 * s, z - 0.0012 * s),
            (r - 0.004 * s, z + 0.0012 * s),
            (r - 0.045 * s, z + 0.0012 * s),
            (r - 0.045 * s, z - 0.0012 * s),
        ];
        tin.turned(&band, 48, Vec3::ZERO, lie);
        for k in 0..SPOKES {
            let turn = Quat::from_rotation_z(k as f32 / SPOKES as f32 * TAU);
            tin.block(
                Vec3::new(0.034, r / s - 0.06, 0.0026) * s,
                0.0008 * s,
                turn * (Vec3::Y * (r * 0.53)) + Vec3::Z * z,
                turn,
            );
        }
    }
    let hub = [
        (0.010 * s, -0.024 * s),
        (0.045 * s, -0.024 * s),
        (0.045 * s, 0.024 * s),
        (0.010 * s, 0.024 * s),
        (0.010 * s, -0.024 * s),
    ];
    tin.turned(&hub, 28, Vec3::ZERO, lie);
    let mut film = Parts::new();
    let wound = [
        (0.045 * s, -0.016 * s),
        (r * 0.80, -0.016 * s),
        (r * 0.80, 0.016 * s),
        (0.045 * s, 0.016 * s),
    ];
    film.turned(&wound, 48, Vec3::ZERO, lie);
    vec![
        (tin, stuff.metal(0xd9c48a, 0.24)),
        (film, plain(0x1c1512, 0.25, 0.0).with_clearcoat(0.6, 0.15)),
    ]
}

/// The tiny reel and the tiny wheel, for the cinema, `r` across from the middle.
pub fn tiny(stuff: &Stuff, r: f32) -> [Made; 2] {
    // They are made at full size: their edges are too fine to be made small.
    [reel(stuff, WHEEL_R), wheel(stuff)].map(|mut made| {
        for (parts, _) in &mut made {
            let own = std::mem::take(parts).mesh();
            parts.add(&own, Mat4::from_scale(Vec3::splat(r / WHEEL_R)));
        }
        made
    })
}

/// A tin of paint with its handle up and a drop on its rim.
fn can(stuff: &Stuff) -> Made {
    let (r, h) = (0.082, 0.1);
    let mut tin = Parts::new();
    tin.turned(
        &[
            (0.001, -h),
            (r, -h),
            (r + 0.002, -h + 0.004),
            (r, -h + 0.008),
            (r, h - 0.012),
            (r + 0.003, h - 0.008),
            (r + 0.003, h),
            (r - 0.012, h),
            (r - 0.012, h - 0.008),
            (r - 0.006, h - 0.02),
        ],
        36,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let handle: Vec<Vec3> = (0..=14)
        .map(|i| {
            let a = i as f32 / 14.0 * PI;
            Vec3::new(0.088 * a.cos(), h - 0.024 + 0.095 * a.sin(), 0.0)
        })
        .collect();
    tin.bent(&handle, 0.003, 8);
    let mut paint = Parts::new();
    paint.turned(
        &[(r - 0.007, h - 0.013), (0.001, h - 0.013)],
        36,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    // It has run over the rim, in every colour there is.
    let mut runs = [Parts::new(), Parts::new(), Parts::new()];
    for k in 0..15 {
        let a = 0.35 + k as f32 / 15.0 * TAU;
        let long = 0.02 + 0.075 * ((k * 7 % 5) as f32 / 5.0);
        let out = Vec3::new(a.cos(), 0.0, a.sin()) * (r + 0.0035);
        let run = &mut runs[k % 3];
        run.egg(
            Vec3::new(0.011, 0.005, 0.011),
            out * 0.95 + Vec3::Y * h,
            Quat::IDENTITY,
        );
        run.cone(
            out + Vec3::Y * h,
            out + Vec3::Y * (h - long),
            0.0065,
            0.0045,
            8,
        );
        run.egg(
            Vec3::new(0.006, 0.009, 0.006),
            out + Vec3::Y * (h - long),
            Quat::IDENTITY,
        );
    }
    let [red, blue, green] = runs;
    let gloss = |hex: u32| plain(hex, 0.18, 0.0).with_clearcoat(0.9, 0.08);
    vec![
        (tin, stuff.metal(0xb9bab4, 0.34).with_double_sided(true)),
        (paint, gloss(0xf0a51c)),
        (red, gloss(0xd23a22)),
        (blue, gloss(0x1f86a8)),
        (green, gloss(0xf2b52a)),
    ]
}

/// An enamel jug.
fn jug(stuff: &Stuff) -> Made {
    let mut body = Parts::new();
    body.turned(
        &[
            (0.001, -0.12),
            (0.058, -0.12),
            (0.066, -0.112),
            (0.078, -0.06),
            (0.076, -0.01),
            (0.056, 0.05),
            (0.048, 0.085),
            (0.056, 0.115),
            (0.059, 0.12),
            (0.053, 0.116),
            (0.044, 0.085),
            (0.05, 0.05),
            (0.07, -0.01),
            (0.06, -0.11),
            (0.001, -0.112),
        ],
        40,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    body.sheet(6, 6, |u, v| {
        // The lip that it pours over.
        let a = (u - 0.5) * 1.3;
        let r = 0.052 + v * 0.036 * (1.0 - (2.0 * u - 1.0).powi(2));
        let y = 0.092 + v * 0.032;
        (Vec3::new(r * a.sin(), y, r * a.cos()), [u * 0.05, v * 0.03])
    });
    let mut dark = Parts::new();
    dark.ring(Vec3::Y * 0.119, Vec3::Y, 0.0575, 0.0032);
    dark.bent(
        &[
            Vec3::new(0.0, 0.10, -0.052),
            Vec3::new(0.0, 0.115, -0.095),
            Vec3::new(0.0, 0.05, -0.125),
            Vec3::new(0.0, -0.03, -0.112),
            Vec3::new(0.0, -0.055, -0.076),
        ],
        0.0075,
        10,
    );
    vec![
        (body, stuff.paint(0xe6e2d6).with_double_sided(true)),
        (dark, stuff.paint(0x27437a)),
    ]
}

/// A globe with the observatory in it. The flakes in it are the room's to draw.
fn globe(stuff: &Stuff) -> Made {
    let foot = -0.085;
    let mut base = Parts::new();
    base.turned(
        &[
            (0.001, foot),
            (0.062, foot),
            (0.064, foot + 0.006),
            (0.055, foot + 0.018),
            (0.057, foot + 0.026),
            (0.046, foot + 0.034),
            (0.001, foot + 0.036),
        ],
        40,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let mut hill = Parts::new();
    hill.egg(
        Vec3::new(0.044, 0.017, 0.044),
        Vec3::Y * -0.042,
        Quat::IDENTITY,
    );
    hill.turned(
        &[
            (0.018, -0.028),
            (0.018, -0.006),
            (0.0195, -0.005),
            (0.0195, -0.003),
        ],
        24,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let mut dome = Parts::new();
    dome.egg(
        Vec3::new(0.0175, 0.0185, 0.0175),
        Vec3::Y * -0.003,
        Quat::IDENTITY,
    );
    let mut glass = Parts::new();
    glass.egg(Vec3::splat(0.062), Vec3::Y * 0.004, Quat::IDENTITY);
    vec![
        (base, stuff.timber(0x5b3420)),
        (hill, stuff.matt(0xe4e2dc)),
        (dome, stuff.paint(0x3f8f7c)),
        (
            glass,
            plain(0xffffff, 0.04, 0.0)
                .transparent(0.13)
                .with_clearcoat(1.0, 0.03),
        ),
    ]
}

/// Models everything and hangs it up.
pub fn build(scene: &mut Scene, stuff: &Stuff) -> (Vec<Item>, Vec<Pair>) {
    let homes = homes();
    let mut items = Vec::with_capacity(COUNT);
    let mut pairs = Vec::with_capacity(COUNT);
    let mut add = |scene: &mut Scene,
                   name: &'static str,
                   made: Made,
                   half: Vec3,
                   mass: f32,
                   nature: Nature,
                   hold: Quat| {
        let pair = hang(scene, name, made, homes[items.len()]);
        items.push(Item {
            name,
            parts: vec![pair.near],
            half,
            home: homes[items.len()],
            mass,
            hold,
            nature,
        });
        pairs.push(pair);
    };
    let level = Quat::IDENTITY;
    let light = Nature::BALL;
    for colours in [
        [0xc8321f, 0x1f6fa8],
        [0xc8321f, 0xd8a530],
        [0x2f8f5a, 0xd8a530],
        [0xc8321f, 0xc8321f],
    ] {
        add(
            scene,
            "beach ball",
            ball(stuff, colours),
            Vec3::splat(BALL_R),
            0.2,
            light,
            level,
        );
    }
    let edge = Vec3::new(WHEEL_R, WHEEL_R, 0.052);
    let shown = Quat::from_rotation_y(-0.35);
    let slow = Nature::PLAIN.with_bounce(0.2);
    add(scene, "cartwheel", wheel(stuff), edge, 6.0, slow, shown);
    add(scene, "reel", reel(stuff, WHEEL_R), edge, 2.5, slow, shown);
    let keel = Nature::PLAIN.with_bounce(0.15).with_keel();
    add(
        scene,
        "can of colour",
        can(stuff),
        Vec3::new(0.085, 0.1, 0.085),
        1.6,
        keel,
        level,
    );
    add(
        scene,
        "jug",
        jug(stuff),
        Vec3::new(0.08, 0.12, 0.09),
        1.1,
        keel,
        Quat::from_rotation_y(0.7),
    );
    add(
        scene,
        "snow globe",
        globe(stuff),
        Vec3::new(0.062, 0.0855, 0.062),
        0.9,
        keel,
        level,
    );
    let duck = duck(stuff);
    let bobs = Nature::PLAIN
        .with_bounce(0.45)
        .with_density(0.22)
        .with_keel()
        .kicked();
    add(
        scene,
        "rubber duck",
        duck,
        Vec3::new(0.037, 0.045, 0.055),
        0.08,
        bobs,
        level,
    );
    add(
        scene,
        "bucket",
        bucket(stuff),
        Vec3::new(0.142, 0.13, 0.142),
        1.3,
        keel,
        level,
    );
    (items, pairs)
}

/// A rubber duck.
fn duck(stuff: &Stuff) -> Made {
    let tilt = Quat::from_rotation_x;
    let mut body = Parts::new();
    body.egg(
        Vec3::new(0.036, 0.029, 0.05),
        Vec3::new(0.0, -0.014, 0.0),
        Quat::IDENTITY,
    )
    .egg(
        Vec3::splat(0.025),
        Vec3::new(0.0, 0.034, 0.024),
        Quat::IDENTITY,
    )
    .egg(
        Vec3::new(0.024, 0.02, 0.026),
        Vec3::new(0.0, 0.004, -0.04),
        tilt(-0.7),
    )
    .egg(
        Vec3::splat(0.0172),
        Vec3::new(0.0, 0.012, 0.02),
        Quat::IDENTITY,
    );
    for side in [-1.0, 1.0] {
        body.egg(
            Vec3::new(0.008, 0.016, 0.03),
            Vec3::new(side * 0.032, -0.004, -0.008),
            Quat::from_rotation_y(side * 0.2) * tilt(0.25),
        );
    }
    let mut beak = Parts::new();
    beak.egg(
        Vec3::new(0.012, 0.0042, 0.014),
        Vec3::new(0.0, 0.031, 0.05),
        tilt(0.12),
    )
    .egg(
        Vec3::new(0.0105, 0.0034, 0.011),
        Vec3::new(0.0, 0.026, 0.048),
        tilt(0.3),
    );
    let mut eyes = Parts::new();
    for side in [-1.0, 1.0] {
        let at = Vec3::new(side * 0.0125, 0.042, 0.0445);
        eyes.egg(
            Vec3::new(0.0042, 0.0055, 0.003),
            at,
            Quat::from_rotation_y(side * 0.45),
        );
    }
    vec![
        (body, stuff.plastic(0xe6b21c)),
        (beak, stuff.plastic(0xd4602a)),
        (eyes, plain(0x14110f, 0.15, 0.0)),
    ]
}

/// A galvanised bucket.
fn bucket(stuff: &Stuff) -> Made {
    let h = 0.13;
    let mut pail = Parts::new();
    pail.turned(
        &[
            (0.001, -h + 0.012),
            (0.098, -h + 0.012),
            (0.1, -h),
            (0.104, -h),
            (0.117, -0.03),
            (0.1195, -0.023),
            (0.117, -0.016),
            (0.139, h - 0.006),
            (0.144, h - 0.002),
            (0.138, h + 0.002),
            (0.1, -h + 0.016),
            (0.001, -h + 0.016),
        ],
        36,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let swing: Vec<Vec3> = (0..=14)
        .map(|i| {
            let a = i as f32 / 14.0 * PI;
            Vec3::new(0.146 * a.cos(), h - 0.02 - 0.03 * a.sin(), 0.15 * a.sin())
        })
        .collect();
    pail.bent(&swing, 0.0035, 8);
    vec![(pail, stuff.metal(0xa3a7a6, 0.5).with_double_sided(true))]
}
