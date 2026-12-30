//! What the rider sits on: a porter's luggage trolley. It stands waiting on the long straight, goes
//! along with whoever slides onto it, and stays behind at the end. It is level all the way, and the
//! one thing in the picture that never turns into something else.

use relic::prelude::*;

use super::line::{Follow, GROUND, Line};
use super::luggage;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;
use crate::links::meshkit::hash1;
use crate::zone::{BuildCtx, BuildResult};

/// The top of its boards, from the middle of the tube.
pub(super) const DECK: f32 = -0.56;
/// How far it reaches behind and in front of the rider, and half its width.
const BACK: f32 = 0.75;
pub(super) const FRONT: f32 = 2.02;
const HALF: f32 = 0.47;
/// Over how many metres it takes up the rider's pace, and loses it again.
const HITCH: f32 = 0.9;

/// The trolley, and where along the straight it waits and where it stays behind.
pub(super) struct Trolley {
    node: Group,
    /// The one lamp that lights it, which goes along.
    lamp: usize,
    waits: f32,
    stays: f32,
}

/// The greater of `a` and `b`, rounded off where they are within `soft` of each other.
fn least_kink(a: f32, b: f32, soft: f32) -> f32 {
    let h = (soft - (a - b).abs()).max(0.0) / soft;
    a.max(b) + h * h * soft * 0.25
}

/// Where the trolley is when the rider is at `x`.
fn place(x: f32, waits: f32, stays: f32) -> f32 {
    -least_kink(-least_kink(x, waits, HITCH), -stays, HITCH)
}

impl Trolley {
    /// Builds it, waiting `waits` metres along the straight; it goes no further than `stays`.
    pub(super) fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        (waits, stays): (f32, f32),
    ) -> BuildResult<Self> {
        let stuff = Stuff::new(ctx, scene);
        let node = scene.add_group("trolley", Transform::from_translation(Vec3::ZERO));
        let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
        for (parts, material, name) in [
            (boards(), stuff.timber(0x8a6844), "trolley-boards"),
            (frame(), stuff.metal(0x4d4842, 0.38), "trolley-iron"),
            (handle(), stuff.metal(0xc6a25e, 0.22), "trolley-handle"),
            (tyres(), stuff.matt(0x1c1a18), "trolley-tyres"),
        ] {
            let mesh = parts.mesh();
            scene.add_mesh_to(
                node,
                Mesh::new(Geometry::custom(mesh), material)
                    .with_name(name)
                    .with_position(origin.position)
                    .with_cast_shadow(false),
            );
        }
        luggage::load(scene, ctx, &stuff, node)?;
        let lamp = scene.add_point_light(PointLight::new(Vec3::ZERO, 0xfff0d8, 1.3, 3.2));
        Ok(Self {
            node,
            lamp,
            waits,
            stays,
        })
    }

    /// Lights it with a lamp of another colour and strength.
    pub(super) fn lit(self, scene: &mut Scene, color: u32, intensity: f32) -> Self {
        if let Some(lamp) = scene.point_lights_mut().get_mut(self.lamp) {
            *lamp = PointLight::new(lamp.position, color, intensity, lamp.range);
        }
        self
    }

    /// How far along it is with the rider at `x`.
    pub(super) fn along(&self, x: f32) -> f32 {
        place(x, self.waits, self.stays)
    }

    /// Puts it under the rider on a straight.
    pub(super) fn step(&self, scene: &mut Scene, line: &Line, follow: &Follow) {
        let x = self.along(follow.x);
        self.stand(scene, line.transform(Vec3::new(x, line.height(x), 0.0)));
    }

    /// Puts it at `place`: the middle of the tube, `X` ahead and `Z` to the right.
    pub(super) fn stand(&self, scene: &mut Scene, place: Transform) {
        if let Some(transform) = scene.transform_mut(self.node) {
            (transform.position, transform.rotation) = (place.position, place.rotation);
        }
        if let Some(lamp) = scene.point_lights_mut().get_mut(self.lamp) {
            lamp.position = place.position + place.rotation * Vec3::new(1.5, 0.75, 0.25);
        }
    }
}

/// Five old boards, none of them quite like the next.
fn boards() -> Parts {
    let mut parts = Parts::new();
    let wide = 2.0 * (HALF - 0.045) / 5.0;
    for i in 0..5_u32 {
        let z = (i as f32 - 2.0) * wide;
        let gap = 0.006 + 0.006 * hash1(i, 3);
        let sunk = 0.006 * hash1(i, 4);
        let long = FRONT + BACK - 0.1;
        // The grain runs along `u`, which on a box is its own first axis.
        parts.block(
            Vec3::new(long, 0.034, wide - gap),
            0.007,
            Vec3::new((FRONT - BACK) * 0.5, DECK - 0.017 - sunk, z),
            Quat::from_rotation_x(0.012 * (hash1(i, 5) - 0.5)),
        );
    }
    parts
}

