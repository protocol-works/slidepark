//! The sun deck of the second take: what stands on it, the kiosk under it, and what the gust takes
//! along.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::echo::let_go;
use super::gust::{
    self, BED, CANOPY, CANVAS, CLOTH, FLYERS as THINGS, HATS, HOOP, PAGES, PARASOL, RUG, TOWEL,
};
use super::mats::{Works, place, plank, slab};
use super::plan::{Bay, LEDGE, LEDGE_AT, TOP_AT};
use super::state::{Cutting, FLYERS};
use crate::assets::TexKind;
use crate::interact::kit::{Parts, plain};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::cinema::shash;

const LEVEL: Quat = Quat::IDENTITY;

/// Where the parasol's foot stands.
const FOOT: Vec3 = Vec3::new(3.0, LEDGE, -3.2);

/// The nodes that move.
#[derive(Clone, Debug)]
pub struct Deck {
    flyers: [Vec<NodeId>; THINGS],
    pages: NodeId,
    hats: Vec<NodeId>,
    awning: NodeId,
    /// What the pages are made of.
    pub paper: StandardMaterial,
}

/// Builds it.
pub fn build(
    works: &mut Works<'_>,
    ctx: &mut BuildCtx<'_>,
    heads: [Vec3; HATS],
) -> BuildResult<Deck> {
    let m = works.m;
    let (low, high) = LEDGE_AT;
    // Boards on beams, over walls of stucco with the kiosk let into the front of them.
    let mut boards = Parts::new();
    let across = high.x - low.x;
    const PLANKS: u32 = 58;
    let deep = (high.y - low.y) / PLANKS as f32;
    for k in 0..PLANKS {
        let z = low.y + deep * (k as f32 + 0.5);
        let sinks = 0.003 * shash(k, 81);
        plank(
            &mut boards,
            Vec3::new((low.x + high.x) * 0.5, LEDGE + sinks, z),
            Vec3::new(across + 0.10, 0.045, deep - 0.008),
            k,
        );
    }
    works.fix(boards, m.planks, "cutting-deck");
    works.solid(
        Vec3::new(low.x, LEDGE - 0.3, low.y),
        Vec3::new(high.x, LEDGE, high.y),
    );
    let mut beams = Parts::new();
    for z in [low.y + 0.1, -5.6, -3.1, high.y - 0.12] {
        slab(
            &mut beams,
            Vec3::new(low.x, LEDGE - 0.24, z - 0.07),
            Vec3::new(high.x, LEDGE - 0.05, z + 0.07),
        );
    }
    for x in [low.x + 0.02, high.x - 0.12] {
        slab(
            &mut beams,
            Vec3::new(x, LEDGE - 0.24, low.y),
            Vec3::new(x + 0.1, LEDGE - 0.05, high.y),
        );
    }
    works.fix(beams, m.white, "cutting-beams");
    let mut walls = Parts::new();
    let top = LEDGE - 0.24;
    let front = high.y - 0.15;
    let kiosk = (low.x + 0.75, high.x - 0.75, front - 1.9);
    for (a, b) in [
        // Either side of the kiosk, behind it, and the counter.
        (
            Vec3::new(low.x + 0.05, 0.0, low.y),
            Vec3::new(kiosk.0, top, front),
        ),
        (
            Vec3::new(kiosk.1, 0.0, low.y),
            Vec3::new(high.x - 0.05, top, front),
        ),
        (
            Vec3::new(kiosk.0, 0.0, low.y),
            Vec3::new(kiosk.1, top, kiosk.2),
        ),
        (
            Vec3::new(kiosk.0, 1.75, front - 0.2),
            Vec3::new(kiosk.1, top, front),
        ),
        (
            Vec3::new(kiosk.0, 0.0, front - 0.2),
            Vec3::new(kiosk.1 - 0.9, 0.98, front),
        ),
    ] {
        slab(&mut walls, a, b);
        works.solid(a, b);
    }
    works.fix(walls, m.stucco, "cutting-kiosk");
    let mut counter = Parts::new();
    counter.block(
        Vec3::new(kiosk.1 - 0.9 - kiosk.0 + 0.06, 0.05, 0.5),
        0.015,
        Vec3::new((kiosk.0 + kiosk.1 - 0.9) * 0.5, 1.0, front - 0.08),
        LEVEL,
    );
    works.fix(counter, m.boards, "cutting-counter");
    // Tubs of ice cream and a tower of cones on it.
    let mut tubs = Parts::new();
    for k in 0..4 {
        let at = Vec3::new(kiosk.0 + 0.25 + 0.24 * k as f32, 1.025, front - 0.12);
        tubs.turned(
            &[
                (0.0, 0.0),
                (0.085, 0.0),
                (0.10, 0.16),
                (0.092, 0.16),
                (0.088, 0.12),
                (0.0, 0.135),
            ],
            22,
            at,
            LEVEL,
        );
    }
    works.trinket(tubs, m.white, "cutting-tubs");
    let mut cones = Parts::new();
    for k in 0..5 {
        cones.cone(
            Vec3::new(kiosk.0 + 1.25, 1.03 + 0.045 * k as f32, front - 0.1),
            Vec3::new(kiosk.0 + 1.25, 1.15 + 0.045 * k as f32, front - 0.1),
            0.004,
            0.032,
            14,
        );
    }
    works.trinket(cones, m.boards.with_color_hex(0xf0b060), "cutting-cones");
    // The awning, which the wind gets hold of.
    let mut awning = Parts::new();
    let long = kiosk.1 - kiosk.0 + 0.5;
    let hung = Vec3::new((kiosk.0 + kiosk.1) * 0.5, 2.04, front);
    // Its cloth hangs lower than anybody's eyes, and nobody gets into it.
    for near in [0.0, 0.25, 0.5, 0.75_f32] {
        let wide = Vec3::X * (long * 0.5 + 0.03);
        let low = Vec3::new(0.0, -0.69, AWNING * near);
        let high = Vec3::new(0.0, droops_by(near), AWNING * (near + 0.28));
        works.solid(hung - wide + low, hung + wide + high);
    }
    awning.sheet(28, 10, |u, v| {
        let at = Vec3::new((u - 0.5) * long, droops_by(v), AWNING * v);
        (at, [u * long, v * 1.2])
    });
    awning.sheet(56, 3, |u, v| {
        let scallop = 0.05 * (u * 14.0 * PI).sin().abs();
        let at = Vec3::new(
            (u - 0.5) * long,
            droops_by(1.0) - (0.12 + scallop) * v,
            AWNING,
        );
        (at, [u * long, v * 0.2])
    });
    let awning = works.mover(
        awning,
        m.canvas.with_double_sided(true),
        "cutting-awning",
        hung,
    );
    // A rail along the front and beside the pool, with a gap where one comes up.
    let steel = plain(0xf2ece0, 0.35, 0.2);
    let mut rail = Parts::new();
    let side = high.x - 0.06;
    let posts: [&[Vec3]; 3] = [
        &[
            Vec3::new(low.x + 0.08, LEDGE, high.y - 0.08),
            Vec3::new(1.05, LEDGE, high.y - 0.08),
            Vec3::new(2.4, LEDGE, high.y - 0.08),
            Vec3::new(high.x - 0.08, LEDGE, high.y - 0.08),
        ],
        &[
            Vec3::new(low.x + 0.08, LEDGE, -4.6),
            Vec3::new(low.x + 0.08, LEDGE, -6.4),
            Vec3::new(low.x + 0.08, LEDGE, low.y + 0.1),
        ],
        // Beside the tower and under its platform.
        &[
            Vec3::new(side, LEDGE, high.y - 0.08),
            Vec3::new(side, LEDGE, -2.6),
            Vec3::new(side, LEDGE, TOP_AT.1.y),
            Vec3::new(side, LEDGE, -6.4),
            Vec3::new(side, LEDGE, low.y + 0.1),
        ],
    ];
    for run in posts {
        for post in run {
            rail.rod(*post, *post + Vec3::Y * 0.95, 0.022, 10);
        }
        for pair in run.windows(2) {
            for y in [0.93, 0.62, 0.32] {
                rail.rod(pair[0] + Vec3::Y * y, pair[1] + Vec3::Y * y, 0.016, 8);
            }
            let (a, b) = (pair[0].min(pair[1]), pair[0].max(pair[1]));
            works.solid(
                a - Vec3::new(0.03, 0.0, 0.03),
                b + Vec3::new(0.03, 0.95, 0.03),
            );
        }
    }
    works.trinket(rail, steel, "cutting-rail");
    // Beside the tower nobody gets off it, whatever they leap from: one goes over to the platform, or down to the pool.
    works.solid(
        Vec3::new(side - 0.03, LEDGE, TOP_AT.1.y),
        Vec3::new(high.x + 0.10, LEDGE + 5.0, high.y),
    );
    works.solid(
        // As high as a leap from the deck, and lower than what hangs before the platform.
        Vec3::new(side - 0.03, LEDGE, low.y),
        Vec3::new(high.x + 0.10, LEDGE + 1.25, TOP_AT.1.y),
    );

    // What lies about. Every one has the middle of its upper side at its origin.
    let bed = |works: &mut Works<'_>, colour: u32| {
        let look = m
            .canvas
            .with_color_hex(colour)
            .with_double_sided(true)
            .with_roughness(0.4)
            .with_clearcoat(0.4, 0.3);
        vec![works.mover(airbed(40, 14), look, "cutting-airbed", Vec3::Y * LEDGE)]
    };
    let one = bed(works, 0xffffff);
    let two = bed(works, 0x9fd8e8);
    // It is caught in the middle of a wave, but flat enough on top.
    let wave = |x: f32, z: f32| {
        let edge = (x.abs() / CLOTH.x).powi(3);
        -0.012 - edge * (0.10 + 0.07 * (z * 9.0 + x * 3.0).sin())
            + 0.014 * (x * 11.0 + z * 2.0).sin()
    };
    let cloth = || {
        let mut cloth = Parts::new();
        for side in [1.0_f32, -1.0] {
            cloth.sheet(34, 14, |u, v| {
                let x = (u - 0.5) * 2.0 * CLOTH.x;
                let z = (0.5 - v) * 2.0 * CLOTH.y * side;
                (
                    Vec3::new(x, wave(x, z) - 0.004 * (1.0 - side), z),
                    [x * 0.5, z * 0.5],
                )
            });
        }
        cloth
    };
    let [towel, rug] = [0xffd070, 0xf08a78].map(|hex| {
        let look = m
            .canvas
            .with_color_hex(hex)
            .with_roughness(0.95)
            .with_double_sided(false);
        vec![works.mover(cloth(), look, "cutting-towel", Vec3::Y * LEDGE)]
    });
    let (tube, chair) = (tube(works), deck_chair(works));
    let flyers = [one, towel, tube, two, chair, rug, parasol(works)];
    debug_assert_eq!((TOWEL, RUG, PARASOL), (1, 5, 6));

    // The parasol's foot, and what is left standing.
    let mut foot = Parts::new();
    foot.turned(
        &[
            (0.0, 0.0),
            (0.24, 0.0),
            (0.25, 0.05),
            (0.21, 0.08),
            (0.05, 0.10),
            (0.032, 0.34),
            (0.0, 0.34),
        ],
        28,
        FOOT,
        LEVEL,
    );
    works.trinket(foot, m.white, "cutting-foot");
    works.solid(
        FOOT - Vec3::new(0.2, 0.0, 0.2),
        FOOT + Vec3::new(0.2, 0.3, 0.2),
    );

    let page = sheet_of_paper(8, 6);
    let print = ctx.texture(works.scene, "page.jpg", TexKind::Color)?;
    let paper = StandardMaterial::from_hex(0xfffaf0)
        .with_roughness(0.9)
        .with_rim(0.0)
        .with_albedo_map(print)
        .with_translucency(0.4, 0xfff0d0);
    let pages = works.scene.add_instanced_mesh(
        InstancedMesh::new(Geometry::custom(page.mesh()), paper, PAGES)
            .with_name("cutting-pages")
            .with_pickable(false)
            .with_frustum_culled(false),
    );
    let hats = heads
        .iter()
        .map(|at| {
            works.mover(
                hat(36),
                m.boards.with_color_hex(0xf4d08a),
                "cutting-hat",
                *at,
            )
        })
        .collect();
    Ok(Deck {
        flyers,
        pages,
        hats,
        awning,
        paper,
    })
}

