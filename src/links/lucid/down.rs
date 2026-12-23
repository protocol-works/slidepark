//! The ride to the Deep Sky, the star tube. Out of Terminus the roof stops, and the trough runs on by
//! itself through the night, in a lattice of iron hoops with a lamp at every joint and lit glass from
//! lamp to lamp: a constellation one can slide through. Then it goes down through the great cloud, and
//! under the cloud is the sea. The same lattice runs on through the water, a shoal winds round it, and
//! what was a shooting star is a fish.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hoop};
use super::super::rail::Rail;
use super::kit::{Metals, RIDER, add_glass, glass, round};
use crate::interact::kit::Parts;
use crate::zone::{Animator, BuildCtx, BuildResult};
use crate::zones::deep_sky::looks::life::shoals::{BLUE, GOLD, SILVER, School, Shoal};
use crate::zones::deep_sky::looks::{sky, water};

/// Where the trough has no roof, as fractions of the ride.
pub const OPEN: (f32, f32) = (0.215, 0.80);
/// Where the top of the cloud is, as a fraction of the ride: the middle of the steep straight.
const PLUNGE: f32 = 0.505;
/// The hoops: how far they stand off the middle, how far that is over the ride, how far apart they are
/// and how many lamps one has.
const HOOP: f32 = 2.35;
const LIFT: f32 = 0.75;
const APART: f32 = 2.15;
const LAMPS: u32 = 9;
/// How much each hoop is turned on from the last, in lamps.
const LEAN: f32 = 0.5;

/// Lamp `k` of hoop `i`.
fn lamp(rail: &Rail, from: f32, i: u32, k: u32) -> Vec3 {
    let (middle, right, up) = round(rail, from + APART * i as f32, LIFT);
    let a = (k as f32 + LEAN * i as f32) / LAMPS as f32 * TAU;
    middle + (right * a.cos() + up * a.sin()) * HOOP
}

