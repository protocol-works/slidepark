//! What there is in the air of Terminus with the diamond, on the first visit: it is water, and somebody
//! lives in it. A shoal comes up over the rim, goes once round the station and through the bars into the
//! first slide, bubbles rise from between the setts, and jellyfish as large as parasols hang over it all.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::plan::{HIGH, MIDDLE, ROUND, THROUGH, arch};
use super::set::Set;
use super::state::{Terminus, ease};
use crate::interact::kit::Parts;
use crate::neon::{Neon, Shape, Turns};
use crate::zones::cinema::hash;

/// Fish in the shoal, and seconds each takes from the rim to the slide.
const FISH: usize = 170;
const SWIMS: f32 = 26.0;
/// Pieces the way of the shoal is measured in.
const WAY: usize = 160;
/// How much of the way there are fish on.
const SHOAL: f32 = 0.62;
/// Bubbles, where they come from, and how high they get.
const BUBBLES: usize = 150;
const VENTS: usize = 9;
const RISE: f32 = 13.0;
/// Seconds in which it all comes and goes with the diamond.
const COMES: f32 = 1.2;

/// The jellyfish: where they hang from the middle of the round, how large they are and their colour
/// round the wheel.
const JELLIES: [(Vec3, f32, f32); 6] = [
    (Vec3::new(4.6, 7.4, -5.2), 1.15, 0.66),
    (Vec3::new(-2.6, 9.6, 2.4), 1.7, 0.92),
    (Vec3::new(7.4, 11.2, 5.6), 1.35, 0.02),
    (Vec3::new(-9.0, 13.6, -9.4), 2.2, 0.70),
    (Vec3::new(1.4, 5.6, 7.6), 0.7, 0.96),
    (Vec3::new(17.5, 9.0, -13.0), 2.6, 0.05),
];

/// One jellyfish.
struct Jelly {
    group: NodeId,
    at: Vec3,
}

/// Everything that swims.
pub struct Water {
    group: NodeId,
    fish: NodeId,
    bubbles: NodeId,
    jellies: Vec<Jelly>,
    neon: Neon,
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
        mouth - through * 0.4,
        mouth + through * 2.4 - Vec3::Y * 0.5,
        mouth + through * 5.0 - Vec3::Y * 2.0,
    ];
    let curve = CatmullRomCurve::new(points);
    (0..=WAY)
        .map(|k| curve.point_at(k as f32 / WAY as f32))
        .collect()
}

/// A fish as long as a hand, looking along `-Z`: the middle of it is one metre long.
fn fish() -> Parts {
    let mut parts = Parts::new();
    parts.sheet(8, 7, |u, v| {
        let a = -u * TAU;
        let r = (v * PI).sin().max(0.0).powf(0.7) * (1.0 - 0.35 * v);
        let at = Vec3::new(a.cos() * r * 0.085, a.sin() * r * 0.19, -0.5 + v * 0.86);
        (at, [u, v])
    });
    for side in [false, true] {
        // The tail, and the fin on its back.
        parts.sheet(2, 1, |u, v| {
            let u = if side { 1.0 - u } else { u };
            let y = (u - 0.5) * (0.06 + 0.36 * v);
            (
                Vec3::new(0.0, y, 0.30 + v * (0.14 + 0.16 * (u - 0.5).abs() * 2.0)),
                [u, v],
            )
        });
        parts.sheet(2, 1, |u, v| {
            let u = if side { 1.0 - u } else { u };
            let at = Vec3::new(
                0.0,
                0.15 + v * 0.11 * (1.0 - u),
                -0.12 + u * 0.32 + v * 0.10,
            );
            (at, [u, v])
        });
    }
    parts
}

/// The bell of a jellyfish, one metre in radius, its rim at the origin.
fn bell() -> Parts {
    let mut parts = Parts::new();
    parts.sheet(40, 10, |u, v| {
        let a = u * TAU;
        // Scalloped at the rim.
        let lobes = 1.0 + 0.05 * (1.0 - v) * (a * 10.0).cos();
        let up = v * FRAC_PI_2;
        let r = up.cos().max(0.0).powf(0.8) * lobes * (1.0 - 0.10 * (1.0 - v).powi(3));
        let y = up.sin() * 0.74 - 0.10 * (1.0 - v).powi(3);
        (Vec3::new(a.cos() * r, y, a.sin() * r), [u * 10.0, v])
    });
    parts
}