/// How far the awning comes out over the counter, and how much lower its cloth is a share `v` of the way.
const AWNING: f32 = 1.05;
fn droops_by(v: f32) -> f32 {
    -0.42 * v - 0.10 * v * v
}

/// How far something is lifted that trembles.
const TREMBLES: f32 = 0.035;

/// An airbed: so many patches along each of its tubes, and round it.
pub fn airbed(along: u32, round: u32) -> Parts {
    let mut bed = Parts::new();
    const TUBES: usize = 6;
    let wide = BED.y * 2.0 / TUBES as f32;
    for k in 0..TUBES {
        let z = -BED.y + wide * (k as f32 + 0.5);
        // A tube, pinched at both ends where it is welded shut.
        bed.sheet(along, round, |u, v| {
            let x = (u - 0.5) * 2.0 * BED.x;
            let full = (1.0 - (2.0 * u - 1.0).abs().powi(8)).max(0.0).sqrt();
            let (s, c) = (TAU * v).sin_cos();
            let at = Vec3::new(
                x,
                -0.062 + 0.062 * full * c,
                z + wide * (0.42 + 0.12 * full) * s,
            );
            (at, [x, z + 0.12 * v])
        });
    }
    bed.block(
        // Over the ends of all its tubes.
        Vec3::new(0.34, 0.16, BED.y * 2.06),
        0.07,
        Vec3::new(-BED.x + 0.15, -0.04, 0.0),
        LEVEL,
    );
    bed
}

