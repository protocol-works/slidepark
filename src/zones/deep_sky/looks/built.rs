//! What the park left on the islands: the lamp post without its lantern, a bench, the diving tower with
//! its board, a lookout with a telescope, the balloon stand, the deckchair on the beach, and the jetty that leads
//! nowhere yet.

mod shore;

use std::f32::consts::TAU;

use relic::prelude::*;

use self::shore::{balloon_stand, beach, jetty, lookout, view};
use super::super::plan::{
    BENCH_LAMP, BOARD, BOARD_FROM, BOARD_HALF, ISLANDS, LAMP, LAMP_TOP, LAWN, SCOPE, TOWER,
};
use crate::assets::{TexKind, register};
use crate::interact::kit::{Parts, plain};
use crate::zone::{BuildCtx, BuildResult, Collider};

/// Everything, by what it is made of.
struct Pile {
    iron: Parts,
    steel: Parts,
    brass: Parts,
    cream: Parts,
    teal: Parts,
    red: Parts,
    wood: Parts,
    /// Striped canvas, whose stripes run along `v`.
    canvas: Parts,
    grip: Parts,
    bulbs: Parts,
    rope: Parts,
    sand: Parts,
    /// The telescope, about what it turns on, along `Y`.
    scope: Parts,
    /// Balloons, in three colours.
    rubber: [Parts; 3],
}

const UP: Quat = Quat::IDENTITY;

/// What of it something is done with.
pub struct Built {
    /// The lamp that still burns: where, and how strong it is on what is near.
    pub lamp: (Vec3, f32),
    pub telescope: NodeId,
}

/// Adds it all.
pub fn add(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    colliders: &mut Vec<Collider>,
) -> BuildResult<Built> {
    let mut pile = Pile {
        iron: Parts::new(),
        steel: Parts::new(),
        brass: Parts::new(),
        cream: Parts::new(),
        teal: Parts::new(),
        red: Parts::new(),
        wood: Parts::new(),
        canvas: Parts::new(),
        grip: Parts::new(),
        bulbs: Parts::new(),
        rope: Parts::new(),
        sand: Parts::new(),
        scope: Parts::new(),
        rubber: std::array::from_fn(|_| Parts::new()),
    };
    lamp_post(&mut pile, colliders);
    bench(&mut pile, colliders);
    tower(&mut pile, colliders);
    let lamp = view(&mut pile, colliders);
    balloon_stand(&mut pile, colliders);
    beach(&mut pile);
    jetty(&mut pile, colliders);
    lookout(&mut pile);

    let mut of = |scene: &mut Scene, dir: &str, name: &str, tile: f32| {
        (ctx.assets.material(scene, dir, name, tile)).map(|look| look.with_rim(0.0))
    };
    let enamel = of(scene, "links", "tram_paint", 1.4)?;
    let brass = of(scene, "links", "tram_brass", 1.0)?.with_metallic(1.0);
    let steel = of(scene, "links", "rust_steel", 1.6)?;
    let planks = of(scene, "whale", "plank", 1.0)?.with_color_hex(0xb9b2a6);
    let sand = of(scene, "links", "beach_sand", 1.1)?.with_color_hex(0xf2e2c4);
    let stripes = register(
        scene,
        &ctx.assets
            .texture("links/beach_canvas_albedo.jpg", TexKind::Color)?,
    );
    let canvas = StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 0.88)
        .with_albedo_map(stripes)
        .with_double_sided(true)
        .with_rim(0.0)
        .with_translucency(0.4, 0xffe8c8);
    // Tight and smooth, with a light in it from the other side.
    let rubber = |hex: u32| plain(hex, 0.24, 0.0).with_translucency(0.35, hex);
    let [red, white, blue] = pile.rubber;
    let mut tube = Mesh::new(Geometry::custom(pile.scope.mesh()), brass);
    tube.transform = Transform::from_translation(SCOPE);
    let telescope = scene.add(tube.with_name("telescope"));
    let sets = [
        (
            "lamp-iron",
            pile.iron,
            enamel.with_color_hex(0x243a34).with_normal_scale(0.12),
        ),
        ("steel", pile.steel, steel.with_color_hex(0xd4dadc)),
        ("brass", pile.brass, brass),
        ("cream", pile.cream, enamel.with_color_hex(0xf2e6cc)),
        ("teal", pile.teal, enamel.with_color_hex(0x3f9a98)),
        ("red", pile.red, enamel.with_color_hex(0xc8402e)),
        ("planks", pile.wood, planks),
        ("canvas", pile.canvas, canvas),
        ("grip", pile.grip, plain(0x3c6f86, 0.97, 0.0)),
        (
            "bulbs",
            pile.bulbs,
            plain(0xffe6c2, 0.5, 0.0).with_emissive(1.7),
        ),
        ("rope", pile.rope, plain(0xb49a70, 0.95, 0.0)),
        ("castles", pile.sand, sand),
        ("balloons-red", red, rubber(0xb01c1c)),
        ("balloons-white", white, rubber(0xe8dcc0)),
        ("balloons-blue", blue, rubber(0x1c6c90)),
    ];
    for (name, parts, look) in sets {
        scene.add(Mesh::new(Geometry::custom(parts.mesh()), look).with_name(name));
    }
    Ok(Built {
        lamp: (lamp, 0.8),
        telescope,
    })
}

