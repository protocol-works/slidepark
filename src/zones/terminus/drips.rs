//! Water that still drips from the hall on the second visit, all round whoever is there: it falls while time goes on,
//! and hangs in the air in beads as soon as that stands still. Nobody can look anywhere and not see it.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::plan::SHELTER;
use super::state::{Terminus, ease};
use crate::interact::kit::Parts;

/// How many there are, how far round somebody they fall and from how high, in metres, and how fast.
const DROPS: usize = 340;
const ROUND: f32 = 12.0;
const HIGH: f32 = 5.6;
const FALLS: f32 = 4.4;
/// How thick and how long a drop is drawn that falls, and how large a bead is that hangs.
const STREAK: (f32, f32) = (0.0028, 0.085);
const BEAD: f32 = 0.0125;
/// Seconds it takes to become one, and to go on.
const GATHERS: f32 = 0.22;
/// How near the edge of all that they are still small, so that none is there all of a sudden.
const EDGE: f32 = 1.4;
/// Half of what the roof of the shelter keeps dry, and what that of the tram does.
const DRY: Vec2 = Vec2::new(3.1, 2.75);
const TRAM: f32 = -1.7;

/// A number between nought and one that is always the same for `k`.
fn chance(k: usize, salt: f32) -> f32 {
    ((k as f32 * 12.9898 + salt).sin() * 43_758.547).rem_euclid(1.0)
}

/// Where drop `k` is at `time` round somebody at `eye`, and how much of it there is.
fn drop_at(k: usize, eye: Vec3, time: f32) -> (Vec3, f32) {
    // Each has its place on the setts, and is there again whenever somebody comes by.
    let near = |base: f32, eye: f32| {
        let off = (base * ROUND - eye).rem_euclid(ROUND) - ROUND * 0.5;
        (eye + off, ROUND * 0.5 - off.abs())
    };
    let (x, left) = near(chance(k, 1.7), eye.x);
    let (z, right) = near(chance(k, 4.1), eye.z);
    let y = HIGH - (time * FALLS + chance(k, 8.3) * HIGH).rem_euclid(HIGH);
    let off = (Vec2::new(x - SHELTER.x, z - SHELTER.z)).abs();
    let dry = off.x < DRY.x && off.y < DRY.y || x > TRAM;
    let there = ease(left.min(right).min(HIGH - y) / EDGE);
    (Vec3::new(x, y, z), if dry { 0.0 } else { there })
}

/// The drops.
pub struct Drips(NodeId);

impl Drips {
    pub fn new(scene: &mut Scene) -> Self {
        let mut bead = Parts::new();
        bead.sheet(8, 6, |u, v| {
            let (a, b) = (-u * TAU, (v - 0.5) * PI);
            let way = Vec3::new(a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
            (way, [u, v])
        });
        // They catch the light of every lamp there is, which nobody could afford: a little of it is their own.
        let water = StandardMaterial::from_hex(0xcfe2ea)
            .with_roughness(0.08)
            .with_emissive(0.20)
            .with_rim(0.9);
        Self(
            scene.add_instanced_mesh(
                InstancedMesh::new(Geometry::custom(bead.mesh()), water, DROPS)
                    .with_name("still-drips")
                    .with_cast_shadow(false)
                    .with_pickable(false)
                    .with_frustum_culled(false),
            ),
        )
    }

    pub fn show(&self, scene: &mut Scene, now: &Terminus) {
        let there = now.lit == 1;
        scene.set_visible(self.0, there);
        let Some(drops) = scene.instanced_mesh_mut(self.0).filter(|_| there) else {
            return;
        };
        let gathers = ease(now.since / GATHERS);
        let hangs = if now.stopped() {
            gathers
        } else {
            1.0 - gathers
        };
        drops.refit_matrices(|k, matrix| {
            let (at, there) = drop_at(k, now.eye, now.time);
            let bead = BEAD * (0.65 + 0.7 * chance(k, 6.6));
            let wide = STREAK.0 + (bead - STREAK.0) * hangs;
            let long = STREAK.1 + (bead * 1.3 - STREAK.1) * hangs;
            // None hangs right before one's eyes.
            let clear = ease((at.distance(now.eye) - 0.35) / 0.4);
            let size = Vec3::new(wide, long, wide) * (there * clear).max(1e-4);
            *matrix = Mat4::from_scale_rotation_translation(size, Quat::IDENTITY, at);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// There are some before everybody who stands on the setts, they fall while time does, stay where they are for
    /// whoever walks on, and none falls through a roof.
    #[test]
    fn they_fall_everywhere_but_under_a_roof() {
        for eye in [Vec3::new(-15.0, 1.6, 2.0), Vec3::new(-19.0, 1.6, 12.0)] {
            let all = |time: f32| (0..DROPS).map(move |k| drop_at(k, eye, time));
            let near = all(3.0).filter(|(at, there)| *there > 0.9 && at.distance(eye) < 4.0);
            assert!(near.count() > 20, "round {eye}");
            for k in 0..DROPS {
                let (at, there) = drop_at(k, eye, 3.0);
                let (walks, still) = drop_at(k, eye + Vec3::X * 0.02, 3.0);
                assert!(at.distance(walks) < 1e-3 || there.max(still) < 0.01, "{k}");
                let (falls, later) = drop_at(k, eye, 3.0 + 1.0 / 60.0);
                assert!(
                    falls.y < at.y || there.min(later) < 0.2 || at.y < 0.1,
                    "{k}"
                );
            }
        }
        assert!((0..DROPS).all(|k| {
            let (at, there) = drop_at(k, SHELTER + Vec3::Y * 1.6, 1.0);
            there == 0.0 || (at - SHELTER).x.abs() >= DRY.x || (at - SHELTER).z.abs() >= DRY.y
        }));
    }
}
