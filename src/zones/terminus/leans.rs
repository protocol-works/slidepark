//! What hangs at Terminus on the third visit, and which way: down is towards the tower for whoever has the
//! diamond on, and everything that is free to says so before they have found out.

use std::f32::consts::FRAC_PI_2;

use relic::glam::Mat3;
use relic::prelude::*;

use super::plan::MIDDLE;
use super::set::Set;
use super::state::{RING, Terminus};
use crate::interact::fall::Fall;
use crate::interact::film::{Acts, Drive};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// How fast things swing over to where down is now, how often they swing past it, and how long that takes.
const SETTLES: f32 = 1.5;
const SWINGS: f32 = 3.4;
const LASTS: f32 = 4.0;

/// The two lines of bunting: from where to where, in degrees round the middle, and how high.
const LINES: [(f32, f32, f32); 2] = [(32.0, 161.2, 6.3), (15.0, 124.5, 5.5)];
/// How far out they are made fast, how far they sag, and how many pennants there are on each.
const OUT: f32 = 11.9;
const SAGS: f32 = 1.15;
const EACH: usize = 26;
/// What they are of.
const CLOTH: [u32; 5] = [0xd8483a, 0xf0c040, 0x3f9c8c, 0xf0e8d8, 0x3a6ab0];

impl Terminus {
    /// How far things hang over towards the tower, `1.0` being all the way. They swing past it at first.
    pub fn tows(&self) -> f32 {
        if self.lit != 2 || self.since >= LASTS && !self.beside {
            return 0.0;
        }
        let t = self.since;
        let left = (-t * SETTLES).exp() * (t * SWINGS).cos();
        if self.beside { 1.0 - left } else { left }
    }

    /// Which way things hang.
    pub fn hangs(&self) -> Vec3 {
        let a = self.tows() * FRAC_PI_2;
        Vec3::new(0.0, -a.cos(), a.sin())
    }

    /// The turn from hanging down to hanging like that.
    pub fn hung_over(&self) -> Quat {
        Quat::from_rotation_x(-self.tows() * FRAC_PI_2)
    }

    /// The lifebuoy stands out from its post towards the tower.
    pub fn buoy_leans(&self, dt: f32, acts: &mut Acts) {
        if self.taken(RING) {
            return;
        }
        if self.since < LASTS {
            let home = super::props::buoy();
            let peg = home.position + Vec3::Y * 0.27;
            let turn = self.hung_over();
            let at = peg + turn * (home.position - peg);
            let pose = Pose3::new(at, turn * home.rotation);
            acts.drives.push((RING, Drive::To(pose)));
        } else if self.since - dt < LASTS && self.beside {
            // There it stays, and can be taken.
            acts.fall(RING, Fall::nowhere());
            acts.drives.push((RING, Drive::Free(Vec3::ZERO)));
        } else if self.since - dt < LASTS {
            acts.fall(RING, Fall::down(1.0));
            acts.drives.push((RING, Drive::Home));
        }
    }
}

/// The bunting.
pub struct Bunting {
    cloth: NodeId,
    line: NodeId,
}

/// Where point `t` of line `n` is when it hangs along `down`.
fn on(n: usize, t: f32, down: Vec3) -> Vec3 {
    let (from, to, high) = LINES[n % LINES.len()];
    let end = |turn: f32| {
        let a = turn.to_radians();
        MIDDLE + Vec3::new(a.cos() * OUT, high, a.sin() * OUT)
    };
    end(from).lerp(end(to), t) + down * (SAGS * 4.0 * t * (1.0 - t))
}