/// Cast iron, tall, with a cradle on top in which the star sits instead of a lantern.
fn lamp_post(pile: &mut Pile, colliders: &mut Vec<Collider>) {
    let top = LAMP_TOP;
    pile.iron.turned(
        &[
            (0.0, -0.1),
            (0.27, -0.1),
            (0.27, 0.10),
            (0.22, 0.14),
            (0.20, 0.52),
            (0.23, 0.56),
            (0.23, 0.62),
            (0.13, 0.72),
            (0.105, 1.18),
            (0.125, 1.22),
            (0.125, 1.28),
            (0.072, 1.38),
            (0.060, top - 0.62),
            (0.095, top - 0.58),
            (0.095, top - 0.52),
            (0.052, top - 0.46),
            (0.050, top - 0.10),
            (0.150, top - 0.02),
            (0.160, top + 0.02),
            (0.0, top + 0.02),
        ],
        20,
        LAMP,
        UP,
    );
    // Flutes, the ladder bar, and four leaves that hold what is lit.
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let at = |r: f32, y: f32| LAMP + out * r + Vec3::Y * y;
        pile.iron
            .cone(at(0.071, 1.4), at(0.058, top - 0.66), 0.012, 0.009, 5);
        pile.iron
            .cone(at(0.205, 0.16), at(0.195, 0.50), 0.020, 0.018, 5);
        if k % 2 == 0 {
            let leaf = [
                at(0.10, top),
                at(0.24, top + 0.10),
                at(0.31, top + 0.28),
                at(0.27, top + 0.45),
                at(0.33, top + 0.55),
            ];
            pile.iron.bent(&leaf, 0.012, 6);
            pile.iron.bead(0.026, at(0.33, top + 0.56), UP);
        }
    }
    let bar = LAMP + Vec3::Y * (top - 0.55);
    pile.iron
        .rod(bar - Vec3::X * 0.42, bar + Vec3::X * 0.42, 0.017, 8);
    for side in [-0.42, 0.42] {
        pile.iron.bead(0.032, bar + Vec3::X * side, UP);
    }
    colliders.push(Collider::cuboid(
        LAMP + Vec3::Y * top * 0.5,
        Vec3::new(0.26, top, 0.26),
    ));
}

