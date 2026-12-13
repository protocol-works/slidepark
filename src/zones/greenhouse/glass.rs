//! The glazing: a couple of thousand panes, merged into a few meshes.
//!
//! Every pane picks one cell of a 4x4 atlas (`assets/greenhouse/glass.png`). The top half of
//! the atlas holds panes you can see through (dusty, streaked, cracked, broken); they are
//! alpha-blended and cast no shadow. The bottom half holds panes that are fogged, whitewashed
//! or grown over with algae; they are drawn opaque with a backlit glow and do cast shadows,
//! which is what breaks the low sun into shafts. Some panes are simply gone.

use std::f32::consts::PI;

use relic::prelude::*;

use crate::assets::TexKind;
use crate::zone::BuildResult;

use super::frame::{SILL_Y, TRANSOM_Y, gable_top, vault_point};
use super::geo::{Builder, Rng, noise2};
use super::slides::{EXIT_PORTAL_HALF, EXIT_PORTAL_TOP, roof_hole};
use super::{
    AISLE_TOP_Y, COL_X, EAVE_Y, Gh, HALF_L, HALF_W, PANE, SPRING_Y, VAULT_R, sun_direction,
};

/// What became of a pane.
enum Fate {
    Gone,
    Clear(usize),
    Fogged(usize),
}

/// Sorts panes into meshes by how they are drawn and how much sun is behind them.
struct Panes {
    clear: Builder,
    fogged_sun: Builder,
    fogged_shade: Builder,
    rng: Rng,
    sun: Vec3,
}

impl Panes {
    /// Decides a pane's fate from where it is: dirt gathers low down and in drifts, and panes
    /// go missing in clusters.
    fn fate(&mut self, center: Vec3, dirt: f32, loss: f32) -> Fate {
        let (hole, hole_r) = roof_hole();
        let from_hole = (center - hole).length();
        if from_hole < hole_r {
            return Fate::Gone;
        }
        let drift = noise2(
            center.x * 0.2 + center.y * 0.16,
            center.z * 0.2 + center.y * 0.13,
        );
        let patch = noise2(
            center.z * 0.11 + 40.0,
            center.x * 0.13 + center.y * 0.09 + 7.0,
        );
        let near_hole = (1.0 - (from_hole - hole_r) / 2.5).clamp(0.0, 1.0);
        if self.rng.f() < loss * (0.3 + 2.4 * (patch - 0.45).max(0.0)) + near_hole * 0.7 {
            return Fate::Gone;
        }
        // Fogged panes come in drifts rather than as a checkerboard.
        let threshold = 0.5 + (0.5 - dirt) * 0.7;
        if drift + self.rng.jitter(0.05) > threshold {
            Fate::Fogged(8 + self.rng.index(8))
        } else {
            // Broken cells are rarer than the rest.
            let cell = if self.rng.chance(0.07 + near_hole * 0.5) {
                4 + self.rng.index(2)
            } else {
                [0, 1, 2, 3, 6, 7, 0, 1, 0, 1][self.rng.index(10)]
            };
            Fate::Clear(cell)
        }
    }

    /// Adds the pane with corners `p` (in order around its edge) facing `normal`.
    fn pane(&mut self, p: [Vec3; 4], normal: Vec3, dirt: f32, loss: f32) {
        let center = (p[0] + p[1] + p[2] + p[3]) * 0.25;
        let (cell, target) = match self.fate(center, dirt, loss) {
            Fate::Gone => return,
            Fate::Clear(cell) => (cell, &mut self.clear),
            Fate::Fogged(cell) if normal.dot(self.sun) > 0.2 => (cell, &mut self.fogged_sun),
            Fate::Fogged(cell) => (cell, &mut self.fogged_shade),
        };
        let (cx, cy) = ((cell % 4) as f32, (cell / 4) as f32);
        let (u0, u1) = if self.rng.chance(0.5) {
            (0.01, 0.24)
        } else {
            (0.24, 0.01)
        };
        let uv = |u: f32, v: f32| Vec2::new(cx * 0.25 + u, cy * 0.25 + v);
        target.quad(
            p,
            [uv(u0, 0.24), uv(u1, 0.24), uv(u1, 0.01), uv(u0, 0.01)],
            normal,
        );
    }
}

