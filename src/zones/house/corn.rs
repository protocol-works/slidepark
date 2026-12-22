//! The popcorn machine: what it pops weighs nothing, so it hangs in the air like snow, until
//! somebody brings colour and all of it drops at once.

use relic::prelude::*;

use crate::interact::kit::Parts;
use crate::interact::things::Stuff;
use crate::zones::cinema::hash;

/// Grains in the air, or on the floor.
const GRAINS: usize = 170;
/// Where the machine stands.
pub const AT: Vec3 = Vec3::new(5.35, 0.0, -5.35);
/// What gives it colour, and what the colour of the cloud is told by.
pub const FOCUS: Vec3 = Vec3::new(5.35, 1.35, -5.35);
/// The box the cloud keeps to: clear of the walls, the stage and the way past.
const CLOUD: (Vec3, Vec3) = (Vec3::new(3.7, 1.0, -5.9), Vec3::new(6.7, 3.5, -4.3));
/// Half the size of a grain, and how much of its speed a bounce keeps.
const HALF: f32 = 0.017;
const BOUNCE: f32 = 0.42;

/// One grain.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Grain {
    at: Vec3,
    speed: Vec3,
}

/// All of them.
#[derive(Clone, Debug)]
pub struct Corn {
    grains: Vec<Grain>,
    time: f32,
}

/// Where grain `index` hangs when it weighs nothing, and drifts about.
fn haunt(index: usize, time: f32) -> Vec3 {
    let n = index as u32;
    let share = Vec3::new(hash(n, 301), hash(n, 302), hash(n, 303));
    let (low, high) = CLOUD;
    // Denser over the kettle it came from.
    let near = hash(n, 304);
    let at = (low + (high - low) * share).lerp(AT + Vec3::Y * 1.9, near * near * 0.75);
    let phase = hash(n, 305) * std::f32::consts::TAU;
    at + Vec3::new(
        (time * 0.23 + phase).sin() * 0.12,
        (time * 0.31 + phase * 1.7).sin() * 0.09,
        (time * 0.19 + phase * 2.3).cos() * 0.10,
    )
}

impl Corn {
    /// All of it in the air.
    pub fn new() -> Self {
        let grains = (0..GRAINS)
            .map(|index| Grain {
                at: haunt(index, 0.0),
                speed: Vec3::ZERO,
            })
            .collect();
        Self { grains, time: 0.0 }
    }

    /// Moves on by `dt` seconds, with its weight or without. Returns how many hit the floor.
    pub fn step(&mut self, dt: f32, heavy: bool) -> usize {
        self.time += dt;
        let mut landed = 0;
        for (index, grain) in self.grains.iter_mut().enumerate() {
            if heavy {
                grain.speed.y -= 9.81 * dt;
                grain.at += grain.speed * dt;
                if grain.at.y < HALF {
                    grain.at.y = HALF;
                    if grain.speed.y < -0.6 {
                        landed += 1;
                        let n = index as u32;
                        // A grain is no ball: it jumps off to one side.
                        let kick = Vec2::from_angle(hash(n, 311) * std::f32::consts::TAU);
                        let up = -grain.speed.y * BOUNCE * (0.5 + 0.5 * hash(n, 312));
                        let out = kick * (0.25 * up.min(1.6));
                        grain.speed = Vec3::new(grain.speed.x + out.x, up, grain.speed.z + out.y);
                    } else {
                        grain.speed = Vec3::ZERO;
                    }
                }
                let (low, high) = CLOUD;
                grain.at.x = grain.at.x.clamp(low.x, high.x + 0.15);
                grain.at.z = grain.at.z.clamp(low.z - 0.1, high.z);
            } else {
                // Up again one after the other, slowly.
                let to = haunt(index, self.time) - grain.at;
                let keen = 0.5 + 1.1 * hash(index as u32, 306);
                grain.speed += (to * keen - grain.speed * 1.9) * dt;
                grain.at += grain.speed * dt;
            }
        }
        landed
    }

    /// The highest of them.
    #[cfg(test)]
    fn top(&self) -> f32 {
        self.grains.iter().fold(0.0, |top, g| top.max(g.at.y))
    }

    /// Puts every grain where it is in `node`.
    pub fn draw(&self, scene: &mut Scene, node: NodeId) {
        let Some(mesh) = scene.instanced_mesh_mut(node) else {
            return;
        };
        mesh.refit_matrices(|index, matrix| {
            if let Some(grain) = self.grains.get(index) {
                let n = index as f32;
                let turn = Quat::from_euler(
                    relic::glam::EulerRot::XYZ,
                    grain.at.y * 6.0 + n,
                    n * 2.4,
                    n * 1.3,
                );
                *matrix = Mat4::from_rotation_translation(turn, grain.at);
            }
        });
    }
}

/// Builds the grains.
pub fn build(scene: &mut Scene, stuff: &Stuff) -> NodeId {
    let mut grain = Parts::new();
    for (at, half) in [
        (Vec3::ZERO, 0.012_f32),
        (Vec3::new(0.009, 0.006, 0.0), 0.009),
        (Vec3::new(-0.007, 0.007, 0.006), 0.0095),
        (Vec3::new(0.0, -0.004, -0.009), 0.0085),
    ] {
        grain.add(
            &relic::core::sphere_mesh(half, 5, 7),
            Mat4::from_translation(at),
        );
    }
    let start = Corn::new();
    let matrices = (start.grains.iter())
        .map(|g| Mat4::from_translation(g.at))
        .collect::<Vec<Mat4>>();
    scene.add_instanced_mesh(
        InstancedMesh::from_matrices(
            Geometry::custom(grain.mesh()),
            stuff.matt(0xf6e2a6),
            matrices,
        )
        .with_name("corn")
        .with_cast_shadow(false)
        .with_frustum_culled(false),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_hangs_in_the_air_and_drops_at_once_and_rises_again() {
        let mut corn = Corn::new();
        let run = |corn: &mut Corn, seconds: f32, heavy: bool| {
            (0..(seconds * 60.0) as u32)
                .map(|_| corn.step(1.0 / 60.0, heavy))
                .sum::<usize>()
        };
        run(&mut corn, 5.0, false);
        assert!(corn.top() > 2.5);
        assert!(run(&mut corn, 4.0, true) >= GRAINS, "every grain is heard");
        assert!(corn.top() < 0.05, "{} still in the air", corn.top());
        run(&mut corn, 20.0, false);
        assert!(corn.top() > 2.5);
    }
}