/// A park bench that looks up at her.
fn bench(pile: &mut Pile, colliders: &mut Vec<Collider>) {
    let at = ISLANDS[LAWN].at + Vec3::new(4.4, 0.0, 1.6);
    let turn = Quat::from_rotation_y(0.62);
    let p = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
    for k in 0..4 {
        let z = 0.17 - k as f32 * 0.125;
        (pile.wood).block(Vec3::new(1.7, 0.035, 0.105), 0.012, p(0.0, 0.44, z), turn);
    }
    let leans = turn * Quat::from_rotation_x(-0.24);
    for k in 0..3 {
        let y = 0.58 + k as f32 * 0.135;
        let z = -0.30 - k as f32 * 0.033;
        (pile.wood).block(Vec3::new(1.7, 0.105, 0.03), 0.012, p(0.0, y, z), leans);
    }
    for x in [-0.72, 0.72] {
        let side = |points: &[(f32, f32)]| -> Vec<Vec3> {
            points.iter().map(|&(y, z)| p(x, y, z)).collect()
        };
        let legs = [
            side(&[
                (0.0, 0.24),
                (0.20, 0.19),
                (0.41, 0.22),
                (0.415, -0.05),
                (0.415, -0.24),
            ]),
            side(&[
                (0.0, -0.36),
                (0.20, -0.27),
                (0.42, -0.25),
                (0.70, -0.33),
                (0.95, -0.41),
            ]),
            side(&[(0.415, 0.22), (0.62, 0.25), (0.66, 0.10), (0.64, -0.29)]),
        ];
        for leg in legs {
            pile.iron.bent(&leg, 0.018, 8);
        }
    }
    colliders.push(Collider::Box {
        center: p(0.0, 0.23, -0.05),
        half_extents: Vec3::new(0.85, 0.23, 0.25),
        rotation: turn,
    });
    lantern(pile, BENCH_LAMP);
}

/// A storm lantern, its flame at `at`: somebody has left it burning on the seat.
fn lantern(pile: &mut Pile, at: Vec3) {
    pile.brass.turned(
        &[
            (0.0, -0.105),
            (0.075, -0.105),
            (0.078, -0.055),
            (0.045, -0.040),
            (0.040, -0.030),
            (0.0, -0.030),
        ],
        20,
        at,
        UP,
    );
    pile.brass.turned(
        &[
            (0.036, 0.075),
            (0.060, 0.080),
            (0.050, 0.115),
            (0.030, 0.135),
            (0.034, 0.150),
            (0.0, 0.158),
        ],
        20,
        at,
        UP,
    );
    pile.bulbs.egg(Vec3::new(0.020, 0.040, 0.020), at, UP);
    for k in 0..4 {
        let a = (k as f32 + 0.5) / 4.0 * TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        pile.brass.bent(
            &[
                at + out * 0.055 - Vec3::Y * 0.05,
                at + out * 0.068,
                at + out * 0.050 + Vec3::Y * 0.085,
            ],
            0.0035,
            6,
        );
    }
    let handle: Vec<Vec3> = (0..=12)
        .map(|k| {
            let a = k as f32 / 12.0 * std::f32::consts::PI;
            at + Vec3::new(a.cos() * 0.066, 0.09 + a.sin() * 0.125, 0.0)
        })
        .collect();
    pile.iron.bent(&handle, 0.003, 6);
}