/// The bar a porter pushes it by, across the front: something level to look over.
fn handle() -> Parts {
    let mut parts = Parts::new();
    let (x, top, z) = (FRONT - 0.06, DECK + 0.36, HALF - 0.05);
    parts.bent(
        &[
            Vec3::new(x, DECK, -z),
            Vec3::new(x, top - 0.09, -z),
            Vec3::new(x + 0.012, top - 0.025, -z + 0.025),
            Vec3::new(x + 0.02, top, -z + 0.09),
            Vec3::new(x + 0.02, top, z - 0.09),
            Vec3::new(x + 0.012, top - 0.025, z - 0.025),
            Vec3::new(x, top - 0.09, z),
            Vec3::new(x, DECK, z),
        ],
        0.0125,
        12,
    );
    for side in [-1.0_f32, 1.0] {
        parts.cone(
            Vec3::new(x, DECK, side * z),
            Vec3::new(x, DECK + 0.038, side * z),
            0.028,
            0.018,
            14,
        );
        // Turned brass ferrule collars along the uprights and top bar.
        parts.ring(
            Vec3::new(x, DECK + 0.042, side * z),
            Vec3::Y,
            0.017,
            0.0045,
        );
        parts.ring(
            Vec3::new(x + 0.02, top, side * (z - 0.12)),
            Vec3::Z,
            0.0155,
            0.004,
        );
    }
    parts
}

/// The iron round the boards, with its rivets, corner plates and rings, and what carries it.
fn frame() -> Parts {
    let mut parts = Parts::new();
    let turn = Quat::IDENTITY;
    let (high, thick) = (0.075, 0.02);
    let middle = (FRONT - BACK) * 0.5;
    let long = FRONT + BACK;
    let y = DECK - high * 0.5 + 0.012;
    for side in [-1.0_f32, 1.0] {
        parts.block(
            Vec3::new(long, high, thick),
            0.004,
            Vec3::new(middle, y, side * (HALF - thick * 0.5)),
            turn,
        );
    }
    for x in [-BACK + thick * 0.5, FRONT - thick * 0.5] {
        parts.block(
            Vec3::new(thick, high, 2.0 * HALF - 2.0 * thick),
            0.004,
            Vec3::new(x, y, 0.0),
            turn,
        );
    }
    let rivet = |parts: &mut Parts, at: Vec3| {
        parts.egg(Vec3::new(0.010, 0.006, 0.010), at, Quat::IDENTITY);
    };
    // A strap across the boards at the front, and a plate on each corner.
    parts.block(
        Vec3::new(0.05, 0.007, 2.0 * HALF - 0.05),
        0.002,
        Vec3::new(FRONT - 0.052, DECK + 0.004, 0.0),
        turn,
    );
    for i in 0..10_u32 {
        let z = (i as f32 - 4.5) * 0.085;
        rivet(&mut parts, Vec3::new(FRONT - 0.052, DECK + 0.009, z));
    }
    for side in [-1.0_f32, 1.0] {
        let z = side * (HALF - 0.09);
        parts.block(
            Vec3::new(0.24, 0.008, 0.15),
            0.002,
            Vec3::new(FRONT - 0.13, DECK + 0.006, z),
            turn,
        );
        for (dx, dz) in [(0.0, 0.045), (0.0, -0.045), (-0.09, 0.045), (-0.09, -0.045)] {
            rivet(
                &mut parts,
                Vec3::new(FRONT - 0.085 + dx, DECK + 0.011, z + dz),
            );
        }
        // A ring to pull it by, leaning on the frame.
        parts.ring(
            Vec3::new(FRONT - 0.13, DECK + 0.026, side * (HALF + 0.012)),
            Vec3::new(0.0, 0.35, side),
            0.042,
            0.0075,
        );
        parts.egg(
            Vec3::new(0.016, 0.016, 0.014),
            Vec3::new(FRONT - 0.13, DECK - 0.012, side * (HALF + 0.004)),
            turn,
        );
    }
    for x in [-0.45, 1.6] {
        parts.rod(
            Vec3::new(x, GROUND + 0.11, -0.3),
            Vec3::new(x, GROUND + 0.11, 0.3),
            0.014,
            10,
        );
        for side in [-1.0_f32, 1.0] {
            parts.block(
                Vec3::new(0.09, 0.14, 0.012),
                0.003,
                Vec3::new(x, DECK - 0.11, side * 0.24),
                turn,
            );
        }
    }
    parts
}

/// Its four small wheels.
fn tyres() -> Parts {
    let mut parts = Parts::new();
    for x in [-0.45, 1.6] {
        for side in [-1.0_f32, 1.0] {
            parts.turned(
                &[
                    (0.02, -0.024),
                    (0.082, -0.024),
                    (0.1, -0.012),
                    (0.1, 0.012),
                    (0.082, 0.024),
                    (0.02, 0.024),
                ],
                24,
                Vec3::new(x, GROUND + 0.105, side * 0.3),
                Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            );
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It waits, comes along, and stays behind, and nowhere does it start or stop with a jerk.
    #[test]
    fn the_trolley_never_jerks() {
        let at: Vec<f32> = (0..=700)
            .map(|i| place(-5.0 + i as f32 * 0.1, 2.0, 55.0))
            .collect();
        assert!((at[0] - 2.0).abs() < 1e-4 && (at[700] - 55.0).abs() < 1e-4);
        assert!((at[300] - 25.0).abs() < 1e-3);
        for w in at.windows(3) {
            assert!(w[1] >= w[0] - 1e-5);
            assert!((w[2] - 2.0 * w[1] + w[0]).abs() < 0.02);
        }
    }
}
