//! A string of lamps along the edge of the deck. Its posts are clamped to the rail, the rail stands
//! on the slab, and so does whoever jumps on the loose boards: every landing runs along the string
//! both ways, and one lamp after the other dips and swings.

use relic::prelude::*;

use super::super::deck::{EDGE, GAP, TOP};
use super::super::kit::{Batch, smooth, wire};
use super::super::{Set, lamps, pipes};
use super::MIDDLE;
use crate::interact::kit::Parts;

/// How many lamps there are, how far apart, and where the first is.
const LAMPS: usize = 12;
const APART: f32 = 1.42;
const FIRST: f32 = -10.9;
/// Where the string hangs, how high at the posts, and how far it sags between two of them.
const LINE: f32 = EDGE - 0.21;
const HIGH: f32 = TOP + 2.28;
const SAGS: f32 = 0.40;
/// The posts along the rail.
const POSTS: [f32; 5] = [-11.75, -6.9, GAP.0 - 0.08, GAP.1 + 0.08, 5.35];
/// How fast a knock runs along the string, and how many of them are kept track of.
const RUNS: f32 = 5.2;
const KNOCKS: usize = 4;

/// Along the deck, where lamp `k` hangs.
fn lamp(k: usize) -> f32 {
    FIRST + APART * k as f32
}

/// The string at rest, `z` along the deck: its height, and how far it is from a post, `0.0..=1.0`.
fn rest(z: f32) -> (f32, f32) {
    POSTS
        .windows(2)
        .find(|p| (p[0]..=p[1]).contains(&z))
        .map_or((HIGH, 0.0), |p| {
            let long = p[1] - p[0];
            let u = (z - p[0]) / long;
            let free = 4.0 * u * (1.0 - u);
            (HIGH - SAGS * (long / 4.85).powi(2) * free, free)
        })
}

/// A lamp on the string: how far down it is and how fast, how far it swings along the deck and how
/// fast, and the same out over the hall.
#[derive(Clone, Copy, Default)]
struct Bob {
    down: f32,
    falls: f32,
    swing: f32,
    turns: f32,
    veer: f32,
    veers: f32,
}

/// Air that something large takes along: where that is, and how fast it goes.
pub type Gust = (Vec3, Vec3);
/// How near one has to be to feel it, and what it does to a lamp.
const FEELS: f32 = 1.9;
const STIRS: f32 = 3.4;

/// The string in the scene.
#[derive(Default)]
pub struct Festoon {
    bones: Vec<NodeId>,
    bobs: [Bob; LAMPS],
    /// Knocks on their way: how far each has come and how hard it is.
    knocks: [(f32, f32); KNOCKS],
    next: usize,
}

impl Festoon {
    /// Moves it by `dt` seconds. `knock` is how hard the boards were landed on just now, `air` what
    /// goes by.
    pub fn step(&mut self, scene: &mut Scene, dt: f32, knock: f32, air: &[Gust]) {
        if knock > 0.05 {
            self.knocks[self.next] = (0.0, knock);
            self.next = (self.next + 1) % KNOCKS;
        }
        for (gone, hard) in &mut self.knocks {
            let before = *gone;
            *gone += RUNS * dt;
            for (k, bob) in self.bobs.iter_mut().enumerate() {
                let far = (lamp(k) - MIDDLE).abs();
                if (before..*gone).contains(&far) {
                    let left = *hard * (1.0 - far / 22.0);
                    bob.falls += 5.0 * left;
                    bob.turns += (lamp(k) - MIDDLE).signum() * 5.0 * left;
                }
            }
        }
        let steps = ((dt / 0.005).ceil() as usize).clamp(1, 50);
        let h = dt / steps as f32;
        for (k, bob) in self.bobs.iter_mut().enumerate() {
            // Pushed away from what comes by, and drawn along after it.
            let own = Vec3::new(LINE, rest(lamp(k)).0, lamp(k));
            let mut blown = Vec3::ZERO;
            for (at, goes) in air {
                let off = (own - *at) * Vec3::new(0.7, 0.5, 0.45);
                let near = (-(off.length() / FEELS).powi(2)).exp();
                let goes = goes.clamp_length_max(3.0);
                let aside = (own - *at).with_y(0.0).normalize_or(Vec3::NEG_X);
                blown += (goes + aside * (0.7 * goes.length())) * (near * STIRS);
            }
            for _ in 0..steps {
                bob.falls += (-bob.down * 74.0 - bob.falls * 1.7) * h;
                bob.down += bob.falls * h;
                bob.turns += (blown.z - bob.swing * 30.0 - bob.turns * 0.8) * h;
                bob.swing += bob.turns * h;
                bob.veers += (blown.x - bob.veer * 27.0 - bob.veers * 0.7) * h;
                bob.veer += bob.veers * h;
            }
            let Some(t) = self.bones.get(k).and_then(|n| scene.transform_mut(*n)) else {
                continue;
            };
            let (high, free) = rest(lamp(k));
            let at = Vec3::new(LINE, high - bob.down * (0.35 + 0.65 * free), lamp(k));
            t.position = at;
            t.rotation = Quat::from_rotation_x(-bob.swing) * Quat::from_rotation_z(bob.veer);
        }
    }
}