/// What glows in one: ribs in its bell, its rim, a flower at its heart, and threads that hang from it.
fn threads(hue: f32) -> Shape {
    let mut shape = Shape::default();
    let on = |a: f32, up: f32, k: f32| {
        let r = (up * FRAC_PI_2).cos().max(0.0).powf(0.8) * k;
        Vec3::new(a.cos() * r, (up * FRAC_PI_2).sin() * 0.74 * k, a.sin() * r)
    };
    for k in 0..20 {
        let a = k as f32 / 20.0 * TAU;
        let rib: Vec<Vec3> = (0..=7)
            .map(|j| on(a, j as f32 / 7.0 * 0.86, 0.985))
            .collect();
        if k % 2 == 0 {
            shape.tube(&rib, hue, hue + 0.12);
        }
        let long = 1.5 + 1.3 * hash(k, 41);
        let hangs: Vec<Vec3> = (0..=16)
            .map(|j| {
                let t = j as f32 / 16.0;
                let sway = 0.20 * t * (t * 6.0 + k as f32 * 0.5).sin();
                Vec3::new(
                    a.cos() * (0.93 - 0.35 * t) + sway,
                    -0.08 - long * t,
                    a.sin() * (0.93 - 0.35 * t) + sway * 0.7,
                )
            })
            .collect();
        shape.tube(&hangs, hue + 0.02, hue + 0.16);
    }
    let rim: Vec<Vec3> = (0..=60)
        .map(|k| {
            let a = k as f32 / 60.0 * TAU;
            let r = 0.90 * (1.0 + 0.05 * (a * 10.0).cos());
            Vec3::new(a.cos() * r, -0.10, a.sin() * r)
        })
        .collect();
    shape.tube(&rim, hue + 0.05, hue + 0.05);
    for k in 0..4 {
        let turn = k as f32 / 4.0 * TAU;
        let middle = Vec3::new(turn.cos(), 0.0, turn.sin()) * 0.24 + Vec3::Y * 0.44;
        let loops: Vec<Vec3> = (0..=14)
            .map(|j| {
                let a = j as f32 / 14.0 * TAU;
                middle + Vec3::new(a.cos() * 0.17, 0.0, a.sin() * 0.17)
            })
            .collect();
        shape.tube(&loops, hue + 0.2, hue + 0.2);
    }
    shape
}

impl Water {
    pub fn new(set: &mut Set<'_>) -> Self {
        let scene = &mut *set.scene;
        let group = scene.add_group("terminus-water", Transform::default());
        let silver = StandardMaterial::new([0.95, 0.62, 0.30], 0.75, 0.22)
            .with_emissive(0.16)
            .with_rim(0.5);
        let air = StandardMaterial::new([0.55, 0.85, 1.0], 0.0, 0.04)
            .with_emissive(0.10)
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
        let shoal = many(fish(), silver, FISH, "water-fish");
        let mut ball = Parts::new();
        ball.bead(1.0, Vec3::ZERO, Quat::IDENTITY);
        let bubbles = many(ball, air, BUBBLES, "water-bubbles");
        let mut neon = Neon::default();
        let bell = Geometry::custom(bell().mesh());
        let jellies = (JELLIES.into_iter().enumerate())
            .map(|(k, (off, size, hue))| {
                let at = MIDDLE + off;
                let place = Transform::from_translation(at).with_scale(Vec3::splat(size));
                let jelly = scene.add_group("water-jelly", place);
                scene.graph_mut().set_parent(jelly, Some(group));
                let [r, g, b, _] = crate::neon::hue(hue);
                let pale = |c: f32| 0.35 + 0.65 * c;
                let mut glass = StandardMaterial::new([pale(r), pale(g), pale(b)], 0.0, 0.10)
                    .with_emissive(0.34)
                    .with_clearcoat(1.0, 0.05)
                    .with_rim(1.2)
                    .transparent(0.46);
                glass.double_sided = true;
                let skin = scene.add(
                    Mesh::new(bell.clone(), glass)
                        .with_name("water-bell")
                        .with_cast_shadow(false)
                        .with_pickable(false),
                );
                scene.graph_mut().set_parent(skin, Some(jelly));
                let shape = threads(hue);
                let turns = Turns {
                    round: Vec3::Y,
                    seconds: if k % 2 == 0 { 84.0 } else { -70.0 },
                };
                let lines = neon.hang(scene, &shape, 0.011, Transform::default(), turns);
                scene.graph_mut().set_parent(lines, Some(jelly));
                neon.shine(scene, &shape, 1, 9.0 * size, 11.0);
                Jelly { group: jelly, at }
            })
            .collect();
        scene.set_visible(group, false);
        Self {
            group,
            fish: shoal,
            bubbles,
            jellies,
            neon,
            way: way(),
            there: 0.0,
            then: 0.0,
        }
    }

