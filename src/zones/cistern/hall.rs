//! The hall itself: two walls, and piers and vaults going on past the railings until the dark
//! takes them.

use relic::prelude::*;

use super::geo::{self, Plain};
use super::{EAST, NORTH, PIER, PIT, PITCH, SOUTH, SPAN, SPRING, Set, WEST, mouths, water};
use crate::interact::kit::Parts;
use crate::zone::{BuildResult, Collider};

/// Bays beyond the railings, to the east and to the north: as far as the fog.
const BEYOND: i32 = 8;
/// Bays on a side of one merged mesh.
const CHUNK: i32 = 3;

/// The bay whose vault is open to the sky.
pub(super) const OCULUS: Vec2 = Vec2::new(0.0, -PITCH);
/// Radius of that opening.
pub(super) const EYE: f32 = 0.62;
/// How far above the vault the grating lies across it.
const GRATING: f32 = 1.5;

/// How strong the light off the water is on the brick.
const DAPPLE: f32 = 0.8;

/// Whether `(x, z)` is on the platform the player walks on.
fn on_platform(x: f32, z: f32) -> bool {
    x < EAST + 0.1 && z > NORTH - 0.1
}

/// Every bay centre, in chunks.
fn chunks() -> Vec<Vec<(f32, f32)>> {
    let mut out: Vec<Vec<(f32, f32)>> = Vec::new();
    let (columns, rows) = (3 + BEYOND, 5 + BEYOND);
    for cz in 0..=(rows / CHUNK) {
        for cx in 0..=(columns / CHUNK) {
            let mut bays = Vec::new();
            for j in cz * CHUNK..((cz + 1) * CHUNK).min(rows) {
                for i in cx * CHUNK..((cx + 1) * CHUNK).min(columns) {
                    let (x, z) = (
                        WEST + PITCH * (i as f32 + 0.5),
                        SOUTH - PITCH * (j as f32 + 0.5),
                    );
                    let away = Vec2::new((x - EAST).max(0.0), (NORTH - z).max(0.0));
                    if away.length() < 37.0 {
                        bays.push((x, z));
                    }
                }
            }
            if !bays.is_empty() {
                out.push(bays);
            }
        }
    }
    out
}

