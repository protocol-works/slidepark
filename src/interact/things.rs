//! Loose things any zone can have lying about: what people leave behind at a water park. Each
//! function models one, adds it to the scene and returns the [`Item`] for
//! [`Gameplay::items`](super::spec::Gameplay::items), with its real size and weight.
//!
//! Materials come from the caller's [`Stuff`], so everything has the zone's grain and dirt on it.

#![allow(
    dead_code,
    reason = "a toolkit for the zones' puzzle files; not every thing is in every zone"
)]

mod bottle;
mod hung;

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::core::{Vertex, sphere_mesh};
use relic::prelude::*;

use super::kit::{Parts, plain};
use super::spec::{Effect, EffectKind, Item, Mark, Nature, Pose3, Trigger};
use crate::assets::detail::{Grain, Surface};
use crate::zone::BuildCtx;

pub use self::bottle::bottle;
pub use hung::{bell, buntings};

/// The grain laid over every thing, so none is a flat colour up close.
#[derive(Clone, Copy, Debug)]
pub struct Stuff {
    grain: TextureId,
    wood: TextureId,
}

impl Stuff {
    /// Registers the shared grains with `scene`. Call it in the zone's `build` and move the
    /// result into its puzzle builder.
    pub fn new(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> Self {
        Self {
            grain: ctx.assets.grain(scene, Grain::Stone),
            wood: ctx.assets.grain(scene, Grain::Wood),
        }
    }

    /// Moulded or sprayed plastic that has been outdoors.
    pub fn plastic(&self, hex: u32) -> StandardMaterial {
        let grain = Surface::grain(Grain::Stone, 0.31, 0.2, 0.16);
        grain
            .fit(plain(hex, 0.42, 0.0), Some(self.grain))
            .with_clearcoat(0.25, 0.35)
    }

    /// Enamel or gloss paint on metal.
    pub fn paint(&self, hex: u32) -> StandardMaterial {
        let grain = Surface::grain(Grain::Stone, 0.23, 0.32, 0.3);
        grain
            .fit(plain(hex, 0.38, 0.05), Some(self.grain))
            .with_clearcoat(0.5, 0.25)
    }

    /// Bare metal: steel, brass, zinc by colour.
    pub fn metal(&self, hex: u32, roughness: f32) -> StandardMaterial {
        let grain = Surface::grain(Grain::Stone, 0.19, 0.42, 0.28);
        grain.fit(plain(hex, roughness, 0.85), Some(self.grain))
    }

    /// Rubber, rope, canvas: matt.
    pub fn matt(&self, hex: u32) -> StandardMaterial {
        let grain = Surface::grain(Grain::Stone, 0.12, 0.45, 0.5);
        grain.fit(plain(hex, 0.86, 0.0), Some(self.grain))
    }

    /// Planed timber with its grain along `u`.
    pub fn timber(&self, hex: u32) -> StandardMaterial {
        let grain = Surface::grain(Grain::Wood, 0.4, 0.75, 0.5);
        grain.fit(plain(hex, 0.72, 0.0), Some(self.wood))
    }
}

/// Takes a part out of the shadow passes: one that lies on a part which casts for both, or is too
/// thin to see the shadow of. A mirror draws every shadow again, so each caster costs up to eight
/// draws a frame.
pub fn unshadowed(scene: &mut Scene, node: NodeId) -> NodeId {
    if let Some(mesh) = scene.mesh_mut(node) {
        mesh.cast_shadow = false;
    }
    node
}

/// Takes a part too small to make out in a mirror out of the shadows and the reflections.
pub fn tiny(scene: &mut Scene, node: NodeId) -> NodeId {
    if let Some(mesh) = scene.mesh_mut(node) {
        mesh.cast_shadow = false;
        mesh.reflect_in_mirrors = false;
    }
    node
}

/// An item whose parts are already in the scene.
fn item(
    name: &'static str,
    parts: Vec<NodeId>,
    half: Vec3,
    home: Pose3,
    mass: f32,
    nature: Nature,
) -> Item {
    Item {
        name,
        parts,
        half,
        home,
        mass,
        hold: Quat::IDENTITY,
        nature,
    }
}

/// One slice of a ball of `radius` from longitude `from` to `to`, seen from outside.
fn gore(radius: f32, from: f32, to: f32) -> MeshData {
    const UP: u16 = 18;
    const ROUND: u16 = 6;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=UP {
        let polar = f32::from(j) / f32::from(UP) * PI;
        for i in 0..=ROUND {
            let k = f32::from(i) / f32::from(ROUND);
            let a = from + (to - from) * k;
            let n = Vec3::new(polar.sin() * a.cos(), polar.cos(), polar.sin() * a.sin());
            // The seams are drawn in a little, as they are between welded panels.
            let seam = (k - 0.5).abs() * 2.0;
            let r = radius * (1.0 - 0.012 * seam.powi(8) * polar.sin());
            mesh.vertices.push(Vertex::new(
                (n * r).to_array(),
                n.to_array(),
                [a * radius, polar * radius],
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

/// A beach ball, 40 cm across, in white and two colours.
pub fn beach_ball(scene: &mut Scene, stuff: &Stuff, colours: [u32; 2], home: Pose3) -> Item {
    let radius = 0.2;
    let mut panels = [Parts::new(), Parts::new(), Parts::new()];
    for k in 0..6 {
        let (a, b) = (k as f32 / 6.0 * TAU, (k + 1) as f32 / 6.0 * TAU);
        let which = [0, 1, 0, 2, 0, 1][k];
        panels[which].add(&gore(radius, a, b), Mat4::IDENTITY);
        if which != 0 {
            // White goes on under the colours, so it casts the whole ball's shadow.
            panels[0].add(&gore(radius * 0.97, a, b), Mat4::IDENTITY);
        }
    }
    for pole in [1.0, -1.0] {
        let cap = [(0.0, 0.0), (0.034, 0.0), (0.03, 0.0026), (0.0, 0.004)];
        let up = Quat::from_rotation_arc(Vec3::Y, Vec3::Y * pole);
        panels[0].turned(&cap, 24, Vec3::Y * (pole * (radius - 0.0018)), up);
    }
    // The valve, pushed in but never all the way.
    panels[0].turned(
        &[
            (0.0, 0.0),
            (0.008, 0.0),
            (0.008, 0.004),
            (0.005, 0.005),
            (0.005, 0.012),
            (0.0, 0.012),
        ],
        12,
        Vec3::new(0.0, radius - 0.001, 0.0),
        Quat::IDENTITY,
    );
    let [white, one, two] = panels;
    let white = white.spawn(scene, stuff.plastic(0xe9e4d6), "ball-white", home);
    let one = one.spawn(scene, stuff.plastic(colours[0]), "ball-one", home);
    let two = two.spawn(scene, stuff.plastic(colours[1]), "ball-two", home);
    let parts = vec![white, unshadowed(scene, one), unshadowed(scene, two)];
    item(
        "beach ball",
        parts,
        Vec3::splat(radius),
        home,
        0.25,
        Nature::BALL,
    )
}

/// Part of a ring lying flat: `radius` to the middle of a tube of `tube`, from angle `a` to `b`.
fn arc(radius: f32, tube: f32, a: f32, b: f32) -> MeshData {
    let steps = (((b - a).abs() / TAU * 56.0).ceil() as u16).max(2);
    const SIDES: u16 = 18;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..=steps {
        let angle = a + (b - a) * f32::from(i) / f32::from(steps);
        let out = Vec3::new(angle.cos(), 0.0, angle.sin());
        for j in 0..=SIDES {
            let phi = f32::from(j) / f32::from(SIDES) * TAU;
            let n = out * phi.cos() + Vec3::Y * phi.sin();
            mesh.vertices.push(Vertex::new(
                (out * radius + n * tube).to_array(),
                n.to_array(),
                [angle * radius, phi * tube],
            ));
        }
    }
    let across = SIDES + 1;
    for i in 0..steps {
        for j in 0..SIDES {
            let p = i * across + j;
            let (q, r, s) = (p + 1, p + across, p + across + 1);
            mesh.indices.extend([p, q, r, q, s, r]);
        }
    }
    mesh
}

/// An inflatable swimming ring, a metre across, banded in white and `colour`.
pub fn swim_ring(scene: &mut Scene, stuff: &Stuff, colour: u32, home: Pose3) -> Item {
    let (radius, tube) = (0.34, 0.115);
    let mut bands = [Parts::new(), Parts::new()];
    for k in 0..10 {
        let (a, b) = (k as f32 / 10.0 * TAU, (k + 1) as f32 / 10.0 * TAU);
        bands[k % 2].add(&arc(radius, tube, a, b), Mat4::IDENTITY);
        if k % 2 == 1 {
            // White goes on under the colour, so it casts the whole ring's shadow.
            bands[0].add(&arc(radius, tube * 0.96, a, b), Mat4::IDENTITY);
        }
    }
    // The welded seam round the inside and the valve.
    bands[0].ring(Vec3::ZERO, Vec3::Y, radius - tube + 0.002, 0.004);
    bands[0].turned(
        &[
            (0.0, 0.0),
            (0.009, 0.0),
            (0.007, 0.006),
            (0.005, 0.014),
            (0.0, 0.014),
        ],
        12,
        Vec3::new(radius, tube - 0.002, 0.0),
        Quat::IDENTITY,
    );
    let [white, coloured] = bands;
    let white = white.spawn(scene, stuff.plastic(0xece7da), "ring-white", home);
    let coloured = coloured.spawn(scene, stuff.plastic(colour), "ring-colour", home);
    let parts = vec![white, unshadowed(scene, coloured)];
    let half = Vec3::new(radius + tube, tube, radius + tube);
    let nature = Nature::PLAIN.with_bounce(0.45).with_density(0.08).kicked();
    item("rubber ring", parts, half, home, 0.5, nature)
}

/// A lifebuoy off its hook: cork under canvas, four red bands and a grab rope.
pub fn lifebuoy(scene: &mut Scene, stuff: &Stuff, home: Pose3) -> Item {
    let (radius, tube) = (0.28, 0.062);
    let mut bands = [Parts::new(), Parts::new()];
    let mut rope = Parts::new();
    for k in 0..4 {
        let a = k as f32 * FRAC_PI_2;
        bands[0].add(
            &arc(radius, tube, a + 0.2, a + FRAC_PI_2 - 0.2),
            Mat4::IDENTITY,
        );
        bands[0].add(&arc(radius, tube - 0.002, a - 0.2, a + 0.2), Mat4::IDENTITY);
        bands[1].add(&arc(radius, tube + 0.002, a - 0.2, a + 0.2), Mat4::IDENTITY);
        // Lashings either side of each red band, and the rope hanging slack between them.
        for side in [-0.21_f32, 0.21] {
            let d = Vec3::new((a + side).cos(), 0.0, (a + side).sin());
            let axis = Vec3::new(-d.z, 0.0, d.x);
            rope.ring(d * radius, axis, tube + 0.004, 0.005);
        }
        let slack: Vec<Vec3> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                let angle = a + 0.21 + (FRAC_PI_2 - 0.42) * t;
                let r = radius + tube + 0.006 + 0.03 * (t * PI).sin();
                Vec3::new(angle.cos() * r, -0.012 * (t * PI).sin(), angle.sin() * r)
            })
            .collect();
        rope.bent(&slack, 0.006, 8);
    }
    let [white, red] = bands;
    let white = white.spawn(scene, stuff.matt(0xd9d2c0), "buoy-white", home);
    let red = red.spawn(scene, stuff.matt(0xa8372a), "buoy-red", home);
    let rope = rope.spawn(scene, stuff.matt(0xb39d74), "buoy-rope", home);
    let parts = vec![white, unshadowed(scene, red), unshadowed(scene, rope)];
    let half = Vec3::new(radius + tube, tube, radius + tube);
    let nature = Nature::PLAIN.with_bounce(0.2).with_density(0.3);
    item("lifebuoy", parts, half, home, 2.2, nature)
}

/// A rubber duck the size of a fist, or of anything else: `scale` of `1.0` is 11 cm long.
pub fn duck(scene: &mut Scene, stuff: &Stuff, scale: f32, home: Pose3) -> Item {
    let s = scale.max(0.2);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * s;
    let tilt = Quat::from_rotation_x;
    // A fist-sized one needs few facets, and every one is drawn again for each shadow and mirror.
    let egg = |parts: &mut Parts, half: Vec3, at: Vec3, turn: Quat, main: bool| {
        let (rows, round) = match (s > 2.0, main) {
            (true, _) => (14, 22),
            (false, true) => (12, 18),
            (false, false) => (8, 14),
        };
        parts.add(
            &sphere_mesh(1.0, rows, round),
            Mat4::from_scale_rotation_translation(half, turn, at),
        );
    };
    let mut body = Parts::new();
    egg(
        &mut body,
        v(0.036, 0.029, 0.05),
        v(0.0, -0.014, 0.0),
        Quat::IDENTITY,
        true,
    );
    egg(
        &mut body,
        v(0.0255, 0.0245, 0.0255),
        v(0.0, 0.034, 0.024),
        Quat::IDENTITY,
        true,
    );
    egg(
        &mut body,
        v(0.024, 0.02, 0.026),
        v(0.0, 0.004, -0.04),
        tilt(-0.7),
        false,
    );
    egg(
        &mut body,
        v(0.017, 0.018, 0.017),
        v(0.0, 0.012, 0.02),
        Quat::IDENTITY,
        false,
    );
    for side in [-1.0, 1.0] {
        let turn = Quat::from_rotation_y(side * 0.2) * tilt(0.25);
        egg(
            &mut body,
            v(0.008, 0.016, 0.03),
            v(side * 0.032, -0.004, -0.008),
            turn,
            false,
        );
    }
    let mut beak = Parts::new();
    egg(
        &mut beak,
        v(0.012, 0.0042, 0.014),
        v(0.0, 0.031, 0.05),
        tilt(0.12),
        false,
    );
    egg(
        &mut beak,
        v(0.0105, 0.0034, 0.011),
        v(0.0, 0.026, 0.048),
        tilt(0.3),
        false,
    );
    let mut eyes = Parts::new();
    for side in [-1.0, 1.0] {
        let (half, at) = (v(0.0042, 0.0055, 0.003), v(side * 0.0125, 0.042, 0.0445));
        let turn = Quat::from_rotation_y(side * 0.45);
        egg(&mut eyes, half, at, turn, false);
    }
    let body = body.spawn(scene, stuff.plastic(0xe6b21c), "duck-body", home);
    let beak = beak.spawn(scene, stuff.plastic(0xd4602a), "duck-beak", home);
    let eyes = eyes.spawn(scene, plain(0x14110f, 0.15, 0.0), "duck-eyes", home);
    let parts = vec![body, tiny(scene, beak), tiny(scene, eyes)];
    let nature = Nature::PLAIN
        .with_bounce(0.45)
        .with_density(0.22)
        .with_keel()
        .kicked();
    item(
        "rubber duck",
        parts,
        v(0.037, 0.045, 0.055),
        home,
        0.08 * s * s * s,
        nature,
    )
}

/// A galvanised bucket with its handle down.
pub fn bucket(scene: &mut Scene, stuff: &Stuff, home: Pose3) -> Item {
    let h = 0.13;
    let mut pail = Parts::new();
    pail.turned(
        &[
            (0.0, -h + 0.012),
            (0.098, -h + 0.012),
            (0.1, -h),
            (0.104, -h),
            (0.117, -0.03),
            (0.1195, -0.026),
            (0.1195, -0.02),
            (0.117, -0.016),
            (0.139, h - 0.006),
            (0.144, h - 0.004),
            (0.144, h + 0.002),
            (0.138, h + 0.002),
            (0.1, -h + 0.016),
            (0.0, -h + 0.016),
        ],
        36,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let mut handle = Parts::new();
    for side in [-1.0, 1.0] {
        handle.block(
            Vec3::new(0.006, 0.034, 0.03),
            0.0026,
            Vec3::new(side * 0.138, h - 0.024, 0.0),
            Quat::IDENTITY,
        );
    }
    let swing: Vec<Vec3> = (0..=14)
        .map(|i| {
            let a = i as f32 / 14.0 * PI;
            Vec3::new(0.146 * a.cos(), h - 0.02 - 0.03 * a.sin(), 0.15 * a.sin())
        })
        .collect();
    handle.bent(&swing, 0.0035, 8);
    let zinc = stuff.metal(0xa3a7a6, 0.5).with_double_sided(true);
    let pail = pail.spawn(scene, zinc, "bucket-pail", home);
    let handle = handle.spawn(scene, stuff.metal(0x6f706c, 0.55), "bucket-handle", home);
    let parts = vec![pail, tiny(scene, handle)];
    let nature = Nature::PLAIN
        .with_bounce(0.22)
        .with_density(0.55)
        .with_keel();
    item(
        "bucket",
        parts,
        Vec3::new(0.142, h, 0.142),
        home,
        1.3,
        nature,
    )
}

/// A foam kickboard.
pub fn kickboard(scene: &mut Scene, stuff: &Stuff, colour: u32, home: Pose3) -> Item {
    let mut board = Parts::new();
    board
        .block(
            Vec3::new(0.29, 0.034, 0.32),
            0.015,
            Vec3::new(0.0, 0.0, 0.05),
            Quat::IDENTITY,
        )
        .turned(
            &[
                (0.0, -0.017),
                (0.13, -0.017),
                (0.142, -0.009),
                (0.145, 0.0),
                (0.142, 0.009),
                (0.13, 0.017),
                (0.0, 0.017),
            ],
            36,
            Vec3::new(0.0, 0.0, -0.085),
            Quat::IDENTITY,
        );
    let parts = vec![board.spawn(scene, stuff.matt(colour), "kickboard", home)];
    let nature = Nature::PLAIN.with_bounce(0.3).with_density(0.1).kicked();
    item(
        "kickboard",
        parts,
        Vec3::new(0.145, 0.018, 0.22),
        home,
        0.22,
        nature,
    )
}

/// A stacking chair: bent tube and two moulded shells.
pub fn chair(scene: &mut Scene, stuff: &Stuff, colour: u32, home: Pose3) -> Item {
    let base = -0.4;
    let mut frame = Parts::new();
    for side in [-1.0, 1.0] {
        let x = side * 0.22;
        frame.bent(
            &[
                Vec3::new(x * 1.1, base, 0.24),
                Vec3::new(x, base + 0.2, 0.215),
                Vec3::new(x, base + 0.4, 0.19),
                Vec3::new(x, base + 0.425, 0.16),
                Vec3::new(x, base + 0.425, -0.12),
                Vec3::new(x, base + 0.44, -0.17),
                Vec3::new(x, base + 0.6, -0.205),
                Vec3::new(x, 0.4, -0.255),
            ],
            0.011,
            10,
        );
        frame.bent(
            &[
                Vec3::new(x * 1.1, base, -0.26),
                Vec3::new(x, base + 0.22, -0.19),
                Vec3::new(x, base + 0.42, -0.1),
            ],
            0.011,
            10,
        );
        for z in [0.24, -0.26] {
            let foot = [(0.0, 0.0), (0.016, 0.0), (0.016, 0.02), (0.0, 0.022)];
            frame.turned(&foot, 14, Vec3::new(x * 1.1, base, z), Quat::IDENTITY);
        }
    }
    frame.rod(
        Vec3::new(-0.22, base + 0.41, 0.14),
        Vec3::new(0.22, base + 0.41, 0.14),
        0.008,
        8,
    );
    let mut shell = Parts::new();
    shell
        .block(
            Vec3::new(0.41, 0.018, 0.4),
            0.0085,
            Vec3::new(0.0, base + 0.447, 0.02),
            Quat::from_rotation_x(-0.05),
        )
        .block(
            Vec3::new(0.41, 0.05, 0.03),
            0.014,
            Vec3::new(0.0, base + 0.438, 0.215),
            Quat::IDENTITY,
        )
        .block(
            Vec3::new(0.41, 0.25, 0.016),
            0.0078,
            Vec3::new(0.0, 0.26, -0.232),
            Quat::from_rotation_x(0.2),
        );
    let parts = vec![
        frame.spawn(scene, stuff.metal(0x8d9192, 0.4), "chair-frame", home),
        shell.spawn(scene, stuff.plastic(colour), "chair-shell", home),
    ];
    let nature = Nature::PLAIN.with_bounce(0.15).with_density(0.9);
    item(
        "chair",
        parts,
        Vec3::new(0.24, 0.4, 0.27),
        home,
        3.6,
        nature,
    )
}