/// A swimming ring that is as large as a table, with a sheet across it to lie on.
fn tube(works: &mut Works<'_>) -> Vec<NodeId> {
    const THICK: f32 = 0.13;
    let mut gores = [Parts::new(), Parts::new()];
    for k in 0..8 {
        gores[k % 2].sheet(9, 18, |u, v| {
            let (s, c) = (TAU * (k as f32 + u) / 8.0).sin_cos();
            let (t, o) = (TAU * v).sin_cos();
            let r = HOOP - THICK * 0.35 + THICK * o;
            (Vec3::new(s * r, -THICK + THICK * t, c * r), [u * 0.5, v])
        });
    }
    // Striped canvas, laced to the ring: it is pulled down between the eyes, and hangs through in the middle.
    let mut cloth = Parts::new();
    cloth.sheet(96, 8, |u, v| {
        let (s, c) = (TAU * u).sin_cos();
        let r = (HOOP - THICK) * v;
        let folds = 0.007 * (TAU * u * 16.0).cos() * v * v;
        let at = Vec3::new(s * r, -0.078 + 0.036 * v * v + folds, c * r);
        (at, [at.x * 0.62, at.z * 0.62])
    });
    let look = |hex: u32| {
        plain(hex, 0.3, 0.0)
            .with_clearcoat(0.5, 0.2)
            .with_double_sided(true)
    };
    let [red, white] = gores;
    let white = works.mover(white, look(0xf6efe0), "cutting-tube-white", Vec3::Y * LEDGE);
    works.unshaded(white);
    let canvas = works.m.canvas.with_color_hex(0xbcdfe4);
    let cloth = works.mover(cloth, canvas, "cutting-tube-cloth", Vec3::Y * LEDGE);
    works.unshaded(cloth);
    vec![
        works.mover(red, look(0xd8452f), "cutting-tube", Vec3::Y * LEDGE),
        white,
        cloth,
    ]
}

