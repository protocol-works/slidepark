//! Everything that grows: ferns and shrubs in the beds, reeds in the water, ivy hanging from
//! the ironwork and climbing the columns, tree ferns, lily pads and drifting leaves. Each kind
//! is one instanced mesh of alpha cut-out cards, lit by the irradiance volume and the sun.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use crate::assets::TexKind;
use crate::zone::BuildResult;

use super::frame::vault_point;
use super::geo::{Builder, Rng, noise2};
use super::shell::{COPING_W, POOL, Rect, beds, columns, stepping_stones};
use super::slides::roof_hole;
use super::{BAY, COL_X, EAVE_Y, Gh, HALF_L, HALF_W, SPRING_Y, VAULT_R, WALL_H, WATER_Y};

/// Upright cards crossed about the vertical: `planes` of them, one unit wide, from `y0` to
/// `y1`. Both faces of each card are built, with normals leaning towards `lean`, so the leaves
/// take light from above on either side instead of going black when seen from behind.
fn cards(planes: u32, y0: f32, y1: f32, lean: f32, u: (f32, f32)) -> MeshData {
    let mut b = Builder::new();
    for i in 0..planes {
        let a = i as f32 / planes as f32 * PI;
        let (dir, face) = (
            Vec3::new(a.cos(), 0.0, a.sin()),
            Vec3::new(-a.sin(), 0.0, a.cos()),
        );
        let corners = [
            dir * -0.5 + Vec3::Y * y0,
            dir * 0.5 + Vec3::Y * y0,
            dir * 0.5 + Vec3::Y * y1,
            dir * -0.5 + Vec3::Y * y1,
        ];
        let uvs = [
            Vec2::new(u.0, 1.0),
            Vec2::new(u.1, 1.0),
            Vec2::new(u.1, 0.0),
            Vec2::new(u.0, 0.0),
        ];
        for side in [1.0, -1.0] {
            b.quad(
                corners,
                uvs,
                (face * side * (1.0 - lean) + Vec3::Y * lean).normalize(),
            );
        }
    }
    b.finish().pop().unwrap_or_default()
}

/// A unit square lying flat, facing up.
fn flat() -> MeshData {
    let mut b = Builder::new();
    let corners = [
        Vec3::new(-0.5, 0.0, -0.5),
        Vec3::new(0.5, 0.0, -0.5),
        Vec3::new(0.5, 0.0, 0.5),
        Vec3::new(-0.5, 0.0, 0.5),
    ];
    b.card(corners, Vec2::ZERO, Vec2::ONE);
    b.finish().pop().unwrap_or_default()
}

/// One kind of plant: where its instances stand and how each is tinted.
#[derive(Default)]
struct Patch {
    transforms: Vec<Transform>,
    tints: Vec<[f32; 3]>,
}

impl Patch {
    /// Adds a plant at `at`, turned by `yaw`, `width` across and `height` tall.
    fn add(&mut self, at: Vec3, yaw: f32, width: f32, height: f32) {
        self.transforms.push(
            Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::new(width, height, width)),
        );
        // A tint that depends only on where the plant stands.
        let pick = |k: f32| noise2(at.x * 37.1 + k, at.z * 91.7 + at.y * 13.3 + k * 3.0);
        let shade = 0.62 + 0.38 * pick(0.0);
        self.tints.push([
            shade * (0.85 + 0.25 * pick(5.0)),
            shade,
            shade * (0.7 + 0.25 * pick(11.0)),
        ]);
    }

    /// Adds a hanging curtain as two layers a hand's width apart, the back one narrower and
    /// of another length, so the growth has depth and a ragged hem.
    fn curtain(&mut self, at: Vec3, yaw: f32, width: f32, height: f32) {
        self.add(at, yaw, width, height);
        let face = Vec3::new(yaw.sin(), 0.0, yaw.cos());
        let pick = noise2(at.x * 5.3 + at.y, at.z * 7.1);
        let side = Vec3::new(yaw.cos(), 0.0, -yaw.sin()) * ((pick - 0.5) * width * 0.5);
        self.add(
            at + face * (0.06 + 0.08 * pick) + side,
            yaw + 0.35 * (pick - 0.5),
            width * (0.55 + 0.4 * pick),
            height * (0.55 + 0.9 * pick),
        );
        self.add(
            at - face * (0.05 + 0.06 * pick) - side * 0.7,
            yaw - 0.3 * (pick - 0.3),
            width * (0.5 + 0.3 * (1.0 - pick)),
            height * (0.4 + 0.5 * (1.0 - pick)),
        );
    }

    /// Adds a plant with a random heading.
    fn scatter(&mut self, rng: &mut Rng, at: Vec3, width: f32, height: f32) {
        let yaw = rng.range(0.0, TAU);
        self.add(at, yaw, width, height);
    }
}