/// Builds the masonry and its colliders.
pub(super) fn build(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let mut lid = geo::empty();
    for bays in chunks() {
        let (mut brick, mut stone, mut floor) = (geo::empty(), geo::empty(), geo::empty());
        for &(x, z) in &bays {
            let open = (Vec2::new(x, z) - OCULUS).length() < 0.1;
            let fine = x < EAST + PITCH && z > NORTH - PITCH;
            geo::groin(&mut brick, x, z, open.then_some(EYE + 0.05), fine);
            // Each bay has its own west and south rib, and the pier between them.
            let west = x - PITCH * 0.5;
            let south = z + PITCH * 0.5;
            geo::rib(&mut brick, Vec3::new(west, 0.0, z), Vec3::Z, fine);
            geo::rib(&mut brick, Vec3::new(x, 0.0, south), Vec3::X, fine);
            pier(&mut brick, &mut stone, west, south);
            if on_platform(x, z) {
                geo::groin(&mut lid, x, z, open.then_some(EYE + 0.05), false);
                for (centre, span) in [
                    (Vec3::new(west, 0.0, z), Vec3::Z),
                    (Vec3::new(x, 0.0, south), Vec3::X),
                    (Vec3::new(west + PITCH, 0.0, z), Vec3::Z),
                    (Vec3::new(x, 0.0, south - PITCH), Vec3::X),
                ] {
                    geo::rib(&mut lid, centre, span, false);
                }
            }
            if west < WEST + 0.1 {
                let hole = (z - mouths::EXIT_Z).abs() < 0.1;
                geo::panel(
                    &mut brick,
                    Vec3::new(WEST - 0.25, (SPRING + 1.8 + PIT) * 0.5, z),
                    Vec2::new(SPAN * 0.5 + 0.1, (SPRING + 1.8 - PIT) * 0.5 + 0.05),
                    Vec3::X,
                    hole.then(|| (Vec3::new(WEST - 0.25, mouths::HEIGHT, z), mouths::OPENING)),
                );
            }
            if south > SOUTH - 0.1 {
                let hole = x.abs() < 0.1;
                geo::panel(
                    &mut brick,
                    Vec3::new(x, (SPRING + 1.8 + PIT) * 0.5, SOUTH + 0.25),
                    Vec2::new(SPAN * 0.5 + 0.1, (SPRING + 1.8 - PIT) * 0.5 + 0.05),
                    Vec3::NEG_Z,
                    hole.then(|| (Vec3::new(x, mouths::HEIGHT, SOUTH + 0.25), mouths::OPENING)),
                );
            }
            if !on_platform(x, z) {
                // The walls stand behind the line of the piers: the flags run in under them.
                let to_west = if west < WEST + 0.1 { 0.3 } else { 0.0 };
                let to_south = if south > SOUTH - 0.1 { 0.3 } else { 0.0 };
                geo::slab(
                    &mut floor,
                    Vec3::new(x - to_west * 0.5, PIT, z + to_south * 0.5),
                    Vec3::X * ((PITCH + to_west) * 0.5),
                    Vec3::Z * ((PITCH + to_south) * 0.5),
                    Vec3::Y,
                );
            }
        }
        let near = bays
            .iter()
            .any(|(x, z)| *x < EAST + PITCH && *z > NORTH - PITCH);
        if near && let Some(map) = set.mats.brick.albedo_map {
            let light = water::skin(&brick, 0.006);
            let node = set.scene.add(
                Mesh::from_shader(Geometry::custom(light), water::dapple(map, DAPPLE, 1.9))
                    .with_name("dapple")
                    .with_cast_shadow(false),
            );
            set.probe_lit.push(node);
            set.dapples.push((node, DAPPLE));
        }
        set.solid(brick, set.mats.brick, "brick");
        set.solid(stone, set.mats.stone, "stone");
        if !floor.indices.is_empty() {
            set.solid(floor, set.mats.flags, "pit-floor");
        }
    }
    platform(set);
    railings(set);
    oculus(set);

    // Piers, walls and the lid of the world.
    for i in 0..=3 {
        for j in 0..=5 {
            let (x, z) = (WEST + PITCH * i as f32, SOUTH - PITCH * j as f32);
            let high = SPRING + 2.0;
            set.colliders.push(Collider::cuboid(
                Vec3::new(x, high * 0.5, z),
                Vec3::new(PIER, high, PIER),
            ));
            set.colliders.push(Collider::cuboid(
                Vec3::new(x, 0.13, z),
                Vec3::new(PIER + 0.12, 0.26, PIER + 0.12),
            ));
        }
    }
    let (cx, cz) = ((WEST + EAST) * 0.5, (NORTH + SOUTH) * 0.5);
    let (wx, wz) = (EAST - WEST, SOUTH - NORTH);
    set.colliders
        .push(Collider::floor(cx, cz, wx + 1.4, wz + 1.4, 0.0));
    set.colliders.push(Collider::aabb(
        Vec3::new(WEST - 0.75, -0.5, NORTH - 0.6),
        Vec3::new(WEST - 0.25, 6.5, SOUTH + 0.8),
    ));
    set.colliders.push(Collider::aabb(
        Vec3::new(WEST - 0.6, -0.5, SOUTH + 0.25),
        Vec3::new(EAST + 0.6, 6.5, SOUTH + 0.75),
    ));
    // The vault, as things that fall up find it: they slide along the brick to the open water.
    set.colliders.push(Collider::Mesh {
        mesh: std::sync::Arc::new(lid),
        position: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: Vec3::ONE,
    });
    set.colliders.push(Collider::aabb(
        Vec3::new(WEST - 0.5, SPRING + 1.8, NORTH - 0.4),
        Vec3::new(EAST + 0.4, SPRING + 2.3, SOUTH + 0.5),
    ));
    Ok(())
}

