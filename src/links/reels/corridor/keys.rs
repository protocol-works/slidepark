//! The last of the hotel, where its corridor goes round again: two rails of brass with the keys of
//! all its rooms, which hang level and swing in the wind of the trolley before it gets to them.

use relic::prelude::*;

use super::super::line::Line;
use crate::interact::kit::Parts;
use crate::interact::things::Stuff;
use crate::links::meshkit::{hash1, smooth};

/// Where the rails run: from and to along the straight, how high, and how far to either side.
const RAILS: (f32, f32) = (62.0, 69.9);
const HIGH: f32 = 0.585;
const SIDE: f32 = 0.47;
/// How far apart the keys are, and how many hang on a rail.
const APART: f32 = 0.27;
const COUNT: usize = 27;

/// One key on its hook.
#[derive(Clone, Copy, Debug)]
struct Key {
    /// Its hook, in the axes of the straight.
    at: Vec3,
    /// How far it is turned about its own string, and how it swings.
    spin: f32,
    whim: f32,
}

impl Key {
    /// How far it swings along the ride and across it, for a rider at `x`: not at all until the wind
    /// of the trolley reaches it, some metres ahead, and then less and less.
    fn swings(&self, x: f32) -> Vec2 {
        let since = x + 5.5 + self.whim * 0.8 - self.at.x;
        let most = 0.62 * smooth(0.0, 1.6, since) * (-0.17 * since.max(0.0)).exp();
        let beat = 1.75 + 0.5 * self.whim;
        Vec2::new(
            most * (since * beat).sin(),
            most * 0.35 * (since * beat * 0.8 + self.whim * 9.0).sin(),
        )
    }

    fn place(&self, line: &Line, x: f32) -> Mat4 {
        let swing = self.swings(x);
        let hook = line.transform(self.at);
        let turn = hook.rotation
            * Quat::from_rotation_z(swing.x)
            * Quat::from_rotation_x(swing.y)
            * Quat::from_rotation_y(self.spin);
        Mat4::from_rotation_translation(turn, hook.position)
    }
}

/// All of them.
pub(super) struct Keys {
    keys: Vec<Key>,
    /// What is brass of them, and their tags.
    nodes: [NodeId; 2],
}

impl Keys {
    pub(super) fn new(scene: &mut Scene, stuff: &Stuff, line: &Line) -> Self {
        let keys = hang();
        line.stand(
            scene,
            rails().mesh(),
            stuff.metal(0xb08a48, 0.3),
            "corridor-key-rails",
        );
        let mut many = |parts: Parts, look: StandardMaterial| {
            scene.add_instanced_mesh(
                InstancedMesh::new(Geometry::custom(parts.mesh()), look, keys.len())
                    .with_name("corridor-keys")
                    .with_cast_shadow(false)
                    .with_pickable(false)
                    .with_frustum_culled(false),
            )
        };
        let nodes = [
            many(key(), stuff.metal(0xc9a45c, 0.28)),
            many(tag(), stuff.paint(0x9c2420)),
        ];
        for x in [64.0, 67.6] {
            let at = line.transform(Vec3::new(x, 0.25, 0.0)).position;
            scene.add_point_light(PointLight::new(at, 0xffd8a0, 1.5, 3.4));
        }
        let keys = Self { keys, nodes };
        keys.step(scene, line, 0.0);
        keys
    }

    /// With the rider at `x` metres along the straight.
    pub(super) fn step(&self, scene: &mut Scene, line: &Line, x: f32) {
        for node in self.nodes {
            // Nobody sees them from further back: the corridor turns between.
            let near = x > 30.0;
            scene.set_visible(node, near);
            if let Some(mesh) = scene.instanced_mesh_mut(node).filter(|_| near) {
                mesh.refit_matrices(|i, matrix| {
                    if let Some(key) = self.keys.get(i) {
                        *matrix = key.place(line, x);
                    }
                });
            }
        }
    }
}

/// Every key where it hangs. Here and there one is missing: somebody is in.
fn hang() -> Vec<Key> {
    let mut keys = Vec::with_capacity(COUNT * 2);
    for i in 0..COUNT as u32 {
        for (side, salt) in [(-1.0_f32, 0), (1.0, 1)] {
            let seed = i * 2 + salt;
            if hash1(seed, 141) < 0.12 {
                continue;
            }
            keys.push(Key {
                at: Vec3::new(RAILS.0 + 0.45 + i as f32 * APART, HIGH - 0.012, side * SIDE),
                spin: (hash1(seed, 142) - 0.5) * 1.6,
                whim: hash1(seed, 143),
            });
        }
    }
    keys
}

/// The rails, and the brackets that go up into the ceiling.
fn rails() -> Parts {
    let mut parts = Parts::new();
    let v = Vec3::new;
    for side in [-1.0_f32, 1.0] {
        let z = side * SIDE;
        let mut x = RAILS.0;
        while x < RAILS.1 - 0.05 {
            let next = (x + 1.3).min(RAILS.1);
            parts.rod(v(x, HIGH, z), v(next, HIGH, z), 0.0085, 10);
            parts.rod(v(x, HIGH, z), v(x, HIGH + 0.8, z * 1.05), 0.0065, 8);
            parts.egg(v(0.016, 0.016, 0.016), v(x, HIGH, z), Quat::IDENTITY);
            x = next;
        }
    }
    parts
}

/// A key that hangs from the origin: its hook, its bow, its shank and its bit.
fn key() -> Parts {
    let mut parts = Parts::new();
    let v = Vec3::new;
    parts.ring(v(0.0, -0.002, 0.0), Vec3::X, 0.014, 0.0022);
    parts.ring(v(0.0, -0.034, 0.0), Vec3::Z, 0.019, 0.0040);
    parts.rod(v(0.0, -0.052, 0.0), v(0.0, -0.128, 0.0), 0.0046, 8);
    parts.egg(
        v(0.0072, 0.0050, 0.0072),
        v(0.0, -0.060, 0.0),
        Quat::IDENTITY,
    );
    parts.cuboid(
        v(0.026, 0.0085, 0.0045),
        v(0.014, -0.106, 0.0),
        Quat::IDENTITY,
    );
    parts.cuboid(
        v(0.021, 0.0085, 0.0045),
        v(0.012, -0.121, 0.0),
        Quat::IDENTITY,
    );
    parts
}

/// The tag that goes with it, on a ring of its own: a drop of red enamel as long as a thumb.
fn tag() -> Parts {
    let mut parts = Parts::new();
    parts.turned(
        &[
            (0.0, 0.0),
            (0.017, 0.006),
            (0.024, 0.022),
            (0.021, 0.042),
            (0.010, 0.066),
            (0.0035, 0.078),
            (0.0, 0.080),
        ],
        14,
        Vec3::new(-0.017, -0.128, 0.022),
        Quat::from_rotation_x(-0.10),
    );
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    /// However they swing, they stay over the rider's shoulders and inside the tube.
    #[test]
    fn no_key_touches_anybody() {
        let reach = (key().mesh().vertices.iter().chain(&tag().mesh().vertices))
            .map(|v| Vec3::from(v.pos).length())
            .fold(0.0, f32::max);
        for key in hang() {
            assert!(key.at.x < RAILS.1, "{key:?}");
            assert!(Vec2::new(key.at.y - 0.27, key.at.z).length() - reach > 0.33);
            for i in 0..400 {
                let swing = key.swings(50.0 + i as f32 * 0.05);
                assert!(swing.length() < 0.65);
            }
        }
    }
}
