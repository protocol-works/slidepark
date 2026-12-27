//! The film itself: wound up the wall of the drum in a single strip, unwinding over the table, and the
//! reel at the top that the light comes down through.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::drum::{RIBS, out, rib};
use super::mats::{Works, glows};
use super::plan::{MIDDLE, TABLE, WIDE};
use super::state::Cutting;
use crate::assets::TexKind;
use crate::interact::kit::{Parts, plain};
use crate::zone::{BuildCtx, BuildResult, Collider};
use crate::zones::cinema::hash;

/// How high the strip is, how far the next turn of it is over the last, where it begins, and how many
/// times it goes round.
const TALL: f32 = 3.9;
const PITCH: f32 = 4.12;
const FOOT: f32 = 8.25;
const TURNS: usize = 6;
/// Pictures side by side on a sheet of the film, and rows of them: those of one row are a moment apart.
const SIDE: f32 = 4.0;
/// Pictures that go by for every second a take is wound, and for every second by themselves.
const PACE: f32 = 0.16;
const DRIFT: f32 = 0.022;
/// How high the reel hangs, and how large it is.
const REEL: f32 = 36.4;
const REEL_WIDE: f32 = 13.4;
/// Seconds it takes to go round once.
const ROUND: f32 = 110.0;
/// Strips that unwind over the table, and how high they go.
const LOOSE: usize = 3;
const LIFT: (f32, f32) = (1.35, 33.0);

/// The nodes that move.
#[derive(Clone, Debug)]
pub struct Film {
    turns: [NodeId; TURNS],
    /// Its beginning, which comes down beside the gate.
    tail: NodeId,
    loose: [NodeId; LOOSE],
    reel: NodeId,
    lamp: NodeId,
    /// The light that comes down through the reel, among the spot lights.
    pub beam: usize,
    /// What falls on the wall and the floor from the film, among the point lights.
    glows: [usize; 5],
}

