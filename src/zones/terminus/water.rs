//! What there is in the air of Terminus with the diamond, on the first visit: it is water, and somebody
//! lives in it. A shoal comes up over the rim, goes once round the station and through the bars into the
//! first slide, and parts round whoever swims in its way. Bubbles rise from between the setts.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::depths::{self, Depths};
use super::jelly::Jellies;
use super::plan::{HIGH, MIDDLE, ROUND, THROUGH, arch};
use super::set::Set;
use super::state::{Terminus, ease};
use crate::assets::register;
use crate::interact::kit::Parts;
use crate::zones::cinema::hash;

/// Fish in the shoal, and seconds each takes from the rim to the slide.
const FISH: usize = 230;
const SWIMS: f32 = 26.0;
/// Pieces the way of the shoal is measured in.
const WAY: usize = 160;
/// How much of the way there are fish on.
const SHOAL: f32 = 0.90;
/// Bubbles, where they come from, and how high they get.
const BUBBLES: usize = 150;
const VENTS: usize = 9;
const RISE: f32 = 13.0;
/// How many of them come from the ring while it pulls at somebody's hands, and how high those get.
const TRAIL: usize = 16;
const TRAILS: f32 = 1.5;
/// How many come up past whoever swims off the setts.
const SWIMMER: usize = 18;
/// Seconds in which it all comes and goes with the diamond.
const COMES: f32 = 1.2;

/// Everything that swims.
pub struct Water {
    group: NodeId,
    /// The fish, and the tails of all of them.
    fish: [NodeId; 2],
    bubbles: NodeId,
    jellies: Jellies,
    depths: Depths,
    way: Vec<Vec3>,
    /// How much of it is there, and the clock when it was last seen to.
    there: f32,
    then: f32,
}

/// The way of the shoal, `0.0` below the rim and `1.0` well inside the slide.
fn way() -> Vec<Vec3> {
    let round =
        |turn: f32, out: f32, y: f32| MIDDLE + Vec3::new(turn.cos() * out, y, turn.sin() * out);
    let mouth = arch(0) + Vec3::Y * HIGH;
    let through = THROUGH[0];
    let points = vec![
        round(0.75, ROUND + 6.0, -5.0),
        round(0.95, ROUND + 1.8, 0.8),
        round(1.35, 8.6, 3.0),
        round(2.2, 6.4, 3.4),
        round(3.2, 5.6, 2.6),
        round(4.4, 5.2, 2.2),
        round(5.5, 5.0, 3.0),
        round(6.6, 4.8, 4.6),
        round(7.8, 3.8, 6.2),
        mouth - through * 3.0 + Vec3::Y * 0.3,
        // They nose at it, and go on over it into the room behind: the bore is left to whoever swims.
        mouth - through * 0.75,
        mouth - through * 0.15 + Vec3::Y * 1.15,
        mouth + through * 1.0 + Vec3::Y * 1.65,
        mouth + through * 2.5 + Vec3::Y * 1.2,
    ];
    let curve = CatmullRomCurve::new(points);
    (0..=WAY)
        .map(|k| curve.point_at(k as f32 / WAY as f32))
        .collect()
}

/// Where the picture of a fish goes over from its body to its fins.
const FINS: f32 = 0.90;
/// Where the tail is joined on, from the middle of the fish.
const ROOT: f32 = 0.27;

/// A fish as long as a hand, looking along `-Z`, without its tail: the middle of it is one metre long.
fn fish() -> Parts {
    let mut parts = Parts::new();
    parts.sheet(12, 11, |u, v| {
        let a = -u * TAU;
        // Blunt at the nose, deepest behind the gills, and thin where the tail begins.
        let r = (v * PI * 0.94 + 0.04).sin().max(0.0).powf(0.72) * (1.0 - 0.55 * v * v);
        // A keel under the belly.
        let keel = if a.sin() < 0.0 { 1.0 } else { 0.88 };
        let at = Vec3::new(
            a.cos() * r * 0.085,
            a.sin() * r * 0.185 * keel,
            -0.5 + v * 0.80,
        );
        (at, [u, v * (FINS - 0.02)])
    });
    let picture = |t: f32, along: f32| [t, FINS + 0.02 + along * (0.97 - FINS)];
    for flip in [false, true] {
        let way = |u: f32| if flip { 1.0 - u } else { u };
        // On its back, under it, and one at either side.
        parts.sheet(5, 3, |u, v| {
            let u = way(u);
            let high = 0.13 * (1.0 - u).powf(0.6) * (u * 7.0).min(1.0);
            let y = 0.155 - 0.05 * u + v * high;
            (
                Vec3::new(0.0, y, -0.18 + u * 0.36 + v * 0.10),
                picture(u, v),
            )
        });
        parts.sheet(3, 2, |u, v| {
            let u = way(u);
            let y = -0.13 + 0.04 * u - v * 0.09 * (1.0 - u);
            (Vec3::new(0.0, y, 0.02 + u * 0.16 + v * 0.08), picture(u, v))
        });
        for side in [-1.0, 1.0] {
            parts.sheet(3, 3, |u, v| {
                let u = way(u);
                let at = Vec3::new(
                    side * (0.070 + 0.075 * v),
                    -0.045 - 0.05 * v + 0.045 * (u - 0.5) * (1.0 - 0.6 * v),
                    -0.17 + 0.16 * v + 0.05 * u,
                );
                (at, picture(u, v))
            });
        }
    }
    parts
}