/// A deck chair that has been laid flat: striped canvas between two rails of beech.
fn deck_chair(works: &mut Works<'_>) -> Vec<NodeId> {
    let mut canvas = Parts::new();
    canvas.sheet(24, 6, |u, v| {
        let (x, z) = ((u - 0.5) * 2.0, (0.5 - v) * 2.0);
        let slack = 0.022 * (1.0 - x * x) + 0.006 * (x * 9.0).sin();
        let at = Vec3::new(x * CANVAS.x * 0.94, -0.004 - slack, z * CANVAS.y * 0.84);
        (at, [at.x * 0.7, at.z * 0.7])
    });
    let mut frame = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let z = side * (CANVAS.y - 0.03);
        frame.block(
            Vec3::new(CANVAS.x * 2.0, 0.045, 0.030),
            0.008,
            Vec3::new(0.0, -0.022, z),
            LEVEL,
        );
        // Its legs, folded up under it.
        frame.block(
            Vec3::new(1.15, 0.040, 0.026),
            0.008,
            Vec3::new(0.18, -0.068, z - side * 0.034),
            Quat::from_rotation_z(0.035),
        );
    }
    for x in [-0.95, -0.42, 0.40, 0.95] {
        let at = Vec3::new(x * CANVAS.x, -0.03, 0.0);
        let out = Vec3::Z * (CANVAS.y - 0.03);
        frame.rod(at - out, at + out, 0.014, 10);
    }
    let look = works
        .m
        .canvas
        .with_color_hex(0xbfe6d8)
        .with_double_sided(true);
    let wood = works.m.boards.with_color_hex(0xe0a868);
    let frame = works.mover(frame, wood, "cutting-chair-frame", Vec3::Y * LEDGE);
    works.unshaded(frame);
    vec![
        works.mover(canvas, look, "cutting-chair", Vec3::Y * LEDGE),
        frame,
    ]
}