/// One pier: a plinth of three courses, the shaft and a moulded stone impost.
fn pier(brick: &mut MeshData, stone: &mut MeshData, x: f32, z: f32) {
    let half = PIER * 0.5;
    let deep = !on_platform(x, z) || x > EAST - 0.1 || z < NORTH + 0.1;
    let foot = if deep { PIT } else { 0.0 };
    let base = Vec3::new(x, foot, z);
    let top = SPRING - foot;
    geo::column(
        brick,
        base,
        &[
            (half + 0.06, 0.0),
            (half + 0.06, 0.2531),
            (half, 0.2953),
            (half, top - 0.25),
        ],
        0.022,
    );
    geo::column(
        stone,
        base,
        &[
            (half - 0.01, top - 0.262),
            (half + 0.035, top - 0.25),
            (half + 0.045, top - 0.215),
            (half + 0.1, top - 0.165),
            (half + 0.15, top - 0.15),
            (half + 0.15, top - 0.02),
            (half + 0.135, top),
            (half - 0.1, top),
        ],
        0.015,
    );
}

/// Half the width of the gutter down the middle aisle.
pub(super) const GUTTER: f32 = 0.19;

/// The flagged floor, the gutter with its gratings and the edge over the drop.
fn platform(set: &mut Set<'_, '_>) {
    let mut floor = geo::empty();
    let (z0, z1) = (NORTH - 0.32, SOUTH + 0.3);
    let (zc, zh) = ((z0 + z1) * 0.5, (z1 - z0) * 0.5);
    for (x0, x1) in [(WEST - 0.3, -GUTTER), (GUTTER, EAST + 0.32)] {
        geo::slab(
            &mut floor,
            Vec3::new((x0 + x1) * 0.5, 0.0, zc),
            Vec3::X * ((x1 - x0) * 0.5),
            Vec3::Z * zh,
            Vec3::Y,
        );
    }
    set.solid(floor, set.mats.flags, "floor");

    let mut gutter = geo::empty();
    let deep = 0.22;
    geo::slab(
        &mut gutter,
        Vec3::new(0.0, -deep, zc),
        Vec3::X * GUTTER,
        Vec3::Z * zh,
        Vec3::Y,
    );
    for side in [-1.0, 1.0] {
        geo::slab(
            &mut gutter,
            Vec3::new(GUTTER * side, -deep * 0.5, zc),
            Vec3::Z * zh,
            Vec3::Y * (deep * 0.5),
            Vec3::X * -side,
        );
    }
    set.solid(gutter, set.mats.brick, "gutter");

    // Cast gratings, a metre and an eighth each, two of them not quite home.
    let pitch = 1.125;
    let count = ((z1 - z0) / pitch).floor() as u32;
    let mut grates = [Parts::new(), Parts::new(), Parts::new(), Parts::new()];
    for k in 0..count {
        let z = z1 - pitch * (k as f32 + 0.5);
        let (tilt, lift) = match k {
            6 => (0.016, 0.004),
            13 => (-0.02, 0.005),
            _ => (0.0, 0.0),
        };
        let place = Mat4::from_rotation_translation(
            Quat::from_rotation_z(tilt),
            Vec3::new(0.0, -0.014 + lift, z),
        );
        let part = &mut grates[(k * 4 / count) as usize];
        let long = pitch - 0.012;
        let bar = |size: Vec3| crate::assets::uv::rounded_box_m(size, 0.003, 1);
        for x in [-0.168, 0.168] {
            part.add(
                &bar(Vec3::new(0.03, 0.028, long)),
                place * Mat4::from_translation(Vec3::X * x),
            );
        }
        for b in 0..24 {
            let at = -long * 0.5 + long * (b as f32 + 0.5) / 24.0;
            part.add(
                &crate::assets::uv::box_m(Vec3::new(0.31, 0.024, 0.02)),
                place * Mat4::from_translation(Vec3::new(0.0, 0.0, at)),
            );
        }
        part.add(&bar(Vec3::new(0.024, 0.022, long)), place);
    }
    for part in grates {
        set.detail(part.mesh(), set.mats.worn, "grating");
    }

    // The kerb under the railings and the retaining wall below it.
    let mut kerb = Parts::new();
    let mut drop = geo::empty();
    for j in 0..5 {
        let z = SOUTH - PITCH * (j as f32 + 0.5);
        for (n, off) in [(0, -0.9), (1, 0.0), (2, 0.9)] {
            kerb.plain(
                Vec3::new(0.46, 0.16, 0.894),
                0.014,
                Vec3::new(
                    EAST + 0.13 + geo::between(j * 5 + n, -0.004, 0.004),
                    0.072,
                    z + off * 1.0,
                ),
                Quat::IDENTITY,
            );
        }
        geo::slab(
            &mut drop,
            Vec3::new(EAST + 0.32, PIT * 0.5, z),
            Vec3::Z * (PITCH * 0.5),
            Vec3::Y * (PIT * -0.5),
            Vec3::X,
        );
    }
    for i in 0..3 {
        let x = WEST + PITCH * (i as f32 + 0.5);
        for (n, off) in [(0, -0.9), (1, 0.0), (2, 0.9)] {
            kerb.plain(
                Vec3::new(0.894, 0.16, 0.46),
                0.014,
                Vec3::new(
                    x + off,
                    0.072,
                    NORTH - 0.13 + geo::between(i * 5 + n + 40, -0.004, 0.004),
                ),
                Quat::IDENTITY,
            );
        }
        geo::slab(
            &mut drop,
            Vec3::new(x, PIT * 0.5, NORTH - 0.32),
            Vec3::X * (PITCH * 0.5),
            Vec3::Y * (PIT * -0.5),
            Vec3::NEG_Z,
        );
    }
    set.solid(kerb.mesh(), set.mats.stone, "kerb");
    set.solid(drop, set.mats.brick, "drop");
}