pub fn dress(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
) -> BuildResult<Option<Animator>> {
    let length = rail.length();
    let (from, to) = (OPEN.0 * length + 0.6, OPEN.1 * length - 0.6);
    let hoops = ((to - from) / APART) as u32 + 1;
    let metals = Metals::new(scene, ctx)?;

    // Iron: the hoops, a boss for every lamp, and two rails the trough hangs from.
    let mut iron = Batch::new();
    let mut gilt = Parts::new();
    let mut lamps = Parts::new();
    // Glass in three colours that wind round each other.
    let mut glasses: [Parts; 3] = std::array::from_fn(|_| Parts::new());
    for i in 0..hoops {
        let s = from + APART * i as f32;
        let (middle, right, up) = round(rail, s, LIFT);
        let along = rail.tangent(s);
        let radii = (HOOP - 0.035, HOOP + 0.035);
        hoop(
            &mut iron,
            middle,
            along,
            right,
            up,
            radii,
            0.045,
            TAU / 2.0,
            54,
        );
        let trough = rail.position(s);
        for side in [-1.0, 1.0] {
            let rim = trough + right * (side * 0.93) - up * 0.10;
            iron.rod(
                rim,
                middle + (right * side * 0.86 - up * 0.51) * HOOP,
                0.028,
                8,
            );
        }
        for k in 0..LAMPS {
            let at = lamp(rail, from, i, k);
            let out = (at - middle).normalize_or(Vec3::Y);
            lamps.bead(0.082, at - out * 0.075, Quat::IDENTITY);
            let stands = Quat::from_rotation_arc(Vec3::Y, -out);
            gilt.turned(
                &[
                    (0.0, -0.05),
                    (0.052, -0.05),
                    (0.060, -0.01),
                    (0.040, 0.012),
                    (0.058, 0.030),
                ],
                10,
                at,
                stands,
            );
            if i + 1 < hoops {
                // One to the next hoop's lamp on either side of it: triangles all the way round.
                for (on, hue) in [(0, (k + i) % 3), (LAMPS - 1, (k + 2 * i) % 3)] {
                    let next = lamp(rail, from, i + 1, (k + on) % LAMPS);
                    let way = (next - at).normalize_or(Vec3::Y);
                    let (a, b) = (at + way * 0.10, next - way * 0.10);
                    glasses[hue as usize].rod(a, b, 0.017, 7);
                    for (end, back) in [(a, way), (b, -way)] {
                        gilt.rod(end - back * 0.05, end + back * 0.045, 0.024, 7);
                    }
                }
            }
        }
    }
    add_batch(scene, iron, metals.iron, "star-hoops", false);
    gilt.spawn(
        scene,
        metals.gilt,
        "star-bosses",
        crate::interact::spec::Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    );
    let lit = add_glass(scene, lamps, glass([1.0, 0.72, 0.38], 1.5), "star-lamps");
    let hues = [[0.05, 0.55, 1.0], [0.50, 0.16, 1.0], [0.06, 0.95, 0.72]];
    let rods = (glasses.into_iter().zip(hues))
        .map(|(parts, hue)| add_glass(scene, parts, glass(hue, 0.85), "star-glass"))
        .collect::<Vec<_>>();

    // The night over the cloud, and the sea under it.
    let plunge = PLUNGE * length;
    let through = rail.position(plunge);
    let mut heavens = sky::Heavens::new(scene, ctx, through)?;
    let deep = through.with_y(rail.position(length).y - 14.0);
    let sea = water::add(scene, deep, through.y);
    let school = School::new();
    let mut fish = Vec::new();
    let mut stars = Vec::new();
    // Round the trough on either side of the cloud, and further off.
    let under = rail.position(0.68 * length);
    let over = rail.position(0.33 * length);
    for (k, (at, wide, colours)) in [
        (under, 5.2, SILVER),
        (under - Vec3::Y * 1.5, 8.5, GOLD),
        (under + Vec3::Y * 2.0, 13.0, SILVER),
        (under - Vec3::Y * 4.0, 19.0, BLUE),
    ]
    .into_iter()
    .enumerate()
    {
        let k = k as f32;
        let shoal = Shoal {
            round: [
                at.extend(wide).to_array(),
                [2.4 + 0.5 * k, 2.6, 1.3 + k * 0.8, 3.4 + k],
                [1.6, 0.26 + 0.05 * k, 1.0 + k, 2.4],
            ],
            colours,
        };
        fish.push(school.fish(scene, &shoal));
    }
    for (k, wide) in [6.0, 15.0, 34.0].into_iter().enumerate() {
        let k = k as f32;
        let shoal = Shoal {
            round: [
                (over + Vec3::Y * (1.0 + 2.0 * k)).extend(wide).to_array(),
                [5.5 + 2.0 * k, 2.8, 1.6 + 3.0 * k, 4.0 + 2.0 * k],
                [2.0 + k, 0.3, 4.0 + k, 2.4 + 1.2 * k],
            ],
            colours: SILVER,
        };
        stars.push(school.streaks(scene, &shoal));
    }

    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    let surface = through.y;
    Ok(Some(Box::new(move |scene: &mut Scene, time: f32| {
        let at = (scene.transform_mut(rider)).map_or(Vec3::ZERO, |t| t.position);
        // The eye is a little over the ride; the cloud closes over it.
        let wet = at.y + 0.3 < surface;
        heavens.light(scene, wet);
        let near = (1.0 - (at.y - surface).max(0.0) / 5.0).clamp(0.0, 1.0);
        heavens.dent(scene, at, 2.6 * near);
        for node in sea.iter().chain(&fish) {
            scene.set_visible(*node, wet);
        }
        for node in &stars {
            scene.set_visible(*node, !wet);
        }
        // A swell of light goes through the glass, one colour after the other, no faster than a breath.
        for (k, node) in rods.iter().enumerate() {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[1][0] = 0.32 * (time * 0.9 + k as f32 * TAU / 3.0).sin();
            }
        }
        if let Some(shader) = scene.shader_mut(lit) {
            shader.uniforms[1][0] = 0.12 * (time * 0.7).sin();
        }
    })))
}