/// Builds it: posts, wire, lamps and the light they give.
pub fn build(set: &mut Set<'_, '_>) -> Festoon {
    let mut posts = Batch::new();
    for z in POSTS {
        let foot = Vec3::new(EDGE - 0.14, TOP, z);
        posts.rod(foot, foot.with_y(HIGH + 0.04), 0.024, 12);
        for y in [0.50_f32, 1.0] {
            posts.block(
                Vec3::new(0.09, 0.055, 0.075),
                0.010,
                foot + Vec3::new(0.025, y, 0.0),
                Quat::IDENTITY,
            );
        }
        posts.rod(foot.with_y(HIGH), Vec3::new(LINE, HIGH, z), 0.0055, 8);
    }
    set.detail(posts, set.mats.galv, "deck-rail");

    // One bone to every lamp, where its holder grips the wire, and one that never moves.
    let bones: Vec<NodeId> = (0..=LAMPS)
        .map(|k| {
            let at = if k < LAMPS {
                Vec3::new(LINE, rest(lamp(k)).0, lamp(k))
            } else {
                Vec3::ZERO
            };
            set.scene.add_group(
                "festoon-bone",
                Transform {
                    position: at,
                    ..Transform::IDENTITY
                },
            )
        })
        .collect();
    let binds = (0..=LAMPS).map(|k| {
        Mat4::from_translation(if k < LAMPS {
            -Vec3::new(LINE, rest(lamp(k)).0, lamp(k))
        } else {
            Vec3::ZERO
        })
    });
    let skeleton = Skeleton::new(bones.clone(), binds.collect());

    let line: Vec<Vec3> = (0..=96)
        .map(|k| {
            let z = POSTS[0] + (POSTS[4] - POSTS[0]) * k as f32 / 96.0;
            Vec3::new(LINE, rest(z).0, z)
        })
        .collect();
    let mut black = Batch::new();
    black.add(&wire(&line, 0.0080, 5), Mat4::IDENTITY);
    // The wire comes first in the mesh: from here on it is holders.
    let cable = wire(&line, 0.0080, 5).vertices.len();
    let mut bright = Batch::new();
    for k in 0..LAMPS {
        let at = Vec3::new(LINE, rest(lamp(k)).0, lamp(k));
        let mut holder = Parts::new();
        holder
            .rod(at + Vec3::Y * 0.014, at - Vec3::Y * 0.030, 0.015, 9)
            .cone(at - Vec3::Y * 0.030, at - Vec3::Y * 0.072, 0.015, 0.023, 10);
        black.parts(holder);
        let globe = Mat4::from_scale_rotation_translation(
            Vec3::new(0.044, 0.052, 0.044),
            Quat::IDENTITY,
            at - Vec3::Y * 0.112,
        );
        bright.add(&sphere_mesh(1.0, 8, 14), globe);
    }
    for (batch, look, name) in [
        (black, set.stuff.matt(0x17181a), "festoon"),
        (
            bright,
            StandardMaterial::emissive_hex(0xffb868, 1.9),
            "festoon-bulbs",
        ),
    ] {
        let mesh = pipes::whole(batch);
        let (mut bones, mut weights) = (Vec::new(), Vec::new());
        for (n, v) in mesh.vertices.iter().enumerate() {
            let z = v.pos[2];
            if name == "festoon" && n < cable {
                // The wire goes with the two lamps it runs between, less the nearer a post is.
                let f = ((z - FIRST) / APART).clamp(0.0, (LAMPS - 1) as f32);
                let from = (f as usize).min(LAMPS - 2);
                let w = f - from as f32;
                let goes = smooth(0.0, 0.35, rest(z).1);
                bones.push([from as u16, from as u16 + 1, LAMPS as u16, 0]);
                weights.push([(1.0 - w) * goes, w * goes, 1.0 - goes, 0.0]);
            } else {
                let k = ((z - FIRST) / APART).round().clamp(0.0, (LAMPS - 1) as f32);
                bones.push([k as u16, 0, 0, 0]);
                weights.push([1.0, 0.0, 0.0, 0.0]);
            }
        }
        set.scene.add_skinned_mesh(
            SkinnedMesh::new(mesh, bones, weights, skeleton.clone(), look)
                .with_name(name)
                .with_cast_shadow(false)
                .with_pickable(false),
        );
    }
    // Every other one stands for two.
    for k in (0..LAMPS).step_by(2) {
        let at = Vec3::new(LINE, rest(lamp(k)).0 - 0.16, lamp(k) + APART * 0.5);
        set.baked
            .points
            .push(PointLight::new(at, lamps::HALOGEN, 4.5, 6.5));
    }
    Festoon {
        bones,
        ..Festoon::default()
    }
}