/// Cast-iron posts and three tubular rails in every open bay.
fn railings(set: &mut Set<'_, '_>) {
    let mut iron = Parts::new();
    let mut spans: Vec<(Vec3, Vec3)> = Vec::new();
    for j in 0..5 {
        let z = SOUTH - PITCH * (j as f32 + 0.5);
        spans.push((Vec3::new(EAST + 0.12, 0.15, z), Vec3::Z));
    }
    for i in 0..3 {
        let x = WEST + PITCH * (i as f32 + 0.5);
        spans.push((Vec3::new(x, 0.15, NORTH - 0.12), Vec3::X));
    }
    for (n, (mid, along)) in spans.iter().enumerate() {
        let reach = SPAN * 0.5 + 0.02;
        for (y, r) in [(0.36, 0.018), (0.64, 0.018), (0.95, 0.026)] {
            iron.rod(
                *mid + *along * -reach + Vec3::Y * y,
                *mid + *along * reach + Vec3::Y * y,
                r,
                12,
            );
        }
        for off in [-1.2_f32, 0.0, 1.2] {
            let foot = *mid + *along * off;
            iron.turned(
                &[
                    (0.0, 0.0),
                    (0.062, 0.0),
                    (0.062, 0.014),
                    (0.04, 0.024),
                    (0.03, 0.05),
                    (0.023, 0.09),
                    (0.023, 0.3),
                    (0.034, 0.33),
                    (0.034, 0.39),
                    (0.023, 0.42),
                    (0.022, 0.58),
                    (0.033, 0.61),
                    (0.033, 0.67),
                    (0.022, 0.7),
                    (0.021, 0.9),
                    (0.036, 0.92),
                    (0.037, 0.965),
                    (0.024, 0.99),
                    (0.02, 1.0),
                    (0.033, 1.018),
                    (0.037, 1.04),
                    (0.028, 1.066),
                    (0.0, 1.078),
                ],
                14,
                foot,
                Quat::from_rotation_y(n as f32),
            );
            for k in 0..4 {
                let a = k as f32 * std::f32::consts::FRAC_PI_2 + 0.78;
                iron.turned(
                    &[(0.0, 0.012), (0.009, 0.012), (0.009, 0.022), (0.0, 0.024)],
                    6,
                    foot + Vec3::new(a.cos(), 0.0, a.sin()) * 0.048,
                    Quat::IDENTITY,
                );
            }
        }
        let across = Vec3::Y.cross(*along).abs();
        set.colliders.push(Collider::cuboid(
            *mid + Vec3::Y * 0.6,
            *along * (SPAN + 0.1) + across * 0.2 + Vec3::Y * 1.5,
        ));
    }
    set.detail(iron.mesh(), set.mats.iron, "railing");
}