impl Bunting {
    pub fn new(set: &mut Set<'_>) -> Self {
        let mut pennant = Parts::new();
        for back in [false, true] {
            pennant.sheet(4, 6, |u, v| {
                let u = if back { 1.0 - u } else { u };
                // A long triangle with a hem, a little full: along the line is `+X`, and it hangs down.
                let half = 0.145 * (1.0 - v);
                let belly = 0.018 * (v * std::f32::consts::PI).sin();
                (
                    Vec3::new((u - 0.5) * 2.0 * half, -0.38 * v, belly),
                    [u * 0.3, v * 0.4],
                )
            });
        }
        let cloth = StandardMaterial::from_hex(0xffffff)
            .with_roughness(0.95)
            .with_sheen(0.3, 0.6, 0xffffff)
            .with_rim(0.0);
        let mut rod = Parts::new();
        rod.rod(Vec3::ZERO, Vec3::Y, 0.0055, 5);
        let hemp = StandardMaterial::from_hex(0x8c7a5c)
            .with_roughness(0.95)
            .with_rim(0.0);
        let mut many = |parts: Parts, skin, name: &str| {
            let count = EACH * LINES.len();
            let node = set.scene.add_instanced_mesh(
                InstancedMesh::new(Geometry::custom(parts.mesh()), skin, count)
                    .with_name(name)
                    .with_cast_shadow(false)
                    .with_receive_shadow(false)
                    .with_pickable(false)
                    .with_frustum_culled(false),
            );
            set.join(node, 1)
        };
        let node = many(pennant, cloth, "bunting-cloth");
        let line = many(rod, hemp, "bunting-line");
        if let Some(mesh) = set.scene.instanced_mesh_mut(node) {
            for k in 0..EACH * LINES.len() {
                mesh.set_color_at(k, StandardMaterial::from_hex(CLOTH[k % CLOTH.len()]).color);
            }
        }
        Self { cloth: node, line }
    }

    pub fn show(&self, scene: &mut Scene, now: &Terminus) {
        if now.lit == 0 || now.lit > 2 {
            // On the last night nothing is in the way of what comes down.
            for node in [self.cloth, self.line] {
                scene.set_visible(node, false);
            }
            return;
        }
        let down = now.hangs();
        for (node, cloth) in [(self.cloth, true), (self.line, false)] {
            scene.set_visible(node, true);
            let Some(mesh) = scene.instanced_mesh_mut(node) else {
                continue;
            };
            mesh.refit_matrices(|k, matrix| {
                let (n, k) = (k / EACH, k % EACH);
                let (a, b) = (k as f32 / EACH as f32, (k + 1) as f32 / EACH as f32);
                let (from, to) = (on(n, a, down), on(n, b, down));
                if !cloth {
                    *matrix = super::rig::between(from, to);
                    return;
                }
                let along = (to - from).normalize_or(Vec3::X);
                // A breath of wind goes along the line.
                let blows = 0.16 * (now.time * 1.7 + k as f32 * 0.55 + n as f32 * 2.0).sin();
                let low = (down - along * down.dot(along)).normalize_or(Vec3::NEG_Y);
                let low = Quat::from_axis_angle(along, blows) * low;
                let turn = Mat3::from_cols(along, -low, along.cross(-low));
                *matrix = Mat4::from_rotation_translation(
                    Quat::from_mat3(&turn),
                    from.lerp(to, 0.5),
                );
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything ends up hanging towards the tower, and back down again.
    #[test]
    fn down_is_where_the_tower_is() {
        let at = |beside, since| {
            let mut now = Terminus::default();
            (now.lit, now.beside, now.since) = (2, beside, since);
            now
        };
        assert!(at(false, 99.0).hangs().distance(Vec3::NEG_Y) < 1e-4);
        assert!(at(true, 9.0).hangs().distance(Vec3::Z) < 1e-2);
        assert!(at(true, 0.0).hangs().distance(Vec3::NEG_Y) < 1e-4);
        assert!(at(false, 0.0).hangs().distance(Vec3::Z) < 1e-4);
        assert!(at(false, 3.99).tows().abs() < 0.01);
    }

    /// The bunting is over everybody's heads.
    #[test]
    fn nobody_walks_into_the_bunting() {
        for down in [Vec3::NEG_Y, Vec3::Z] {
            for n in 0..LINES.len() {
                for k in 0..=20 {
                    assert!(on(n, k as f32 / 20.0, down).y > 4.0);
                }
            }
        }
    }
}
