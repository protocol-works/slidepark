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
    Clear,
    Blind,
}

/// Sorts panes into meshes by how they are drawn and how much sun is behind them.
struct Panes {
    clear: Builder,
    blind_sun: Builder,
    blind_shade: Builder,
    rng: Rng,
    sun: Vec3,
}

impl Panes {
    /// Decides a pane's fate from where it is. Most glass is still there and still clear under
    /// its dirt; the old whitewash survives in drifts, low down; panes go missing in clusters.
    fn fate(&mut self, center: Vec3, normal: Vec3, dirt: f32, loss: f32) -> Fate {
        let (hole, hole_r) = roof_hole();
        let from_hole = (center - hole).length();
        if from_hole < hole_r {
            return Fate::Gone;
        }
        // The glass beside the exit went with the storm that bent its frame: the teal tube
        // shows through the gap on its way out.
        let beside_exit =
            (center.z + HALF_L).abs() < 0.3 && (1.2..4.7).contains(&center.x) && center.y < 3.3;
        if beside_exit && self.rng.f() < 0.8 {
            return Fate::Gone;
        }
        let drift = noise2(
            center.x * 0.23 + center.y * 0.31,
            center.z * 0.23 + center.y * 0.17,
        );
        let patch = noise2(
            center.z * 0.14 + 40.0,
            center.x * 0.16 + center.y * 0.12 + 7.0,
        );
        let near_hole = (1.0 - (from_hole - hole_r) / 2.5).clamp(0.0, 1.0);
        if self.rng.f() < loss * (0.5 + 9.0 * (patch - 0.52).max(0.0)) + near_hole * 0.7 {
            return Fate::Gone;
        }
        // Whitewash went on the roof, against the sun; little of it on the upright glass.
        let upright = if normal.y.abs() < 0.3 { 0.1 } else { 0.0 };
        if drift + self.rng.jitter(0.04) > 0.74 + upright - (dirt - 0.4) * 0.3 {
            Fate::Blind
        } else {
            Fate::Clear
        }
    }

    /// Adds the pane with corners `p` (in order around its edge) facing `normal`.
    fn pane(&mut self, p: [Vec3; 4], normal: Vec3, dirt: f32, loss: f32) {
        let center = (p[0] + p[1] + p[2] + p[3]) * 0.25;
        let target = match self.fate(center, normal, dirt, loss) {
            Fate::Gone => return,
            Fate::Clear => &mut self.clear,
            Fate::Blind if normal.dot(self.sun) > 0.2 => &mut self.blind_sun,
            Fate::Blind => &mut self.blind_shade,
        };
        // Neighbours along a row take neighbouring cells of the atlas, whose dirt runs on from
        // one cell to the next; each row starts somewhere of its own.
        let along = if normal.z.abs() > 0.7 {
            center.x
        } else {
            center.z
        };
        let row = (center.y * 9.0).round() + if center.x > 0.0 { 31.0 } else { 0.0 };
        let pick = noise2(row * 7.31, normal.z * 3.0 + 1.7);
        let cx = ((along / PANE).floor() as i32 + (pick * 97.0) as i32).rem_euclid(8) as f32;
        let cy = ((pick * 811.0) as i32).rem_euclid(8) as f32;
        // The bottom of a cell, where the algae grows, goes to the pane's lower edge.
        let (lo, hi) = if p[0].y + p[1].y <= p[2].y + p[3].y {
            (0.994, 0.006)
        } else {
            (0.006, 0.994)
        };
        let uv = |u: f32, v: f32| Vec2::new((cx + u) / 8.0, (cy + v) / 8.0);
        target.quad(
            p,
            [uv(0.006, lo), uv(0.994, lo), uv(0.994, hi), uv(0.006, hi)],
            normal,
        );
    }
}

/// Builds the glazing.
pub(super) fn build(gh: &mut Gh<'_, '_>) -> BuildResult<()> {
    let sun = sun_direction();
    let mut panes = Panes {
        clear: Builder::new(),
        blind_sun: Builder::new(),
        blind_shade: Builder::new(),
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

    // Jagged broken glass shards still wedged in the glazing bars around the coral slide's
    // roof breach, catching golden sunlight along the rim of the hole.
    let (hole, hole_r) = roof_hole();
    let mut shard_rng = Rng::new(8821);
    for k in 0..18 {
        let a = k as f32 / 18.0 * std::f32::consts::TAU + shard_rng.jitter(0.12);
        let dz = a.cos() * (hole_r + 0.04);
        let d_theta = a.sin() * (hole_r + 0.04) / VAULT_R;
        let theta = 2.74 + d_theta;
        let base = vault_point(theta, VAULT_R + 0.06, hole.z + dz);
        let inward = (hole - base).normalize_or(Vec3::Y);
        let normal = Vec3::new(theta.cos(), theta.sin(), 0.0);
        let tangent = normal.cross(inward).normalize_or(Vec3::Z);
        let len = shard_rng.range(0.28, 0.62);
        let half_w = shard_rng.range(0.11, 0.22);
        let droop = -normal * shard_rng.range(0.05, 0.18);
        let tip = base + inward * len + droop + tangent * shard_rng.jitter(0.09);
        let side_l = base - tangent * half_w;
        let side_r = base + tangent * half_w;
        let mid_r = base + inward * (len * 0.42) + tangent * (half_w * 0.55) + droop * 0.4;
        panes.clear.quad(
            [side_l, side_r, mid_r, tip],
            [
                Vec2::new(0.01, 0.12),
                Vec2::new(0.12, 0.12),
                Vec2::new(0.09, 0.05),
                Vec2::new(0.04, 0.01),
            ],
            normal,
        );
    }

    // Clear glass under decades of dirt: the film, the rain runs and the algae are the
    // texture's alpha, and everything else is the hillside and the sky seen through it.
    let grime = gh
        .ctx
        .texture(&mut gh.scene, "glass_clear.png", TexKind::Color)?;
    let clear = StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(grime)
        .with_emissive_map(grime)
        .with_emissive(0.3)
        .with_roughness(0.18)
        .with_double_sided(true)
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false);
    for mesh in panes.clear.finish() {
        gh.scene.add(
            Mesh::new(Geometry::custom(mesh), clear)
                .with_name("glass-clear")
                .with_cast_shadow(false),
        );
    }
    // Whitewashed panes pass no view, only light: they glow with what is behind them and
    // throw the shadows that break the sun into shafts.
    let wash = gh
        .ctx
        .texture(&mut gh.scene, "glass_frost.jpg", TexKind::Color)?;
    let blind = StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(wash)
        .with_emissive_map(wash)
        .with_roughness(0.6)
        .with_double_sided(true);
    gh.add_probe_lit(
        "glass-blind-sun",
        panes.blind_sun.finish(),
        blind.with_emissive(0.78).with_color_hex(0xffe0ac),
        true,
    );
    gh.add_probe_lit(
        "glass-blind",
        panes.blind_shade.finish(),
        blind.with_emissive(0.28).with_color_hex(0xd6d2be),
        true,
    );
    Ok(())
}
