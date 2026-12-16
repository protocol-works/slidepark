//! Weather on the buildings: a thin skin of streaks, soot and green laid just proud of a wall,
//! so the same clean brick or stone texture does not read as new.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::meshkit::Batch;
use super::Hour;
use super::glass::{OldGlass, add_glass, old_glass};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult};

/// Metres of wall one repeat of the stain texture covers.
const REPEAT: f32 = 26.0;

/// The stains collected for one scene.
#[derive(Default)]
pub(super) struct Weather {
    skin: Batch,
}

impl Weather {
    /// Stains a flat wall from `a` to `b` along its foot, `height` tall, facing `normal`.
    pub(super) fn wall(&mut self, a: Vec3, b: Vec3, height: f32, normal: Vec3) {
        let (a, b) = (a + normal * 0.025, b + normal * 0.025);
        let (u0, u1) = (a.x + a.z, a.x + a.z + (b - a).length());
        self.skin.quad(
            [a, b, b + Vec3::Y * height, a + Vec3::Y * height],
            [
                [u0 / REPEAT, 1.0],
                [u1 / REPEAT, 1.0],
                [u1 / REPEAT, 0.0],
                [u0 / REPEAT, 0.0],
            ],
            normal,
        );
    }

    /// Stains a round wall of `radius` standing at `foot`, `height` tall.
    pub(super) fn drum(&mut self, foot: Vec3, radius: f32, height: f32) {
        const SEGMENTS: u32 = 40;
        let radius = radius + 0.03;
        let repeats = (TAU * radius / REPEAT).round().max(1.0);
        for i in 0..SEGMENTS {
            let at = |j: u32| {
                let a = j as f32 / SEGMENTS as f32 * TAU;
                (
                    Vec3::new(a.cos(), 0.0, a.sin()),
                    j as f32 / SEGMENTS as f32 * repeats,
                )
            };
            let ((n0, u0), (n1, u1)) = (at(i), at(i + 1));
            let mid = foot + (n0 + n1).normalize() * radius;
            if super::portal::inside_mouth(mid) {
                continue;
            }
            self.skin.quad(
                [
                    foot + n1 * radius,
                    foot + n0 * radius,
                    foot + n0 * radius + Vec3::Y * height,
                    foot + n1 * radius + Vec3::Y * height,
                ],
                [[u1, 1.0], [u0, 1.0], [u0, 0.0], [u1, 0.0]],
                (n0 + n1).normalize(),
            );
        }
    }

    /// Adds the stains to the scene.
    pub(super) fn add(
        self,
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        hour: &Hour,
    ) -> BuildResult<()> {
        let stains = ctx.texture(scene, "ext_stains_albedo.png", TexKind::Color)?;
        let material = old_glass(
            hour,
            stains,
            OldGlass {
                glow: 0.0,
                dirt: 1.5,
                ..OldGlass::default()
            },
        );
        for mesh in self.skin.finish() {
            add_glass(scene, None, mesh, &material, "weather");
        }
        Ok(())
    }
}