/// Builds it.
pub fn build(works: &mut Works<'_>, ctx: &mut BuildCtx<'_>) -> BuildResult<Film> {
    let mut sheets = [StandardMaterial::default(); 2];
    for (sheet, file) in sheets.iter_mut().zip(["film_a.jpg", "film_b.jpg"]) {
        let map = ctx.texture(works.scene, file, TexKind::Color)?;
        *sheet = glows(works.scene, map, 0.2)
            .with_roughness(0.22)
            .with_clearcoat(0.5, 0.2);
    }
    let radius = WIDE - 0.42;
    let turns = std::array::from_fn(|turn| {
        let mut strip = Parts::new();
        for section in 0..RIBS {
            let from = rib(section);
            let wide = TAU / RIBS as f32;
            let row = ((section * 3 + turn) % 4) as f32;
            let start = (turn * RIBS + section) as f32;
            strip.sheet(8, 4, |u, v| {
                let round = (start + u) / RIBS as f32;
                let a = from + wide * u;
                // Film does not lie quite flat.
                let bows = 0.05 * (v * PI).sin() + 0.03 * (a * 7.0).sin();
                let y = FOOT + PITCH * round + TALL * v;
                let at = MIDDLE + out(a) * (radius + bows) + Vec3::Y * y;
                let frames = round * TAU * radius / TALL;
                (at, [frames / SIDE, (row + 1.0 - v) / SIDE])
            });
        }
        let node = works.trinket(strip, sheets[turn % 2], "cutting-film");
        works.unshaded(node);
        node
    });
    let tail = tail(works, sheets[1]);
    let loose = std::array::from_fn(|index| {
        let mut strip = Parts::new();
        let first = TAU * index as f32 / LOOSE as f32;
        let at = |k: f32| {
            let r = 0.32 + 9.4 * k.powf(1.35);
            let a = first + TAU * 2.6 * k.powf(0.72);
            let (s, c) = a.sin_cos();
            Vec3::new(c * r, LIFT.0 + (LIFT.1 - LIFT.0) * k, s * r)
        };
        let wide = |k: f32| 0.30 + 2.9 * k.powf(0.9);
        // How many pictures there are up to a place comes out of adding them up.
        const STEPS: usize = 150;
        let mut far = [0.0_f32; STEPS + 1];
        for n in 1..=STEPS {
            let (a, b) = ((n - 1) as f32 / STEPS as f32, n as f32 / STEPS as f32);
            far[n] = far[n - 1] + at(a).distance(at(b)) / wide((a + b) * 0.5);
        }
        strip.sheet(STEPS as u32, 3, |u, v| {
            let here = at(u);
            let ahead = (at((u + 0.004).min(1.0)) - at((u - 0.004).max(0.0))).normalize_or(Vec3::Y);
            let off = here.with_y(0.0).normalize_or(Vec3::X);
            let up = off.cross(ahead).normalize_or(Vec3::Y);
            // It twists a little about itself on the way.
            let turn = Quat::from_axis_angle(ahead, 0.5 * (u * 9.0 + first).sin());
            let place = here + turn * up * ((v - 0.5) * wide(u));
            let n = (u * STEPS as f32).round() as usize;
            let row = index as f32;
            (place, [far[n.min(STEPS)] / SIDE, (row + 1.0 - v) / SIDE])
        });
        let node = works.mover(strip, sheets[index % 2], "cutting-loose", TABLE);
        works.unshaded(node);
        node
    });

    // The reel: a rim, a hub, and five broad spokes between which the light falls through.
    let mut reel = Parts::new();
    let rim = [
        (REEL_WIDE - 1.5, -0.16),
        (REEL_WIDE - 0.1, -0.16),
        (REEL_WIDE, -0.06),
        (REEL_WIDE, 0.16),
        (REEL_WIDE - 1.5, 0.16),
        (REEL_WIDE - 1.6, 0.0),
        (REEL_WIDE - 1.5, -0.16),
    ];
    reel.turned(&rim, 96, Vec3::ZERO, Quat::IDENTITY);
    reel.turned(
        &[
            (0.0, -0.9),
            (0.55, -0.85),
            (0.7, -0.4),
            (1.9, -0.22),
            (2.9, -0.16),
            (3.0, 0.0),
            (2.9, 0.16),
            (0.0, 0.16),
        ],
        64,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for k in 0..5 {
        let a = TAU * k as f32 / 5.0;
        for (side, y) in [(1.0_f32, -0.13), (-1.0, 0.13)] {
            reel.sheet(12, 20, |u, v| {
                let r = 2.6 + (REEL_WIDE - 4.0) * v;
                // Broad at both ends and slim in between: what is left out are round holes.
                let half = 0.62 + 2.1 * (2.0 * v - 1.0).abs().powf(2.6);
                let off = (u - 0.5) * 2.0 * half * side;
                let turn = a + (off / r).atan();
                let (s, c) = turn.sin_cos();
                (Vec3::new(s * r, y, c * r), [off, r])
            });
        }
    }
    let gold = works
        .m
        .brass
        .with_color_hex(0xb99a68)
        .with_double_sided(true);
    let reel = works.mover(reel, gold, "cutting-reel", MIDDLE.with_y(REEL));
    let mut lamp = Parts::new();
    lamp.turned(
        &[
            (0.0, -0.9),
            (2.2, -0.75),
            (4.2, -0.3),
            (5.0, 0.3),
            (0.0, 0.4),
        ],
        48,
        MIDDLE.with_y(39.3),
        Quat::IDENTITY,
    );
    let shine = plain(0x000000, 1.0, 0.0).with_color_hex(0xffc070);
    let lamp = works.trinket(lamp, shine, "cutting-lamp");
    works.unshaded(lamp);

    // It throws the pictures down onto the table and the floor round it.
    let shown = ctx.texture(works.scene, "film_a.jpg", TexKind::Color)?;
    let beam = works.scene.add_spot_light(
        SpotLight::new(
            MIDDLE.with_y(REEL - 1.0),
            Vec3::NEG_Y,
            0xffc27a,
            0.0,
            60.0,
            0.17,
        )
        .with_angles(0.15, 0.17)
        .with_gobo(shown)
        .with_cast_shadow(true)
        // From so high up the table is hardly further from the lamp than the floor under it is, by the depth that a
        // shadow goes by: with any more than this the pictures fall through it, and their holes lie there as dots.
        .with_shadow_bias(0.000_02),
    );
    let glows = std::array::from_fn(|k| {
        let a = 1.0 + TAU * 0.39 * k as f32;
        let at = MIDDLE + out(a) * 8.6 + Vec3::Y * (7.0 + 6.2 * k as f32);
        works
            .scene
            .add_point_light(PointLight::new(at, 0xffa24a, 0.0, 19.0))
    });
    dust(works);
    Ok(Film {
        turns,
        tail,
        loose,
        reel,
        lamp,
        beam,
        glows,
    })
}

/// How far round the beginning of the film is, where it stands on the floor, where it leaves it, and where it
/// has come up to the first turn, in radians from the middle of the gate; and how far off the wall it is.
const TAIL: [f32; 4] = [-1.92, -1.22, -0.46, PI / RIBS as f32];
const OFF: f32 = 0.31;

/// How high the lower edge of it is `a` radians round.
fn low(a: f32) -> f32 {
    let [_, foot, over, joins] = TAIL;
    let top = FOOT - PITCH * (joins - over) / TAU;
    if a > over {
        return FOOT - PITCH * (joins - a) / TAU;
    }
    0.03 + (top - 0.03) * super::plan::ease(a, foot, over)
}

/// The beginning of the film: from the first turn it comes over the gate and down the wall beside it, and
/// stands on the floor there, where whoever comes in has it before their eyes.
fn tail(works: &mut Works<'_>, sheet: StandardMaterial) -> NodeId {
    const STEPS: usize = 120;
    let [from, foot, _, to] = TAIL;
    let radius = WIDE - OFF;
    let at = |k: usize| from + (to - from) * k as f32 / STEPS as f32;
    // How many pictures there are from the first turn back to each step.
    let mut far = [0.0_f32; STEPS + 1];
    for k in (0..STEPS).rev() {
        let (a, b) = (at(k), at(k + 1));
        far[k] = far[k + 1] - Vec2::new((b - a) * radius, low(b) - low(a)).length() / TALL;
    }
    let mut strip = Parts::new();
    strip.sheet(STEPS as u32, 4, |u, v| {
        let k = u * STEPS as f32;
        let (n, a) = (k as usize, from + (to - from) * u);
        let frames = far[n] + (far[(n + 1).min(STEPS)] - far[n]) * k.fract();
        // Its loose end bends away from the wall.
        let curls = 0.9 * (1.0 - super::plan::ease(a, from, from + 0.16)).powi(2);
        let bows = 0.04 * (v * PI).sin() + 0.02 * (a * 9.0).sin();
        let place = MIDDLE + out(a) * (radius - bows - curls) + Vec3::Y * (low(a) + TALL * v);
        (place, [frames / SIDE, (1.0 - v) / SIDE])
    });
    // Nobody gets behind it.
    let stands = foot + 0.42 - from;
    for k in 0..8 {
        let a = from + stands * (k as f32 + 0.5) / 8.0;
        works.solids.push(Collider::cuboid_yaw(
            MIDDLE + out(a) * (WIDE + 0.05) + Vec3::Y * 2.0,
            Vec3::new(stands / 8.0 * WIDE + 0.1, 4.0, 1.0),
            -a,
        ));
    }
    let node = works.trinket(strip, sheet, "cutting-tail");
    works.unshaded(node);
    node
}

/// Dust in the beam.
fn dust(works: &mut Works<'_>) {
    const COUNT: u32 = 1500;
    let places: Vec<Vec3> = (0..COUNT)
        .map(|k| {
            // None at the height of anybody's eyes, where a grain would be as large as a coin.
            let y = 2.4 + 17.0 * hash(k, 91).powf(1.4);
            let r = 11.0 * hash(k, 92).sqrt();
            let (s, c) = (TAU * hash(k, 93)).sin_cos();
            MIDDLE + Vec3::new(c * r, y, s * r)
        })
        .collect();
    let sizes = (0..COUNT).map(|k| 0.5 + hash(k, 94)).collect();
    works.scene.add_points(
        Points::new(
            places,
            PointsMaterial::new([1.0, 0.74, 0.42], 0.009)
                .with_opacity(0.5)
                .additive(),
        )
        .with_sizes(sizes)
        .with_name("cutting-dust"),
    );
}

/// How much of its light turn `index` of the film has once the room is `awake`: it climbs.
fn lit(index: f32, awake: f32) -> f32 {
    let k = (awake * (TURNS as f32 + 2.5) - index).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

impl Film {
    /// Draws it at `time` as `room` has it.
    pub fn draw(&self, scene: &mut Scene, room: &Cutting, time: f32) {
        let awake = room.awake();
        let runs = PACE * room.run() + DRIFT * time;
        let offset = -(runs / SIDE).rem_euclid(1.0);
        for (index, node) in self.turns.iter().enumerate() {
            if let Some(look) = scene.material_mut(*node) {
                look.uv_offset = [offset, 0.0];
                look.emissive = 0.15 + 1.15 * lit(index as f32, awake);
            }
        }
        // What stands beside the gate is lit from the first: it is what one sees of all this.
        if let Some(look) = scene.material_mut(self.tail) {
            look.uv_offset = [offset, 0.0];
            look.emissive = 0.62 + 0.55 * lit(0.0, awake);
        }
        // At first it hangs down as a bundle; then it comes undone.
        let open = awake * awake * (3.0 - 2.0 * awake);
        // Once the way out is open it runs out to its full length, and turns faster.
        let ends = super::plan::ease(room.let_go(), 0.0, 8.0);
        let turned = TAU * (0.5 * time / ROUND - 0.012 * room.run())
            + 1.2 * (1.0 - open)
            + 0.22 * room.let_go() * ends;
        for (index, node) in self.loose.iter().enumerate() {
            if let Some(place) = scene.transform_mut(*node) {
                let wide = 0.07 + 0.93 * open;
                place.scale = Vec3::new(wide, 0.66 + 0.34 * ends, wide);
                place.rotation = Quat::from_rotation_y(turned * (1.0 + 0.6 * (1.0 - open)));
            }
            if let Some(look) = scene.material_mut(*node) {
                look.uv_offset = [-offset * 1.0, 0.0];
                look.emissive = 0.12 + (1.0 + 0.5 * ends) * lit(0.6 + 0.4 * index as f32, awake);
            }
        }
        if let Some(place) = scene.transform_mut(self.reel) {
            place.rotation = Quat::from_rotation_y(TAU * (time / ROUND + 0.02 * room.run()));
        }
        let shines = 0.35 + 0.65 * open;
        if let Some(look) = scene.material_mut(self.lamp) {
            look.emissive = 5.0 * shines;
        }
        if let Some(light) = scene.spot_lights_mut().get_mut(self.beam) {
            light.intensity = 5200.0 * shines;
        }
        for (k, light) in self.glows.into_iter().enumerate() {
            if let Some(light) = scene.point_lights_mut().get_mut(light) {
                light.intensity = 60.0 * lit(k as f32 * 1.2, awake);
            }
        }
    }
}