/// The tower: a concrete-white frame, a ladder up its back, a platform with rails, and the board, that
/// ends in the air in front of her eye.
fn tower(pile: &mut Pile, colliders: &mut Vec<Collider>) {
    let foot = ISLANDS[TOWER].at.y;
    let (x, high) = (BOARD.x, BOARD.y);
    let deck = Vec3::new(x, high - 0.09, BOARD_FROM + 0.62);
    let size = Vec3::new(1.5, 0.14, 1.7);
    pile.cream.block(size, 0.03, deck, UP);
    pile.grip.cuboid(
        Vec3::new(size.x - 0.14, 0.012, size.z - 0.14),
        deck + Vec3::Y * 0.072,
        UP,
    );
    colliders.push(Collider::cuboid(deck, size));
    // Four legs that spread, tied twice.
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0_f32)] {
        let head = deck + Vec3::new(sx * 0.62, -0.05, sz * 0.72);
        let base = Vec3::new(x + sx * 0.92, foot - 0.12, deck.z + sz * 1.02);
        pile.cream.cone(base, head, 0.085, 0.07, 14);
        pile.steel.turned(
            &[(0.0, 0.0), (0.17, 0.0), (0.17, 0.15), (0.0, 0.15)],
            16,
            base,
            UP,
        );
        for t in [0.34, 0.70] {
            let p = base.lerp(head, t);
            let q = Vec3::new(p.x, p.y, 2.0 * deck.z - p.z);
            let r = Vec3::new(2.0 * x - p.x, p.y, p.z);
            if sz < 0.0 {
                pile.cream.rod(p, q, 0.035, 9);
            }
            if sx < 0.0 {
                pile.cream.rod(p, r, 0.035, 9);
            }
        }
        // The rail round the platform.
        let post = deck + Vec3::new(sx * 0.70, 0.06, sz * 0.79);
        pile.steel.rod(post, post + Vec3::Y * 0.98, 0.022, 9);
    }
    for sx in [-1.0, 1.0_f32] {
        for y in [0.55, 1.03] {
            let a = deck + Vec3::new(sx * 0.70, y, 0.79);
            let b = deck + Vec3::new(sx * 0.70, y, -0.79);
            let bow = b + Vec3::new(-sx * 0.10, -0.02, -0.55);
            pile.steel.bent(&[a, b, bow], 0.02, 9);
        }
        colliders.push(Collider::cuboid(
            deck + Vec3::new(sx * 0.72, 0.55, 0.0),
            Vec3::new(0.05, 1.1, 1.6),
        ));
    }
    // What is left of the ladder, up the back: it broke off higher than anybody reaches, and the rest of
    // it lies in the grass.
    let (low, up) = (
        Vec3::new(x, foot, deck.z + 1.35),
        deck + Vec3::new(0.0, 1.02, 0.92),
    );
    for (sx, breaks) in [(-0.27, 0.435), (0.27, 0.475)] {
        let side = Vec3::X * sx;
        pile.steel.bent(
            &[
                low.lerp(up, breaks) + side + Vec3::new(sx * 0.35, 0.02, 0.10),
                low.lerp(up, breaks + 0.05) + side,
                low.lerp(up, 0.7) + side,
                up + side,
                up + side + Vec3::new(0.0, -0.1, -0.3),
            ],
            0.021,
            9,
        );
    }
    for k in 10..18 {
        let p = low.lerp(up, k as f32 / 20.5);
        pile.steel
            .rod(p - Vec3::X * 0.27, p + Vec3::X * 0.27, 0.014, 7);
    }
    let (lies, turn) = (
        Vec3::new(x + 1.5, foot + 0.021, deck.z + 2.3),
        Quat::from_rotation_y(0.7),
    );
    let on = |sx: f32, z: f32| lies + turn * Vec3::new(sx, 0.0, z);
    for (sx, long) in [(-0.27, 1.9), (0.27, 1.72)] {
        let end = on(sx * 1.2, long) + Vec3::Y * 0.07;
        (pile.steel).bent(&[on(sx, 0.0), on(sx, long - 0.25), end], 0.021, 9);
    }
    for k in 0..6 {
        let z = 0.12 + k as f32 * 0.3;
        pile.steel.rod(on(-0.27, z), on(0.27, z), 0.014, 7);
    }
    // The board itself, thinner to its end, on a roller.
    let long = BOARD_FROM - BOARD.z;
    let middle = Vec3::new(x, high - 0.045, BOARD.z + long * 0.5);
    let plank = Vec3::new(2.0 * BOARD_HALF, 0.07, long);
    pile.teal.block(plank, 0.02, middle, UP);
    pile.grip.cuboid(
        Vec3::new(plank.x - 0.09, 0.012, long - 0.1),
        middle + Vec3::Y * 0.034,
        UP,
    );
    colliders.push(Collider::cuboid(middle, plank));
    let roller = Vec3::new(x, high - 0.13, BOARD_FROM - 0.30);
    pile.steel
        .rod(roller - Vec3::X * 0.42, roller + Vec3::X * 0.42, 0.05, 14);
}
