//! The popcorn machine: what it pops weighs nothing, so it hangs in the air like snow, until
//! somebody brings colour and all of it drops at once.

use relic::prelude::*;

use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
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

/// Builds the machine and the grains. Returns the grains, and the parts that belong to the film.
pub fn build(scene: &mut Scene, stuff: &Stuff) -> (NodeId, Vec<NodeId>) {
    let origin = Pose3::new(AT, Quat::from_rotation_y(-0.5));
    let red = stuff.paint(0xa52c20);
    let brass = stuff.metal(0xc79a4b, 0.3);
    let mut frame = Parts::new();
    // A cart with a glass case and a striped roof.
    frame
        .block(
            Vec3::new(0.7, 0.62, 0.5),
            0.03,
            Vec3::Y * 0.56,
            Quat::IDENTITY,
        )
        .block(
            Vec3::new(0.76, 0.05, 0.56),
            0.02,
            Vec3::Y * 0.89,
            Quat::IDENTITY,
        )
        .block(
            Vec3::new(0.76, 0.05, 0.56),
            0.02,
            Vec3::Y * 1.62,
            Quat::IDENTITY,
        )
        .turned(
            &[
                (0.36, 0.0),
                (0.3, 0.09),
                (0.16, 0.16),
                (0.05, 0.2),
                (0.001, 0.21),
            ],
            24,
            Vec3::Y * 1.64,
            Quat::IDENTITY,
        );
    let mut metal = Parts::new();
    for x in [-1.0_f32, 1.0] {
        for z in [-1.0_f32, 1.0] {
            let post = Vec3::new(x * 0.34, 0.0, z * 0.24);
            metal.rod(post + Vec3::Y * 0.9, post + Vec3::Y * 1.6, 0.011, 8);
        }
        metal.ring(Vec3::new(x * 0.39, 0.3, 0.12), Vec3::X, 0.29, 0.014);
        for spoke in 0..4_u8 {
            let a = f32::from(spoke) * std::f32::consts::FRAC_PI_4;
            let way = Vec3::new(0.0, a.sin(), a.cos()) * 0.285;
            let hub = Vec3::new(x * 0.39, 0.3, 0.12);
            metal.rod(hub - way, hub + way, 0.007, 6);
        }
    }
    metal
        .turned(
            &[
                (0.001, 0.0),
                (0.1, 0.0),
                (0.13, 0.04),
                (0.13, 0.12),
                (0.122, 0.12),
                (0.12, 0.045),
            ],
            24,
            Vec3::new(0.0, 1.3, 0.0),
            Quat::IDENTITY,
        )
        .rod(
            Vec3::new(0.0, 1.42, 0.0),
            Vec3::new(0.0, 1.6, 0.0),
            0.008,
            8,
        )
        .rod(
            Vec3::new(-0.36, 0.78, 0.3),
            Vec3::new(0.36, 0.78, 0.3),
            0.013,
            10,
        );
    let mut glass = Parts::new();
    for (x, z, turn) in [
        (0.0, 0.24, 0.0),
        (0.0, -0.24, std::f32::consts::PI),
        (0.34, 0.0, std::f32::consts::FRAC_PI_2),
        (-0.34, 0.0, -std::f32::consts::FRAC_PI_2),
    ] {
        let turn = Quat::from_rotation_y(turn);
        let wide = if x == 0.0 { 0.68 } else { 0.48 };
        glass.card(
            Vec3::new(x, 1.25, z),
            turn * Vec3::X * wide,
            Vec3::Y * 0.7,
            [0.0, 0.0, 1.0, 1.0],
        );
    }
    let pane = plain(0xdfe8ea, 0.06, 0.0)
        .with_opacity(0.14)
        .with_double_sided(true);
    let nodes = vec![
        frame.spawn(scene, red, "corn-cart", origin),
        metal.spawn(scene, brass, "corn-brass", origin),
        glass.spawn(scene, pane, "corn-glass", origin),
    ];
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
    let corn = scene.add_instanced_mesh(
        InstancedMesh::from_matrices(
            Geometry::custom(grain.mesh()),
            stuff.matt(0xf6e2a6),
            matrices,
        )
        .with_name("corn")
        .with_cast_shadow(false)
        .with_frustum_culled(false),
    );
    (corn, nodes)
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
