//! Things that come loose and float off, each in its own time: bricks, planks, windows out of the roof. They are
//! where they were built until then, and never quite still after it.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::path::axis;
use super::super::state::ease;
use crate::shared::Shared;

/// Where something is bound for.
#[derive(Clone, Copy, Debug)]
pub enum Bound {
    /// To this place, where it hangs in the air.
    Hangs(Vec3),
    /// Down on the ground, where it lies as it is turned there.
    Lies(Vec3, Quat),
    /// Out over the hill: so many metres along the way of the rails and so many from it, and there round it, from
    /// `turn` on, once in so many seconds.
    Rounds { out: f32, far: f32, turn: f32, seconds: f32 },
}

/// One of them.
#[derive(Clone, Copy, Debug)]
pub struct Loose {
    pub at: Vec3,
    pub turned: Quat,
    pub size: Vec3,
    /// What its size is once it is loose.
    pub after: Vec3,
    pub bound: Bound,
    /// Seconds after the car let go when it leaves, and how fast it goes at the most, in metres a second.
    pub from: f32,
    pub pace: f32,
    /// What it tumbles round, and how fast, in radians a second.
    pub round: Vec3,
    pub spins: f32,
    /// From `0.0` to `1.0`, and its own.
    pub own: f32,
}

impl Loose {
    /// Where it is bound for, as that is at `t`.
    fn goal(&self, t: f32) -> Vec3 {
        match self.bound {
            Bound::Hangs(at) | Bound::Lies(at, _) => at,
            Bound::Rounds { out, far, turn, seconds } => {
                let (sin, cos) = (turn + t * TAU / seconds).sin_cos();
                let at = axis(out) + Vec3::new(cos, sin, 0.0) * far;
                at.with_y(at.y.max(-0.4))
            }
        }
    }

    /// Seconds it is on its way: it sets out and arrives slowly.
    pub fn takes(&self) -> f32 {
        (self.at.distance(self.goal(self.from)) * 1.5 / self.pace).max(2.5)
    }

    /// Where it is `t` seconds after the car let go.
    pub fn place(&self, t: f32) -> Mat4 {
        let gone = t - self.from;
        if gone <= 0.0 {
            return Mat4::from_scale_rotation_translation(self.size, self.turned, self.at);
        }
        let k = ease(gone / self.takes());
        let size = self.size.lerp(self.after, ease(gone / 2.0));
        let spin = Quat::from_axis_angle(self.round, self.spins * (gone - 2.0 * (1.0 - (-gone * 0.5).exp())));
        let (turn, bob) = match self.bound {
            Bound::Lies(_, lies) => ((spin * self.turned).slerp(lies, k), 0.0),
            _ => (spin * self.turned, 0.05 * k * (t * (0.3 + 0.3 * self.own) + self.own * TAU).sin()),
        };
        let at = self.at.lerp(self.goal(t), k) + Vec3::Y * bob;
        Mat4::from_scale_rotation_translation(size, turn, at)
    }
}

/// Some of the same shape, and the mesh they are drawn with.
pub struct Flock {
    pub node: NodeId,
    all: Vec<Loose>,
    /// When the first of them leaves, and when they were last drawn.
    first: f32,
    drawn: Shared<f32>,
}

impl Flock {
    /// Adds `all` of them to the scene, each a little lighter or darker than the next. Nobody sees them yet.
    pub fn new(scene: &mut Scene, name: &str, (shape, look): (MeshData, StandardMaterial), all: Vec<Loose>, shades: f32) -> Self {
        let mut mesh = InstancedMesh::from_matrices(
            Geometry::custom(shape),
            look,
            all.iter().map(|one| one.place(0.0)),
        )
        .with_name(name)
        .with_cast_shadow(false)
        .with_pickable(false)
        .with_reflect_in_mirrors(false)
        .with_frustum_culled(false);
        for (i, one) in all.iter().enumerate() {
            let light = 1.0 + shades * ((one.own * 7.31).fract() - 0.5);
            mesh.set_color_at(i, [light, light * (1.0 - 0.3 * shades * (one.own - 0.5)), light]);
        }
        let node = scene.add_instanced_mesh(mesh);
        scene.set_visible(node, false);
        let first = all.iter().map(|one| one.from).fold(f32::MAX, f32::min);
        Self { node, all, first, drawn: Shared::new(first) }
    }

    /// Takes them to where they are `t` seconds after the car let go.
    pub fn draw(&self, scene: &mut Scene, t: f32) {
        let t = t.max(self.first);
        if self.drawn.replace(t) == t {
            return;
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.node) {
            mesh.refit_matrices(|index, matrix| {
                if let Some(one) = self.all.get(index) {
                    *matrix = one.place(t);
                }
            });
        }
    }
}