#[cfg(test)]
mod check {
    use super::*;

    /// A landing reaches the near lamps first and the far ones later, all of them dip, and they
    /// come to rest again.
    #[test]
    fn the_wave_runs_along_the_string() {
        let mut scene = Scene::new();
        let mut string = Festoon {
            bones: (0..LAMPS)
                .map(|_| scene.add_group("bone", Transform::IDENTITY))
                .collect(),
            ..Festoon::default()
        };
        let mut first = [f32::INFINITY; LAMPS];
        let mut deepest = [0.0_f32; LAMPS];
        for frame in 0..60 * 12 {
            let knock = if frame == 0 { 0.9 } else { 0.0 };
            string.step(&mut scene, 1.0 / 60.0, knock, &[]);
            for (k, bob) in string.bobs.iter().enumerate() {
                if bob.down > 0.08 && first[k].is_infinite() {
                    first[k] = frame as f32 / 60.0;
                }
                deepest[k] = deepest[k].max(bob.down);
            }
        }
        for (k, deep) in deepest.iter().enumerate() {
            assert!((0.05..0.80).contains(deep), "lamp {k} goes down by {deep}");
            assert!(string.bobs[k].down.abs() < 0.01, "lamp {k} never rests");
            assert!(string.bobs[k].swing.abs() < 0.10, "lamp {k} never hangs");
        }
        assert!(first[0] > first[4] + 0.8, "{first:?}");
    }

    /// What goes by takes the lamps along with it, the near ones most, and not for long.
    #[test]
    fn they_sway_after_her() {
        let mut scene = Scene::new();
        let mut string = Festoon::default();
        let mut most = [0.0_f32; LAMPS];
        for frame in 0..60 * 20 {
            let z = -14.0 + 2.0 * frame as f32 / 60.0;
            let goes = Vec3::Z * if z < 0.0 { 2.0 } else { 0.0 };
            let air = [(Vec3::new(-8.6, HIGH, z.min(0.0)), goes)];
            string.step(&mut scene, 1.0 / 60.0, 0.0, &air);
            for (most, bob) in most.iter_mut().zip(&string.bobs) {
                *most = most.max(bob.swing.hypot(bob.veer));
            }
        }
        assert!(most[3] > 0.08 && most[3] < 0.5, "{most:?}");
        assert!(most[LAMPS - 1] < most[3] * 0.5, "{most:?}");
        assert!(
            string.bobs.iter().all(|b| b.swing.abs() < 0.06),
            "still swinging"
        );
    }

    /// It hangs out of reach of anybody on the deck, and over the rail.
    #[test]
    fn it_hangs_over_peoples_heads() {
        for k in 0..LAMPS {
            assert!(rest(lamp(k)).0 - 0.15 > TOP + 1.66, "lamp {k}");
            assert!(lamp(k) < POSTS[4], "lamp {k} hangs past the last post");
        }
    }
}