/// A page of a newspaper, which is never quite flat, in so many patches each way.
pub fn sheet_of_paper(across: u32, along: u32) -> Parts {
    let mut page = Parts::new();
    for side in [1.0_f32, -1.0] {
        page.sheet(across, along, |u, v| {
            let (x, z) = (u - 0.5, (0.5 - v) * side);
            let y =
                0.16 * (x * 2.6).powi(2) + 0.05 * (x * 7.0 + z * 4.0).sin() - 0.002 * (1.0 - side);
            // Turned over from top to bottom, so that its back can be read as well.
            (Vec3::new(x * 0.36, y * 0.36, z * 0.52), [u, 1.0 - v])
        });
    }
    page
}

/// A straw hat, with the middle of its brim at the origin.
pub fn hat(sides: u32) -> Parts {
    let mut hat = Parts::new();
    hat.turned(
        &[
            (0.0, -0.004),
            (0.205, -0.012),
            (0.215, -0.006),
            (0.205, 0.0),
            (0.098, 0.006),
            (0.094, 0.085),
            (0.080, 0.104),
            (0.0, 0.108),
        ],
        sides,
        Vec3::ZERO,
        LEVEL,
    );
    hat
}

/// The parasol with its crown at the origin: eight panels, by turns yellow and white, eight ribs and
/// half a pole.
fn parasol(works: &mut Works<'_>) -> Vec<NodeId> {
    let wide = CANOPY.0;
    let mut panels = [Parts::new(), Parts::new()];
    for k in 0..8 {
        let from = TAU * k as f32 / 8.0;
        for side in [1.0_f32, -1.0] {
            panels[k % 2].sheet(7, 10, |u, v| {
                let across = if side > 0.0 { u } else { 1.0 - u };
                let (s, c) = (from + TAU / 8.0 * across).sin_cos();
                // Between the ribs the cloth hangs in and is shorter.
                let slack = (across * PI).sin();
                let r = wide * (0.015 + 0.985 * v) * (1.0 - 0.045 * slack * v);
                let y = -gust::droops(v) + 0.02 * slack * v - 0.004 * (1.0 - side);
                (Vec3::new(s * r, y, c * r), [u, v])
            });
        }
    }
    let mut frame = Parts::new();
    frame.rod(Vec3::Y * -1.72, Vec3::Y * 0.05, 0.019, 12);
    frame.bead(0.034, Vec3::Y * 0.06, LEVEL);
    for k in 0..8 {
        let (s, c) = (TAU * k as f32 / 8.0).sin_cos();
        let out = Vec3::new(s, 0.0, c);
        let on = |v: f32| out * (wide * v) - Vec3::Y * (gust::droops(v) + 0.012);
        frame.bent(&[on(0.02), on(0.35), on(0.7), on(1.0)], 0.006, 6);
        frame.rod(Vec3::Y * -0.62, on(0.52), 0.005, 6);
    }
    let [yellow, white] = panels;
    let cloth = |hex: u32| {
        works
            .m
            .white
            .with_color_hex(hex)
            .with_roughness(0.9)
            .with_translucency(0.6, hex)
    };
    let (yellow_look, white_look) = (cloth(0xf2b430), cloth(0xfff3dc));
    let frame = works.mover(
        frame,
        plain(0xd8cdb8, 0.4, 0.3),
        "cutting-parasol-frame",
        FOOT,
    );
    // It is in the shadow of its own cloth.
    works.unshaded(frame);
    vec![
        works.mover(yellow, yellow_look, "cutting-parasol", FOOT),
        works.mover(white, white_look, "cutting-parasol-white", FOOT),
        frame,
    ]
}