/// The eye in the vault: a brick shaft up to daylight, with a stone collar.
fn oculus(set: &mut Set<'_, '_>) {
    let crown = SPRING + SPAN * 0.5;
    let at = Vec3::new(OCULUS.x, crown, OCULUS.y);
    let mut brick = geo::empty();
    geo::bore(&mut brick, at, Vec3::Y, EYE, (-0.05, 3.2), true);
    set.solid(brick, set.mats.brick, "shaft");
    let mut collar = geo::empty();
    geo::voussoirs(
        &mut collar,
        at,
        Vec3::NEG_Y,
        (EYE, EYE + 0.17),
        (-0.12, 0.13),
        20,
    );
    set.solid(collar, set.mats.stone, "collar");
    let mut bars = Parts::new();
    let high = at + Vec3::Y * GRATING;
    for k in -5..=5 {
        let off = k as f32 * 0.115;
        let half = (EYE * EYE - off * off).max(0.0).sqrt();
        bars.plain(
            Vec3::new(0.02, 0.045, half * 2.0),
            0.004,
            high + Vec3::X * off,
            Quat::IDENTITY,
        );
    }
    for z in [-0.3, 0.3] {
        bars.plain(
            Vec3::new(1.08, 0.03, 0.014),
            0.003,
            high + Vec3::Z * z,
            Quat::IDENTITY,
        );
    }
    set.detail(bars.mesh(), set.mats.worn, "eye-grating");
    let mut weed = Parts::new();
    for k in 0..46_u32 {
        // Thick on one side, a few strays on the other.
        let a = geo::between(k * 4 + 7000, -1.1, 1.5) + if k % 9 == 0 { 2.6 } else { 0.0 };
        let r = EYE * geo::hash(k * 4 + 7001).powf(0.6) * 0.62;
        let turn = Quat::from_rotation_y(geo::hash(k * 4 + 7002) * std::f32::consts::TAU)
            * Quat::from_rotation_x(geo::between(k * 4 + 7003, -0.7, 0.7));
        let long = geo::between(k * 4 + 7004, 0.02, 0.05);
        weed.turned(
            &[(0.0, 0.0), (long, 0.002), (long * 0.8, 0.004), (0.0, 0.005)],
            6,
            Vec3::new(a.cos() * r, 0.03, a.sin() * r),
            turn,
        );
    }
    let leaf = StandardMaterial::from_hex(0x35432a)
        .with_roughness(0.85)
        .with_rim(0.0);
    let weed = set.detail(weed.mesh(), leaf, "eye-weed");
    if let Some(t) = set.scene.transform_mut(weed) {
        t.position = high;
    }
    let sky = set.scene.add(
        Mesh::new(
            Geometry::custom(cylinder_mesh(EYE + 0.05, EYE + 0.05, 0.02, 32, false)),
            StandardMaterial::from_hex(0xdcefff)
                .with_roughness(1.0)
                .with_emissive(5.0),
        )
        .with_name("sky")
        .with_position(at + Vec3::Y * 3.2)
        .with_cast_shadow(false),
    );
    set.probe_lit.push(sky);
}