    pub fn show(&mut self, scene: &mut Scene, now: &Terminus, time: f32) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        let wants = now.lit == 0 && now.beside;
        let there = if wants { 1.0 } else { 0.0 };
        // It is gone as soon as the goggles are off: what they show is not here.
        self.there = if wants {
            (self.there + dt / COMES).min(1.0)
        } else {
            0.0
        };
        scene.set_visible(self.group, wants);
        self.neon.run(scene, time, there);
        if !wants {
            return;
        }
        let there = ease(self.there);
        let way = &self.way;
        let on = |s: f32| {
            let at = s.clamp(0.0, 1.0) * WAY as f32;
            let k = (at as usize).min(WAY - 1);
            way.get(k)
                .copied()
                .unwrap_or(MIDDLE)
                .lerp(way.get(k + 1).copied().unwrap_or(MIDDLE), at - k as f32)
        };
        if let Some(shoal) = scene.instanced_mesh_mut(self.fish) {
            shoal.refit_matrices(|index, matrix| {
                let roll = |salt: u32| hash(index as u32, 700 + salt);
                let s = (time / SWIMS + roll(0) * SHOAL).fract();
                // Close together at both ends, and where the slide begins.
                let loose = ease(s * 6.0) * (1.0 - 0.86 * ease((s - 0.52) / 0.24));
                let swirl = roll(1) * TAU + time * (0.25 + 0.3 * roll(2));
                let out = Vec3::new(swirl.cos(), swirl.sin() * 0.7, (swirl * 0.8).sin());
                let at = on(s) + out * (0.35 + 1.25 * roll(3)) * loose;
                let ahead = (on(s + 0.012) - on(s - 0.004)).normalize_or(Vec3::Z);
                let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
                let turn = Quat::from_mat3(&relic::glam::Mat3::from_cols(
                    right,
                    right.cross(ahead),
                    -ahead,
                ));
                let wags = Quat::from_rotation_y(0.22 * (time * 7.0 + roll(4) * TAU).sin());
                let size =
                    (0.17 + 0.17 * roll(5)) * there * ease(s * 20.0) * ease((1.0 - s) * 14.0);
                *matrix = Mat4::from_scale_rotation_translation(
                    Vec3::splat(size.max(1e-4)),
                    turn * wags,
                    at,
                );
            });
        }
        if let Some(bubbles) = scene.instanced_mesh_mut(self.bubbles) {
            bubbles.refit_matrices(|index, matrix| {
                let roll = |salt: u32| hash(index as u32, 760 + salt);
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
        for (k, (jelly, (_, size, _))) in self.jellies.iter().zip(JELLIES).enumerate() {
            let Some(place) = scene.transform_mut(jelly.group) else {
                continue;
            };
            let own = time * TAU / (5.6 + size * 1.3) + k as f32 * 1.7;
            let beats = own.sin();
            place.position = jelly.at
                + Vec3::new(
                    (own * 0.23).sin() * 0.9,
                    0.35 * (own - 1.1).sin(),
                    (own * 0.19).cos() * 0.9,
                );
            place.scale = Vec3::new(1.0 - 0.08 * beats, 1.0 + 0.12 * beats, 1.0 - 0.08 * beats)
                * size
                * (0.4 + 0.6 * there);
            place.rotation = Quat::from_rotation_z(0.12 * (own * 0.31).sin());
        }
        self.neon.follow(scene);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shoal keeps off the setts, and is in the slide when it is gone.
    #[test]
    fn the_shoal_shows_the_way() {
        let way = way();
        let mouth = arch(0) + Vec3::Y * HIGH;
        assert!(way.iter().any(|at| at.distance(mouth) < 0.6));
        for at in &way {
            let out = (*at - MIDDLE).with_y(0.0).length();
            assert!(out > ROUND || at.y > 1.2, "{at} is under the setts");
        }
        let last = way.last().expect("a way");
        assert!((*last - mouth).dot(THROUGH[0]) > 3.0);
    }
}