impl Deck {
    /// What the airbed is made of that comes down on the pool.
    pub fn airbed(&self) -> Vec<NodeId> {
        self.flyers[gust::CARPET].clone()
    }

    /// Draws the moment that `room` has come to.
    pub fn draw(&self, scene: &mut Scene, room: &Cutting, heads: &[Vec3; HATS]) {
        let t = room.shown(Bay::Deck);
        for (index, nodes) in self.flyers.iter().enumerate() {
            let mut pose = if index == gust::CARPET {
                room.bed_at(t)
            } else {
                gust::flyer(index, t)
            };
            pose.position.y -= room.low(FLYERS + index);
            // It lies still long before it flies: what trembles then is not its time but the thing.
            pose.position.y += TREMBLES * room.trembles(Bay::Deck).max(0.0);
            for node in nodes {
                place(scene, *node, pose);
            }
        }
        for (index, (node, from)) in self.hats.iter().zip(heads).enumerate() {
            let from = (gust::hat(index, *from, t), 1.0);
            let (pose, size) = let_go(index as u32 + 60, from, room.let_go());
            place(scene, *node, pose);
            if let Some(place) = scene.transform_mut(*node) {
                place.scale = Vec3::splat(size.max(1e-3));
            }
        }
        // It flaps, and at any moment it is as it was.
        let blows = room.wind();
        let flaps = 0.5 * blows + 0.10 * blows * (t * 9.0).sin();
        if let Some(place) = scene.transform_mut(self.awning) {
            place.rotation = Quat::from_rotation_x(-flaps);
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.pages) {
            mesh.refit_matrices(|slot, matrix| {
                let page = gust::page(slot, t).map(|from| let_go(slot as u32, from, room.let_go()));
                *matrix = match page {
                    Some((pose, size)) => Mat4::from_scale_rotation_translation(
                        Vec3::splat(size.max(1e-3)),
                        pose.rotation,
                        room.nudged(pose.position),
                    ),
                    None => Mat4::from_scale_rotation_translation(
                        Vec3::splat(1e-3),
                        LEVEL,
                        Vec3::new(1.0, LEDGE - 0.2, -4.0),
                    ),
                };
            });
        }
    }
}