/// Whether a point of the floor is open water: not in a bed, the pool surround, the platform
/// or on the stepping stones.
fn open_water(x: f32, z: f32, clearance: f32) -> bool {
    let c = clearance;
    if x.abs() > HALF_W - 0.3 - c || z.abs() > HALF_L - 0.3 - c {
        return false;
    }
    let blocked =
        |r: Rect| x > r.min.x - c && x < r.max.x + c && z > r.min.y - c && z < r.max.y + c;
    if beds().iter().any(|bed| blocked(bed.rect)) {
        return false;
    }
    let pool = Rect::new(
        POOL.min.x - COPING_W,
        POOL.min.y - COPING_W,
        POOL.max.x + COPING_W,
        POOL.max.y + COPING_W,
    );
    if blocked(pool) && !POOL.contains(x, z, c) {
        return false;
    }
    if blocked(Rect::new(-3.0, -HALF_L, 3.0, -11.4)) || blocked(Rect::new(-0.95, 2.2, 0.95, 7.7)) {
        return false;
    }
    if columns()
        .iter()
        .any(|p| (p.x - x).abs() < 0.3 + c && (p.z - z).abs() < 0.3 + c)
    {
        return false;
    }
    !stepping_stones()
        .iter()
        .any(|s| (s.x - x).abs() < 0.5 + c && (s.z - z).abs() < 0.45 + c)
}

/// A leaf material that also glows a little in its own colours, for leaves lying on dark
/// water where the irradiance volume gives them next to nothing.
fn lit(material: StandardMaterial, strength: f32) -> StandardMaterial {
    match material.albedo_map {
        Some(map) => material.with_emissive_map(map).with_emissive(strength),
        None => material,
    }
}