/// Its tail, from where it is joined on: it bends a little more to the end.
fn tail() -> Parts {
    let mut parts = Parts::new();
    for flip in [false, true] {
        parts.sheet(8, 5, |u, v| {
            let x = (if flip { 1.0 - u } else { u } - 0.5) * 2.0;
            let high = 0.034 + 0.19 * v.powf(1.3);
            let back = v * (0.13 + 0.15 * x * x);
            (
                Vec3::new(0.0, x * high, back),
                [u, FINS + 0.02 + v * (0.97 - FINS)],
            )
        });
    }
    parts
}

/// What a fish looks like: round it once from its left flank under its belly, and from nose to tail.
fn scales() -> Texture2D {
    const WIDE: u32 = 256;
    const LONG: u32 = 512;
    let mut texels = Vec::with_capacity((WIDE * LONG * 4) as usize);
    let step = |from: f32, to: f32, x: f32| ease((x - from) / (to - from));
    for y in 0..LONG {
        for x in 0..WIDE {
            let (u, v) = (x as f32 / WIDE as f32, y as f32 / LONG as f32);
            // How high on the fish it is, from its keel to its back.
            let high = -(u * TAU).sin();
            let colour = if v > FINS {
                let rays = 0.75 + 0.25 * (u * TAU * 11.0).sin();
                Vec3::new(0.22, 0.36, 0.42) * rays
            } else {
                let v = v / FINS;
                let (back, flank, belly) = (
                    Vec3::new(0.035, 0.085, 0.115),
                    Vec3::new(0.34, 0.50, 0.57),
                    Vec3::new(0.70, 0.80, 0.80),
                );
                let wavy = high + 0.05 * (v * 40.0).sin();
                let mut c = belly
                    .lerp(flank, step(-0.75, -0.25, wavy))
                    .lerp(back, step(0.25, 0.62, wavy));
                // Scales, a band along the middle of either flank, and bars over the back.
                let row = (u * 44.0).floor();
                let scale = ((v * 60.0 + 0.5 * (row % 2.0)).fract() - 0.5).abs();
                c *= 0.84 + 0.32 * scale;
                c = c.lerp(
                    Vec3::new(0.60, 0.50, 0.24),
                    0.34 * (-((high - 0.12) * 9.0).powi(2)).exp(),
                );
                c *= 1.0 - 0.62 * step(-0.05, 0.4, high) * step(0.55, 0.9, (v * 34.0).sin());
                // The gills, and the eye.
                let gill = (v - 0.225 - 0.035 * (1.0 - high * high)).abs();
                c *= 1.0
                    - 0.7
                        * (1.0 - step(0.004, 0.013, gill))
                        * step(-0.8, -0.5, high)
                        * (1.0 - step(0.4, 0.6, high));
                for side in [0.555_f32, 0.945] {
                    let off = Vec2::new((u - side) * 1.25, (v - 0.105) * 1.0).length();
                    c = c.lerp(Vec3::new(0.78, 0.66, 0.34), 1.0 - step(0.034, 0.041, off));
                    c = c.lerp(Vec3::splat(0.004), 1.0 - step(0.019, 0.025, off));
                }
                c
            };
            let byte = |c: f32| (c.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
            texels.extend([byte(colour.x), byte(colour.y), byte(colour.z), 255]);
        }
    }
    Texture2D::from_rgba8(WIDE, LONG, texels)
}

impl Water {
    /// `lantern` is where the flame of the landing's lantern is.
    pub fn new(set: &mut Set<'_>, lantern: Vec3) -> Self {
        let depths = Depths::new(set, lantern);
        let scene = &mut *set.scene;
        let group = scene.add_group("terminus-water", Transform::default());
        let coat = register(scene, &scales());
        let silver = StandardMaterial::new([1.0, 1.0, 1.0], 0.35, 0.30)
            .with_albedo_map(coat)
            .with_clearcoat(0.5, 0.18)
            .with_emissive(0.03)
            .with_rim(0.0);
        let air = StandardMaterial::new([0.55, 0.85, 1.0], 0.0, 0.04)
            .with_emissive(0.06)
            .with_clearcoat(1.0, 0.03)
            .with_rim(1.0)
            .transparent(0.24);
        let mut many = |parts: Parts, skin: StandardMaterial, count: usize, name: &str| {
            let node = scene.add_instanced_mesh(
                InstancedMesh::new(Geometry::custom(parts.mesh()), skin, count)
                    .with_name(name)
                    .with_cast_shadow(false)
                    .with_pickable(false)
                    .with_frustum_culled(false),
            );
            scene.graph_mut().set_parent(node, Some(group));
            node
        };
        let shoal = [(fish(), "water-fish"), (tail(), "water-tails")]
            .map(|(parts, name)| many(parts, silver, FISH, name));
        let mut ball = Parts::new();
        ball.bead(1.0, Vec3::ZERO, Quat::IDENTITY);
        let bubbles = many(ball, air, BUBBLES, "water-bubbles");
        // No two are quite the same colour.
        for node in shoal {
            if let Some(shoal) = scene.instanced_mesh_mut(node) {
                for k in 0..FISH {
                    let roll = |salt: u32| hash(k as u32, 720 + salt);
                    let warm = roll(0);
                    let bright = 0.72 + 0.42 * roll(1);
                    let tint = [0.86 + 0.18 * warm, 1.0, 1.12 - 0.20 * warm];
                    shoal.set_color_at(k, tint.map(|c| c * bright));
                }
            }
        }
        let jellies = Jellies::new(scene, group);
        scene.set_visible(group, false);
        Self {
            group,
            fish: shoal,
            bubbles,
            jellies,
            depths,
            way: way(),
            there: 0.0,
            then: 0.0,
        }
    }

    /// Lets it come or go. Returns how much of the water there is.
    pub fn flows(&mut self, now: &Terminus, time: f32) -> f32 {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        // It is gone as soon as the goggles are off: what they show is not here.
        self.there = if now.lit == 0 && now.beside {
            (self.there + dt / COMES).min(1.0)
        } else {
            0.0
        };
        ease(self.there)
    }

    /// Moves what is in it. The light of the place has to be there already: it changes that.
    pub fn show(&self, scene: &mut Scene, now: &Terminus, time: f32) {
        let there = ease(self.there);
        let wants = there > 0.0;
        scene.set_visible(self.group, wants);
        self.depths.show(scene, there, time);
        self.jellies.show(scene, there, &now.touched, now.time);
        if !wants {
            return;
        }
        let way = &self.way;
        let on = |s: f32| {
            let at = s.clamp(0.0, 1.0) * WAY as f32;
            let k = (at as usize).min(WAY - 1);
            way.get(k)
                .copied()
                .unwrap_or(MIDDLE)
                .lerp(way.get(k + 1).copied().unwrap_or(MIDDLE), at - k as f32)
        };
        for (tails, node) in [false, true].into_iter().zip(self.fish) {
            let Some(shoal) = scene.instanced_mesh_mut(node) else {
                continue;
            };
            shoal.refit_matrices(|index, matrix| {
                let roll = |salt: u32| hash(index as u32, 700 + salt);
                let s = (time / SWIMS + roll(0) * SHOAL).fract();
                // Close together at both ends, and where the slide begins.
                let loose = ease(s * 6.0) * (1.0 - 0.86 * ease((s - 0.52) / 0.24));
                let swirl = roll(1) * TAU + time * (0.25 + 0.3 * roll(2));
                let out = Vec3::new(swirl.cos(), swirl.sin() * 0.7, (swirl * 0.8).sin());
                let at = on(s) + out * (0.35 + 1.25 * roll(3)) * loose;
                let away = depths::parts(at, now.eye, there);
                // Whoever is given way to is looked past.
                let ahead = (on(s + 0.012) - on(s - 0.004)).normalize_or(Vec3::Z) + away * 0.35;
                let ahead = ahead.normalize_or(Vec3::Z);
                let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
                let turn = Quat::from_mat3(&relic::glam::Mat3::from_cols(
                    right,
                    right.cross(ahead),
                    -ahead,
                ));
                // The tail comes after the body, and further.
                let beat = time * (6.0 + 2.0 * roll(6)) + roll(4) * TAU;
                let wags = Quat::from_rotation_y(0.13 * beat.sin());
                let size =
                    (0.17 + 0.17 * roll(5)) * there * ease(s * 20.0) * ease((1.0 - s) * 14.0);
                let body = Mat4::from_scale_rotation_translation(
                    Vec3::splat(size.max(1e-4)),
                    turn * wags,
                    at + away,
                );
                *matrix = if tails {
                    let sweeps = Quat::from_rotation_y(0.52 * (beat - 1.1).sin());
                    body * Mat4::from_rotation_translation(sweeps, Vec3::Z * ROOT)
                } else {
                    body
                };
            });
        }
        if let Some(bubbles) = scene.instanced_mesh_mut(self.bubbles) {
            let swims = now.feet.map_or(0.0, |feet| ease((feet.y - 0.25) / 0.5));
            bubbles.refit_matrices(|index, matrix| {
                let roll = |salt: u32| hash(index as u32, 760 + salt);
                if let (true, true, Some(feet)) = (
                    (TRAIL..TRAIL + SWIMMER).contains(&index),
                    swims > 0.0,
                    now.feet,
                ) {
                    // Whoever is off the setts sees by what comes up past them that they are.
                    let up = (time * (0.20 + 0.10 * roll(1)) + roll(2)).fract();
                    let off = Vec2::from_angle(roll(3) * TAU + time * 0.3)
                        * (0.45 + 0.75 * roll(5) + 0.15 * up);
                    let at = feet + Vec3::new(off.x, -0.5 + up * 3.4, off.y);
                    let size =
                        (0.005 + 0.013 * roll(4)) * ease(up * 8.0) * ease((1.0 - up) * 5.0) * swims;
                    *matrix = Mat4::from_scale_rotation_translation(
                        Vec3::splat((size * there).max(1e-4)),
                        Quat::IDENTITY,
                        at,
                    );
                    return;
                }
                if let (true, Some(ring)) = (index < TRAIL && now.pulls(), now.carried) {
                    let up = (time * (0.55 + 0.25 * roll(1)) + roll(2)).fract();
                    let off = Vec2::from_angle(roll(3) * TAU + time * 0.4) * (0.30 + 0.12 * up);
                    let at = ring + Vec3::new(off.x, 0.05 + up * TRAILS, off.y);
                    let size = (0.006 + 0.012 * roll(4)) * ease((1.0 - up) * 5.0);
                    *matrix = Mat4::from_scale_rotation_translation(
                        Vec3::splat((size * there).max(1e-4)),
                        Quat::IDENTITY,
                        at,
                    );
                    return;
                }
                let vent = hash((index % VENTS) as u32, 790);
                let far =
                    (1.5 + 9.0 * hash((index % VENTS) as u32, 791)) * Vec2::from_angle(vent * TAU);
                let up = (time * (0.05 + 0.025 * roll(1)) + roll(2)).fract();
                let sway = Vec2::from_angle(time * 0.9 + roll(3) * TAU) * (0.05 + 0.5 * up);
                let at = MIDDLE + Vec3::new(far.x + sway.x, up * RISE, far.y + sway.y);
                // They grow as they rise.
                let size =
                    (0.012 + 0.045 * roll(4) * roll(4)) * (0.6 + up) * ease((1.0 - up) * 8.0);
                *matrix = Mat4::from_scale_rotation_translation(
                    Vec3::splat((size * there).max(1e-4)),
                    Quat::IDENTITY,
                    at,
                );
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shoal keeps off the setts, comes to the mouth and goes by it, and not into it.
    #[test]
    fn the_shoal_shows_the_way() {
        let way = way();
        let mouth = arch(0) + Vec3::Y * HIGH;
        assert!(way.iter().any(|at| at.distance(mouth) < 0.9));
        for at in &way {
            let out = (*at - MIDDLE).with_y(0.0).length();
            assert!(out > ROUND || at.y > 1.2, "{at} is under the setts");
        }
        let last = way.last().expect("a way");
        assert!((*last - mouth).dot(THROUGH[0]) > 2.0);
        for at in &way {
            let off = *at - mouth;
            let on = off.dot(THROUGH[0]);
            assert!(on < 0.0 || (off - THROUGH[0] * on).length() > 1.0, "{at}");
        }
    }
}