/// Builds the glazing.
pub(super) fn build(gh: &mut Gh<'_, '_>) -> BuildResult<()> {
    let sun = sun_direction();
    let mut panes = Panes {
        clear: Builder::new(),
        fogged_sun: Builder::new(),
        fogged_shade: Builder::new(),
        rng: Rng::new(4242),
        sun,
    };
    let lines = (2.0 * HALF_L / PANE).round() as i32;

    // The vault: 30 panes around, one per glazing-bar spacing along.
    let around = 30;
    for i in 0..lines {
        let (z0, z1) = (-HALF_L + i as f32 * PANE, -HALF_L + (i + 1) as f32 * PANE);
        for j in 0..around {
            let (t0, t1) = (
                j as f32 * PI / around as f32,
                (j + 1) as f32 * PI / around as f32,
            );
            let r = VAULT_R + 0.07;
            let mid = (t0 + t1) * 0.5;
            let normal = Vec3::new(mid.cos(), mid.sin(), 0.0);
            // Low panes collect dirt; panes near the crown are the first to fall.
            let height = mid.sin();
            panes.pane(
                [
                    vault_point(t0, r, z0),
                    vault_point(t0, r, z1),
                    vault_point(t1, r, z1),
                    vault_point(t1, r, z0),
                ],
                normal,
                0.42 - 0.2 * height,
                0.05 + 0.07 * height,
            );
        }
    }

    for side in [-1.0_f32, 1.0] {
        // Aisle roof, four panes down the slope.
        let top = Vec3::new(side * (COL_X + 0.1), AISLE_TOP_Y + 0.08, 0.0);
        let eave = Vec3::new(side * (HALF_W + 0.04), EAVE_Y + 0.08, 0.0);
        let normal = Vec3::new(side * (AISLE_TOP_Y - EAVE_Y), HALF_W - COL_X, 0.0).normalize();
        // Wall, three panes up.
        let x = side * (HALF_W + 0.04);
        let rows = [SILL_Y, (SILL_Y + TRANSOM_Y) * 0.5, TRANSOM_Y, EAVE_Y];
        for i in 0..lines {
            let (z0, z1) = (-HALF_L + i as f32 * PANE, -HALF_L + (i + 1) as f32 * PANE);
            for j in 0..4 {
                let (a, b) = (
                    top.lerp(eave, j as f32 / 4.0),
                    top.lerp(eave, (j + 1) as f32 / 4.0),
                );
                panes.pane(
                    [
                        a + Vec3::Z * z0,
                        a + Vec3::Z * z1,
                        b + Vec3::Z * z1,
                        b + Vec3::Z * z0,
                    ],
                    normal,
                    0.5,
                    0.05,
                );
            }
            for (j, pair) in rows.windows(2).enumerate() {
                panes.pane(
                    [
                        Vec3::new(x, pair[0], z0),
                        Vec3::new(x, pair[0], z1),
                        Vec3::new(x, pair[1], z1),
                        Vec3::new(x, pair[1], z0),
                    ],
                    Vec3::X * side,
                    0.62 - 0.12 * j as f32,
                    0.035,
                );
            }
        }
    }

    for g in [-1.0_f32, 1.0] {
        let z = g * (HALF_L + 0.04);
        let normal = Vec3::Z * g;
        let far = g < 0.0;
        let count = (2.0 * HALF_W / 0.64).round() as i32;
        let step = 2.0 * HALF_W / count as f32;
        for i in 0..count {
            let (x0, x1) = (-HALF_W + i as f32 * step, -HALF_W + (i + 1) as f32 * step);
            let xm = (x0 + x1) * 0.5;
            let top = gable_top(xm);
            let mut levels = vec![SILL_Y, (SILL_Y + TRANSOM_Y) * 0.5, TRANSOM_Y];
            if top > 4.2 {
                levels.push((TRANSOM_Y + top) * 0.5);
            }
            for (j, pair) in levels.windows(2).enumerate() {
                if far && xm.abs() < EXIT_PORTAL_HALF && pair[0] < EXIT_PORTAL_TOP - 0.01 {
                    continue;
                }
                panes.pane(
                    [
                        Vec3::new(x0, pair[0], z),
                        Vec3::new(x1, pair[0], z),
                        Vec3::new(x1, pair[1], z),
                        Vec3::new(x0, pair[1], z),
                    ],
                    normal,
                    0.56 - 0.1 * j as f32,
                    0.035,
                );
            }
            // The top pane follows the roof line.
            let last = levels[levels.len() - 1];
            panes.pane(
                [
                    Vec3::new(x0, last, z),
                    Vec3::new(x1, last, z),
                    Vec3::new(x1, gable_top(x1.clamp(-HALF_W, HALF_W)), z),
                    Vec3::new(x0, gable_top(x0.clamp(-HALF_W, HALF_W)), z),
                ],
                normal,
                0.5,
                0.04,
            );
        }
        // The lunette: three rings of panes between the fan bars.
        let center = Vec3::new(0.0, SPRING_Y, z);
        for i in 0..15 {
            let (t0, t1) = (i as f32 * PI / 15.0, (i + 1) as f32 * PI / 15.0);
            let dir = |t: f32| Vec3::new(t.cos(), t.sin(), 0.0);
            for (r0, r1) in [(0.0, 1.3), (1.3, 3.2), (3.2, VAULT_R)] {
                panes.pane(
                    [
                        center + dir(t0) * r0,
                        center + dir(t1) * r0,
                        center + dir(t1) * r1,
                        center + dir(t0) * r1,
                    ],
                    normal,
                    0.42,
                    0.05,
                );
            }
        }
    }

    let atlas = gh.ctx.texture(&mut gh.scene, "glass.png", TexKind::Color)?;
    let glass = StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(atlas)
        .with_emissive_map(atlas)
        .with_roughness(0.35)
        .with_double_sided(true);
    // Seen from inside, every pane has the sky behind it: the glow stands in for that light.
    let clear = glass
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false)
        .with_emissive(1.0);
    for mesh in panes.clear.finish() {
        gh.scene.add(
            Mesh::new(Geometry::custom(mesh), clear)
                .with_name("glass-clear")
                .with_cast_shadow(false),
        );
    }
    gh.add_probe_lit(
        "glass-fogged-sun",
        panes.fogged_sun.finish(),
        glass.with_emissive(2.3).with_color_hex(0xfff0d8),
        true,
    );
    gh.add_probe_lit(
        "glass-fogged",
        panes.fogged_shade.finish(),
        glass.with_emissive(1.05),
        true,
    );
    Ok(())
}