/// Builds the plants.
pub(super) fn build(gh: &mut Gh<'_, '_>) -> BuildResult<()> {
    let mut rng = gh.rng;
    let (mut ferns, mut shrubs, mut reeds) = (Patch::default(), Patch::default(), Patch::default());
    let (mut ivy, mut strands_a, mut strands_b) =
        (Patch::default(), Patch::default(), Patch::default());
    let (mut lilies, mut debris) = (Patch::default(), Patch::default());
    let mut trunks = Builder::new();

    // Beds: ferns throughout, shrubs towards the glass, a tree fern in most.
    for (index, bed) in beds().iter().enumerate() {
        let r = bed.rect;
        let (size, soil) = (r.size(), bed.height - 0.1);
        let outer = if r.center().x < 0.0 { r.min.x } else { r.max.x };
        let aisle = r.center().x.abs() > COL_X;
        let count = (size.x * size.y * 1.15) as i32;
        for _ in 0..count {
            let (x, z) = (
                rng.range(r.min.x + 0.2, r.max.x - 0.2),
                rng.range(r.min.y + 0.2, r.max.y - 0.2),
            );
            let s = rng.range(0.75, 1.55);
            ferns.scatter(&mut rng, Vec3::new(x, soil - 0.2 * s, z), s * 1.15, s);
        }
        let bushes = if aisle { 4 } else { 3 };
        for _ in 0..bushes {
            let x = if aisle {
                outer + (r.center().x - outer) * rng.range(0.15, 0.7)
            } else {
                rng.range(r.min.x + 0.6, r.max.x - 0.6)
            };
            let z = rng.range(r.min.y + 0.6, r.max.y - 0.6);
            let h = rng.range(1.2, 2.3);
            shrubs.scatter(&mut rng, Vec3::new(x, soil - 0.1, z), h * 1.15, h);
        }
        if index % 2 == 0 || !aisle {
            let at = Vec3::new(
                rng.range(r.min.x + 0.7, r.max.x - 0.7),
                soil,
                rng.range(r.min.y + 0.9, r.max.y - 0.9),
            );
            let height = if aisle {
                rng.range(1.3, 2.1)
            } else {
                rng.range(0.9, 1.4)
            };
            let lean = Vec3::new(rng.jitter(0.25), 0.0, rng.jitter(0.25));
            let top = at + Vec3::Y * height + lean;
            trunks.pipe_varying(
                &[at, at + Vec3::Y * (height * 0.5) + lean * 0.3, top],
                &[0.16, 0.12, 0.1],
                9,
                false,
                false,
            );
            for k in 0..3 {
                let s = rng.range(2.2, 2.9);
                let yaw = k as f32 * 1.05 + rng.jitter(0.3);
                ferns.add(top - Vec3::Y * (0.3 * s), yaw, s * 1.15, s);
            }
        }
    }

    // Small ferns rooted in the masonry: wall sills, plinths, copings.
    for _ in 0..46 {
        let along = rng.range(-HALF_L + 0.4, HALF_L - 0.4);
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let s = rng.range(0.35, 0.7);
        ferns.scatter(
            &mut rng,
            Vec3::new(side * (HALF_W + 0.12), WALL_H + 0.06 - 0.2 * s, along),
            s * 1.15,
            s,
        );
    }
    for base in columns() {
        if rng.chance(0.55) {
            let s = rng.range(0.35, 0.6);
            let off = Vec3::new(rng.jitter(0.2), 0.58 - 0.2 * s, rng.jitter(0.2));
            ferns.scatter(&mut rng, base + off, s * 1.15, s);
        }
    }

    // Marsh plants, in stands: each stand is one or two kinds, tall in its middle, and grows
    // against a bed, a wall or a column rather than out in the open water.
    let (mut tufts, mut flowers) = (Patch::default(), Patch::default());
    let mut stands = 0;
    while stands < 34 {
        let (cx, cz) = (
            rng.range(-HALF_W + 0.5, HALF_W - 0.5),
            rng.range(-HALF_L + 0.5, HALF_L - 0.5),
        );
        if !open_water(cx, cz, 0.15) || open_water(cx, cz, 0.9) || POOL.contains(cx, cz, -0.3) {
            continue;
        }
        stands += 1;
        let kind = rng.index(5);
        let spread = rng.range(0.35, 1.1);
        let count = 3 + rng.index(9);
        for _ in 0..count {
            let (angle, r) = (rng.range(0.0, TAU), rng.f().sqrt() * spread);
            let (x, z) = (cx + angle.cos() * r, cz + angle.sin() * r * 1.6);
            if !open_water(x, z, 0.1) || (x.abs() < 0.9 && z < 2.0) {
                continue;
            }
            let middle = 1.0 - r / spread * 0.55;
            let at = Vec3::new(x, -0.05, z);
            match kind {
                0 | 1 => {
                    let h = rng.range(1.0, 2.1) * middle;
                    let w = h * rng.range(0.7, 1.1);
                    reeds.scatter(&mut rng, at, w, h);
                }
                2 => {
                    let h = rng.range(0.5, 1.0) * middle;
                    let w = h * rng.range(1.1, 1.7);
                    tufts.scatter(&mut rng, at, w, h);
                }
                3 => {
                    let h = rng.range(0.45, 1.3) * middle;
                    if rng.chance(0.6) {
                        tufts.scatter(&mut rng, at, h * 1.3, h);
                    } else {
                        reeds.scatter(&mut rng, at, h, h * 1.5);
                    }
                }
                _ => {
                    let h = rng.range(0.5, 0.95) * middle;
                    if rng.chance(0.45) {
                        flowers.scatter(&mut rng, at, h * 1.4, h);
                    } else {
                        tufts.scatter(&mut rng, at, h * 1.5, h);
                    }
                }
            }
        }
    }

    // Ivy hanging from the plates over the columns, the eaves, the vault and the gables.
    for side in [-1.0_f32, 1.0] {
        let mut z = -HALF_L + 0.6;
        while z < HALF_L - 0.6 {
            if noise2(z * 0.35 + side * 5.0, 3.0) > 0.42 {
                let h = rng.range(1.1, 2.9);
                let at = Vec3::new(side * (COL_X - 0.1), SPRING_Y - 0.08, z);
                let yaw = PI * 0.5 + rng.jitter(0.12);
                ivy.curtain(at, yaw, rng.range(1.2, 1.9), h);
            }
            if noise2(z * 0.3 + side * 11.0, 8.0) > 0.52 {
                let h = rng.range(0.8, 1.7);
                let at = Vec3::new(side * (HALF_W - 0.12), EAVE_Y - 0.06, z);
                ivy.curtain(at, PI * 0.5 + rng.jitter(0.1), rng.range(1.1, 1.6), h);
            }
            z += rng.range(0.9, 1.6);
        }
    }
    let (hole, hole_r) = roof_hole();
    let mut strand = |at: Vec3, yaw: f32, w: f32, h: f32, pick: bool| {
        if pick {
            strands_a.add(at, yaw, w, h);
            strands_b.add(at + Vec3::new(0.07, 0.0, 0.05), yaw + 0.9, w * 0.8, h * 0.6);
        } else {
            strands_b.add(at, yaw, w, h);
            strands_a.add(
                at - Vec3::new(0.05, 0.0, 0.07),
                yaw - 0.8,
                w * 0.7,
                h * 1.25,
            );
        }
    };
    for k in 0..=10 {
        let z = -HALF_L + k as f32 * BAY;
        for i in 2..11 {
            let theta = i as f32 * PI / 12.0 + rng.jitter(0.06);
            let at = vault_point(theta, VAULT_R - 0.52, z + rng.jitter(0.04));
            let near_hole = (at - hole).length() < hole_r + 3.0;
            if noise2(z * 0.4 + 2.0, theta * 2.0) > if near_hole { 0.3 } else { 0.66 } {
                let h = rng.range(1.2, 3.4);
                strand(at, rng.jitter(0.3), rng.range(0.5, 0.8), h, rng.chance(0.5));
            }
        }
    }
    // A curtain round the hole the slide broke.
    for i in 0..14 {
        let a = i as f32 / 14.0 * TAU;
        let rim = hole + Vec3::new(0.0, a.sin() * 0.4, a.cos()) * (hole_r + 0.15);
        let h = rng.range(1.4, 3.6);
        strand(
            rim,
            a + rng.jitter(0.5),
            rng.range(0.55, 0.9),
            h,
            i % 2 == 0,
        );
    }
    for g in [-1.0_f32, 1.0] {
        for _ in 0..9 {
            let x = rng.range(-COL_X + 0.6, COL_X - 0.6);
            let h = rng.range(0.5, 2.6);
            let at = Vec3::new(x, SPRING_Y - 0.1, g * (HALF_L - 0.12));
            ivy.curtain(at, rng.jitter(0.25), rng.range(0.5, 1.6), h);
        }
    }

    // Ivy trailing down the columns from their capitals and bands, and off the wall rails.
    for base in columns() {
        if noise2(base.z * 0.5 + base.x, 1.5) < 0.36 {
            continue;
        }
        for (y, chance) in [(4.75, 0.9), (3.15, 0.55), (1.75, 0.3)] {
            if !rng.chance(chance) {
                continue;
            }
            let turn = rng.range(0.0, PI);
            for k in 0..2 {
                let h = rng.range(1.3, 2.6_f32).min(y - 0.3);
                let w = rng.range(0.45, 0.7);
                strand(
                    base + Vec3::Y * y,
                    turn + k as f32 * 1.4,
                    w,
                    h,
                    rng.chance(0.5),
                );
            }
        }
    }
    for _ in 0..40 {
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let h = rng.range(0.8, 1.7);
        let w = rng.range(0.5, 0.8);
        let z = rng.range(-HALF_L + 0.6, HALF_L - 0.6);
        if noise2(z * 0.25, side * 3.0 + 20.0) < 0.5 {
            continue;
        }
        let at = Vec3::new(side * (HALF_W - 0.05), super::frame::TRANSOM_Y - 0.04, z);
        strand(at, PI * 0.5, w, h, rng.chance(0.5));
    }

    // Lily pads and drifting leaves.
    let mut placed = 0;
    while placed < 30 {
        let (x, z) = (rng.range(-5.0, 5.0), rng.range(-HALF_L + 1.0, HALF_L - 1.0));
        if !open_water(x, z, 0.7) || noise2(x * 0.3, z * 0.3 + 4.0) < 0.45 {
            continue;
        }
        let s = rng.range(1.2, 2.3);
        lilies.scatter(&mut rng, Vec3::new(x, WATER_Y + 0.012, z), s, s);
        placed += 1;
    }
    let mut placed = 0;
    while placed < 34 {
        let (x, z) = (rng.range(-7.5, 7.5), rng.range(-HALF_L + 0.6, HALF_L - 0.6));
        if !open_water(x, z, 0.5) {
            continue;
        }
        let s = rng.range(1.6, 3.2);
        debris.scatter(&mut rng, Vec3::new(x, WATER_Y + 0.009, z), s, s);
        placed += 1;
    }

    // Outside: bushes against the glass, so the panes show leaf shapes instead of blank sky.
    let mut outside = Patch::default();
    for _ in 0..90 {
        let along = rng.range(-1.0, 1.0);
        let out = rng.range(1.0, 7.0);
        let (x, z) = match rng.index(4) {
            0 => (HALF_W + out, along * (HALF_L + 4.0)),
            1 => (-HALF_W - out, along * (HALF_L + 4.0)),
            2 => (along * (HALF_W + 4.0), HALF_L + out),
            _ => (along * (HALF_W + 4.0), -HALF_L - out),
        };
        // Leave the western side thinner, where the sun comes in.
        if x > HALF_W && rng.chance(0.55) {
            continue;
        }
        // Nothing grows through the slides.
        if (z < -HALF_L && x.abs() < 2.6) || (x < -HALF_W && (z - 7.6).abs() < 2.4) {
            continue;
        }
        let h = rng.range(1.8, 4.6);
        outside.scatter(&mut rng, Vec3::new(x, -0.4, z), h * 1.2, h);
    }

    let leaf = |gh: &mut Gh<'_, '_>, file: &str, tint: u32| -> BuildResult<StandardMaterial> {
        let map = gh.ctx.texture(&mut gh.scene, file, TexKind::Color)?;
        Ok(StandardMaterial::from_hex(tint)
            .with_albedo_map(map)
            .with_alpha_cutoff(0.36)
            .with_roughness(0.62))
    };
    let upright = cards(2, 0.0, 1.0, 0.72, (0.0, 1.0));
    let hanging = cards(1, -1.0, 0.0, 0.45, (0.0, 1.0));
    let flat_card = flat();
    let sets = [
        (
            "ferns",
            ferns,
            upright_clone(&upright),
            lit(leaf(gh, "fern.png", 0xf2ffe0)?, 0.1),
            true,
        ),
        (
            "shrubs",
            shrubs,
            upright_clone(&upright),
            lit(leaf(gh, "bush.png", 0xc6d2ae)?, 0.1),
            true,
        ),
        (
            "reeds",
            reeds,
            upright_clone(&upright),
            leaf(gh, "reed.png", 0xfff6dc)?,
            true,
        ),
        (
            "tufts",
            tufts,
            upright_clone(&upright),
            leaf(gh, "tuft.png", 0xe2e6c0)?,
            true,
        ),
        (
            "flowers",
            flowers,
            upright_clone(&upright),
            leaf(gh, "flowers.png", 0xf0f0e0)?,
            true,
        ),
        (
            "ivy",
            ivy,
            upright_clone(&hanging),
            lit(leaf(gh, "ivy.png", 0xe6f2d6)?, 0.1),
            true,
        ),
        (
            "ivy-strands-a",
            strands_a,
            cards(1, -1.0, 0.0, 0.45, (0.02, 0.48)),
            lit(leaf(gh, "ivy.png", 0xe6f2d6)?, 0.1),
            true,
        ),
        (
            "ivy-strands-b",
            strands_b,
            cards(1, -1.0, 0.0, 0.45, (0.5, 0.98)),
            lit(leaf(gh, "ivy.png", 0xdcecd0)?, 0.1),
            true,
        ),
        (
            "lilies",
            lilies,
            upright_clone(&flat_card),
            lit(leaf(gh, "lily.png", 0xd8dcc0)?, 0.1),
            false,
        ),
        (
            "debris",
            debris,
            upright_clone(&flat_card),
            leaf(gh, "debris.png", 0xffffff)?,
            false,
        ),
        (
            "bushes-outside",
            outside,
            upright,
            leaf(gh, "bush.png", 0xd8dcae)?,
            true,
        ),
    ];
    for (name, patch, mesh, material, shadow) in sets {
        let mut instanced =
            InstancedMesh::from_transforms(Geometry::custom(mesh), material, patch.transforms)
                .with_name(name)
                .with_cast_shadow(shadow)
                .with_pickable(false);
        for (i, tint) in patch.tints.iter().enumerate() {
            instanced.set_color_at(i, *tint);
        }
        gh.scene.add_instanced_mesh(instanced);
    }

    let bark = gh.material("soil", 0.9)?.with_color_hex(0x8a6a4a);
    gh.add_probe_lit("trunks", trunks.finish(), bark, true);
    Ok(())
}

/// A copy of a card mesh (`MeshData` is not `Clone`).
fn upright_clone(mesh: &MeshData) -> MeshData {
    MeshData::new(mesh.vertices.clone(), mesh.indices.clone())
}
