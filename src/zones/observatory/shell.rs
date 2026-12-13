//! The room itself: flagstone floor with its puddle patches and mirror, the stone drum with the
//! hole for the slide, the cornice, the dome's ring girder, and the outer skins that shadow the
//! room from the moon. The dome is in [`super::dome`].

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::kit::{self, Batch};
use super::{
    AROUND, CORNICE_TOP, DOME_BASE, DOME_RADIUS, MOUTH_HEIGHT, ROOM_RADIUS, SLIDE_ANGLE, Set,
    WALL_TOP, dir, wall_point,
};
use crate::assets::{TexKind, uv};
use crate::zone::{BuildResult, Collider};

/// Side of one floor grid cell; the stair well and the puddle patches sit on this grid.
const CELL: f32 = 0.2;
/// Radius of the hole the slide leaves through.
pub const HOLE_RADIUS: f32 = 0.98;
/// Thickness of the stone drum.
pub const WALL_THICK: f32 = 0.55;

/// A rectangle on the floor, as `[x0, z0, x1, z1]`.
#[derive(Clone, Copy)]
pub struct Rect(pub f32, pub f32, pub f32, pub f32);

impl Rect {
    pub fn contains(&self, x: f32, z: f32) -> bool {
        x > self.0 && x < self.2 && z > self.1 && z < self.3
    }

    fn center(&self) -> Vec3 {
        Vec3::new((self.0 + self.2) * 0.5, 0.0, (self.1 + self.3) * 0.5)
    }

    fn size(&self) -> (f32, f32) {
        (self.2 - self.0, self.3 - self.1)
    }
}

/// The stair well opening.
pub const STAIR: Rect = Rect(-3.6, 0.6, -2.4, 3.0);
/// The big puddle patch between the telescope and the stair well (`floorwet_*` textures).
pub const WET_MAIN: Rect = Rect(-2.4, -2.8, 2.0, 0.6);
/// The puddle patch below the slide mouth (`floordrip_*` textures).
pub const WET_SLIDE: Rect = Rect(-4.8, -2.8, -2.4, 0.4);

/// The flagstone floor as a grid of cells, leaving out the cells for which `skip` is true.
fn floor_mesh(skip: impl Fn(f32, f32) -> bool) -> MeshData {
    let reach = ROOM_RADIUS + 0.35;
    let cells = (reach / CELL).ceil() as i32;
    let mut index: HashMap<(i32, i32), u16> = HashMap::new();
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in -cells..cells {
        for j in -cells..cells {
            let (cx, cz) = ((i as f32 + 0.5) * CELL, (j as f32 + 0.5) * CELL);
            if cx.hypot(cz) > reach || skip(cx, cz) {
                continue;
            }
            let mut corner = |i: i32, j: i32| {
                *index.entry((i, j)).or_insert_with(|| {
                    let (x, z) = (i as f32 * CELL, j as f32 * CELL);
                    mesh.vertices
                        .push(Vertex::new([x, 0.0, z], [0.0, 1.0, 0.0], [x, z]));
                    (mesh.vertices.len() - 1) as u16
                })
            };
            let (a, b, c, d) = (
                corner(i, j),
                corner(i + 1, j),
                corner(i + 1, j + 1),
                corner(i, j + 1),
            );
            mesh.indices.extend([a, c, b, a, d, c]);
        }
    }
    mesh
}

/// A floor rectangle whose texture covers it once (`u` along X, `v` along Z).
fn patch_mesh(rect: Rect) -> (MeshData, Vec3) {
    let (w, d) = rect.size();
    (kit::card(w, d), rect.center())
}

fn floor(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let skip = |x: f32, z: f32| {
        STAIR.contains(x, z) || WET_MAIN.contains(x, z) || WET_SLIDE.contains(x, z)
    };
    set.scene.add(
        Mesh::new(Geometry::custom(floor_mesh(skip)), set.mats.floor)
            .with_name("floor")
            .with_cast_shadow(true),
    );
    // The wet patches: the same flagstones with puddle-shaped holes cut by the albedo's alpha,
    // lying just above one planar mirror.
    for (rect, name) in [(WET_MAIN, "floorwet"), (WET_SLIDE, "floordrip")] {
        let material = set
            .ctx
            .material(&mut set.scene, name, 1.0)?
            .with_color_hex(0xfff0de)
            .with_alpha_cutoff(0.5);
        let (mesh, at) = patch_mesh(rect);
        set.scene.add(
            Mesh::new(Geometry::custom(mesh), material)
                .with_name(name)
                .with_position(at),
        );
    }
    // One mirror under both patches. It stops short of the stair well, where it would show.
    let Rect(x0, z0, ..) = WET_SLIDE;
    let Rect(_, _, x1, z1) = WET_MAIN;
    let (centre, size) = (
        Vec3::new((x0 + x1) * 0.5, 0.0, (z0 + z1) * 0.5),
        (x1 - x0, z1 - z0),
    );
    set.scene.add_reflector(
        Reflector::new(size.0, size.1)
            .with_name("puddles")
            .with_position(centre - Vec3::Y * 0.006)
            .with_color_hex(0xc4ced6)
            .with_reflectivity(0.9)
            .with_roughness(0.03)
            .with_resolution_scale(0.6),
    );
    // The puddles are shallow: their stone bed shows through the reflection, dark and wet.
    let (hx, hz) = (size.0 * 0.5, size.1 * 0.5);
    let up = [0.0, 1.0, 0.0];
    let corner = |sx: f32, sz: f32| {
        let p = centre + Vec3::new(sx * hx, -0.003, sz * hz);
        Vertex::new(p.to_array(), up, [p.x, p.z])
    };
    let bed = MeshData::new(
        vec![
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ],
        vec![0, 2, 1, 0, 3, 2],
    );
    let bed = set.scene.add(
        Mesh::new(
            Geometry::custom(bed),
            set.mats
                .floor
                .with_color_hex(0x6a737a)
                .with_roughness(0.3)
                .with_normal_scale(0.15)
                .transparent(0.12),
        )
        .with_name("puddle-bed")
        .with_cast_shadow(false),
    );
    set.probe_lit.push(bed);
    // One slab: the railings keep the player off the stair well.
    set.colliders
        .push(Collider::floor(0.0, 0.0, 12.0, 12.0, 0.0));
    Ok(())
}

/// The inside of the stone drum with the round hole for the slide, and the lining of the hole.
fn wall_meshes() -> (MeshData, MeshData) {
    const ROW: f32 = 0.325;
    const ROWS: u32 = 8;
    const HALF: i32 = 4;
    let slide_col = (SLIDE_ANGLE / TAU * AROUND as f32).round() as i32;
    let angle_of = |i: i32| i as f32 / AROUND as f32 * TAU;
    let height_of = |j: u32| if j > ROWS { WALL_TOP } else { j as f32 * ROW };
    let vertex = |angle: f32, y: f32| {
        let p = wall_point(angle, ROOM_RADIUS, y);
        Vertex::new(
            p.to_array(),
            (-dir(angle)).to_array(),
            [angle * ROOM_RADIUS, WALL_TOP - y],
        )
    };

    let mut wall = MeshData::new(Vec::new(), Vec::new());
    let stride = (ROWS + 2) as u16;
    for i in 0..=AROUND as i32 {
        for j in 0..=ROWS + 1 {
            wall.vertices.push(vertex(angle_of(i), height_of(j)));
        }
    }
    for i in 0..AROUND as i32 {
        for j in 0..=ROWS {
            let in_patch = (i - slide_col).rem_euclid(AROUND as i32) >= AROUND as i32 - HALF
                || (i - slide_col).rem_euclid(AROUND as i32) < HALF;
            if in_patch && j < ROWS {
                continue;
            }
            let a = i as u16 * stride + j as u16;
            let (b, c, d) = (a + stride, a + stride + 1, a + 1);
            wall.indices.extend([a, b, c, a, c, d]);
        }
    }

    // The patch around the hole: from the grid points on its border to the hole's edge.
    let mut border: Vec<(i32, u32)> = Vec::new();
    for i in -HALF..HALF {
        border.push((slide_col + i, 0));
    }
    for j in 0..ROWS {
        border.push((slide_col + HALF, j));
    }
    for i in (-HALF + 1..=HALF).rev() {
        border.push((slide_col + i, ROWS));
    }
    for j in (1..=ROWS).rev() {
        border.push((slide_col - HALF, j));
    }
    let mut lining = MeshData::new(Vec::new(), Vec::new());
    let outward = dir(SLIDE_ANGLE);
    let tangent = dir(SLIDE_ANGLE + FRAC_PI_2);
    let base = wall.vertices.len() as u16;
    let count = border.len() as u16;
    for (k, &(i, j)) in border.iter().enumerate() {
        let (angle, y) = (angle_of(i), height_of(j));
        wall.vertices.push(vertex(angle, y));
        // In the plane across the tunnel's axis the hole is an exact circle.
        let across = Vec2::new(ROOM_RADIUS * (angle - SLIDE_ANGLE).sin(), y - MOUTH_HEIGHT)
            .normalize_or(Vec2::X)
            * HOLE_RADIUS;
        let on_edge_angle = SLIDE_ANGLE + (across.x / ROOM_RADIUS).asin();
        let on_edge = vertex(on_edge_angle, MOUTH_HEIGHT + across.y);
        wall.vertices.push(on_edge);
        let inward = -(tangent * across.x + Vec3::Y * across.y) / HOLE_RADIUS;
        let u = k as f32 / count as f32 * TAU * HOLE_RADIUS;
        let p = Vec3::from(on_edge.pos);
        for depth in [-0.02, WALL_THICK + 0.3] {
            lining.vertices.push(Vertex::new(
                (p + outward * depth).to_array(),
                inward.to_array(),
                [u, depth],
            ));
        }
    }
    for k in 0..count {
        let n = (k + 1) % count;
        let (a, b, c, d) = (
            base + k * 2,
            base + n * 2,
            base + n * 2 + 1,
            base + k * 2 + 1,
        );
        wall.indices.extend([a, b, c, a, c, d]);
        let (a, b, c, d) = (k * 2, n * 2, n * 2 + 1, k * 2 + 1);
        lining.indices.extend([a, b, c, a, c, d]);
    }
    kit::fix_winding(&mut wall);
    kit::fix_winding(&mut lining);
    (wall, lining)
}

fn wall(set: &mut Set<'_, '_>) {
    let (wall, lining) = wall_meshes();
    set.scene
        .add(Mesh::new(Geometry::custom(wall), set.mats.stone).with_name("wall"));
    set.scene.add(
        Mesh::new(
            Geometry::custom(lining),
            set.mats.stone.with_color_hex(0x8a8a8a),
        )
        .with_name("wall-hole"),
    );

    // The cornice: a projecting course of dressed stone under the dome's ring.
    let r = ROOM_RADIUS;
    let cornice = kit::lathe(
        &[
            (r + 0.3, CORNICE_TOP),
            (r - 0.13, CORNICE_TOP),
            (r - 0.13, WALL_TOP + 0.13),
            (r - 0.09, WALL_TOP + 0.09),
            (r - 0.09, WALL_TOP + 0.04),
            (r - 0.02, WALL_TOP + 0.03),
            (r + 0.02, WALL_TOP - 0.01),
        ],
        AROUND,
    );
    set.scene.add(
        Mesh::new(
            Geometry::custom(cornice),
            set.mats
                .stone
                .with_color_hex(0xb9b6ae)
                .with_uv_scale(0.6, 0.6),
        )
        .with_name("cornice"),
    );

    // The ring girder the dome turns on, with its rollers and holding-down bolts.
    let girder = kit::lathe(
        &[
            (r + 0.3, DOME_BASE + 0.03),
            (r - 0.12, DOME_BASE + 0.03),
            (r - 0.12, DOME_BASE - 0.02),
            (r - 0.02, DOME_BASE - 0.03),
            (r - 0.02, CORNICE_TOP + 0.07),
            (r - 0.15, CORNICE_TOP + 0.06),
            (r - 0.15, CORNICE_TOP + 0.005),
            (r + 0.3, CORNICE_TOP + 0.005),
        ],
        AROUND,
    );
    set.scene
        .add(Mesh::new(Geometry::custom(girder), set.mats.rust).with_name("ring-girder"));
    let mut rollers = Batch::new();
    let wheel = kit::lathe(
        &[
            (0.0, -0.03),
            (0.075, -0.03),
            (0.085, -0.022),
            (0.085, 0.022),
            (0.075, 0.03),
            (0.03, 0.03),
            (0.03, 0.045),
            (0.0, 0.045),
        ],
        14,
    );
    let mid = (DOME_BASE + CORNICE_TOP) * 0.5 + 0.02;
    for k in 0..24 {
        let angle = (k as f32 + 0.37) / 24.0 * TAU;
        let inward = -dir(angle);
        let at = wall_point(angle, r - 0.07, mid);
        rollers.at(&wheel, at, Quat::from_rotation_arc(Vec3::Y, inward));
        rollers.cuboid(
            Vec3::new(0.05, 0.2, 0.2),
            at - inward * 0.02,
            Quat::from_rotation_y(-angle),
        );
    }
    set.detail(rollers, set.mats.iron, "ring-rollers");

    // Outside skins. Never seen; they are what shadows the room from the moon and the sky.
    let skin = kit::lathe(
        &[
            (r + WALL_THICK, -2.4),
            (r + WALL_THICK, DOME_BASE + 0.12),
            (r + 0.02, DOME_BASE + 0.12),
        ],
        48,
    );
    let hidden = set.scene.add(
        Mesh::new(
            Geometry::custom(skin),
            StandardMaterial::from_hex(0x3a3a3a).with_roughness(1.0),
        )
        .with_name("wall-outside"),
    );
    set.probe_lit.push(hidden);

    // The round wall collides as a ring of flat panels just outside the visible surface.
    const PANELS: u32 = 32;
    let width = 2.0 * (r + 0.25) * (TAU / PANELS as f32 * 0.5).tan() + 0.05;
    for i in 0..PANELS {
        let angle = i as f32 / PANELS as f32 * TAU;
        set.colliders.push(Collider::cuboid_yaw(
            wall_point(angle, r + 0.25, 2.5),
            Vec3::new(0.5, 5.0, width),
            -angle,
        ));
    }
}

/// The stair well: a pit with stone walls and steps going down into the dark.
fn stair_well(set: &mut Set<'_, '_>) {
    const DEPTH: f32 = 2.6;
    let Rect(x0, z0, x1, z1) = STAIR;
    let mut stone = Batch::new();
    let mut side = |width: f32, at: Vec3, facing: Vec3| {
        let mut mesh = uv::wall_m(width, DEPTH);
        // Carry the wall's courses on down.
        for v in &mut mesh.vertices {
            v.uv[1] += WALL_TOP;
        }
        stone.at(&mesh, at, Quat::from_rotation_arc(Vec3::Z, facing));
    };
    let mid = Vec3::new((x0 + x1) * 0.5, -DEPTH * 0.5, (z0 + z1) * 0.5);
    side(z1 - z0, Vec3::new(x0, mid.y, mid.z), Vec3::X);
    side(z1 - z0, Vec3::new(x1, mid.y, mid.z), Vec3::NEG_X);
    side(x1 - x0, Vec3::new(mid.x, mid.y, z0), Vec3::Z);
    side(x1 - x0, Vec3::new(mid.x, mid.y, z1), Vec3::NEG_Z);
    set.solid(stone, set.mats.stone.with_color_hex(0x9a9a9a), "stair-pit");

    // Steps down towards +Z, worn stone treads.
    let mut steps = Batch::new();
    let (rise, going) = (0.19, 0.27);
    for k in 0..9 {
        let top = -(k as f32 + 1.0) * rise;
        let z = z0 + (k as f32 + 0.5) * going;
        steps.cuboid(
            Vec3::new(x1 - x0, 0.5, going + 0.02),
            Vec3::new(mid.x, top - 0.25, z),
            Quat::IDENTITY,
        );
    }
    steps.cuboid(
        Vec3::new(x1 - x0, 0.2, z1 - z0),
        Vec3::new(mid.x, -DEPTH + 0.1, mid.z),
        Quat::IDENTITY,
    );
    set.solid(
        steps,
        set.mats
            .floor
            .with_uv_scale(0.9, 0.9)
            .with_color_hex(0xb0b0b0),
        "stair-steps",
    );

    // A rusted steel angle around the rim of the opening.
    let mut rim = Batch::new();
    let y = 0.006;
    let corners = [
        Vec3::new(x0, y, z0),
        Vec3::new(x1, y, z0),
        Vec3::new(x1, y, z1),
        Vec3::new(x0, y, z1),
    ];
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let inward = (mid.with_y(y) - (a + b) * 0.5).normalize_or(Vec3::X);
        // The flat leg lies on the floor, the other hangs down the pit wall.
        rim.bar(a - inward * 0.035, b - inward * 0.035, 0.012, 0.08, inward);
        rim.bar(
            a - Vec3::Y * 0.035,
            b - Vec3::Y * 0.035,
            0.07,
            0.012,
            inward,
        );
    }
    set.solid(rim, set.mats.rust, "stair-rim");
}

/// The dusk sky seen through the slit, and the moon.
fn sky(set: &mut Set<'_, '_>) -> BuildResult<()> {
    const DISTANCE: f32 = 26.0;
    const SPAN: f32 = 1.3;
    let map = set.ctx.texture(&mut set.scene, "sky.jpg", TexKind::Color)?;
    let (cols, rows) = (24u32, 16u32);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=rows {
        for i in 0..=cols {
            let (u, v) = (i as f32 / cols as f32, j as f32 / rows as f32);
            let angle = super::SLIT_ANGLE + (u - 0.5) * 2.0 * SPAN;
            let elevation = (1.0 - v) * 1.75;
            let p = dir(angle) * elevation.cos() + Vec3::Y * elevation.sin();
            mesh.vertices.push(Vertex::new(
                (p * DISTANCE).to_array(),
                (-p).to_array(),
                [u, v],
            ));
        }
    }
    let stride = (cols + 1) as u16;
    for j in 0..rows as u16 {
        for i in 0..cols as u16 {
            let a = j * stride + i;
            mesh.indices
                .extend([a, a + 1, a + stride + 1, a, a + stride + 1, a + stride]);
        }
    }
    kit::fix_winding(&mut mesh);
    let node = set.scene.add(
        Mesh::new(
            Geometry::custom(mesh),
            // Drawn unlit (a negative emissive strength): the colour is its brightness, and
            // the sun's disc is bright enough to bloom.
            StandardMaterial::new([4.0, 4.0, 4.0], 0.0, 1.0)
                .with_albedo_map(map)
                .with_emissive(-1.0),
        )
        .with_name("sky")
        .with_position(Vec3::Y * DOME_BASE)
        .with_cast_shadow(false),
    );
    set.probe_lit.push(node);

    beam(set)
}

/// The sunbeam in the dusty air: a few additive sheets hung in the light's path from the slit
/// down to where it lands. They are soft at the edges and fade along their length.
fn beam(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let map = set
        .ctx
        .texture(&mut set.scene, "beam.jpg", TexKind::Color)?;
    let along = dir(super::SLIT_ANGLE);
    let across = dir(super::SLIT_ANGLE + FRAC_PI_2);
    let sun = super::sun_dir();
    let (cos, sin) = (sun.dot(along), sun.y);
    let (from, to) = (0.1_f32, 1.3_f32);
    let (columns, rows) = (28u16, 10u16);
    let mut sheets = Batch::new();
    for offset in [-0.4_f32, -0.02, 0.36] {
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        for i in 0..=columns {
            let u = i as f32 / columns as f32;
            let theta = from + (to - from) * u;
            let start = Vec3::Y * (DOME_BASE + DOME_RADIUS * theta.sin())
                + along * (DOME_RADIUS * theta.cos());
            // The ray ends on the floor or on the far wall, whichever comes first.
            let to_floor = start.y / sin;
            let to_wall = (DOME_RADIUS * theta.cos() + ROOM_RADIUS - 0.05) / cos;
            let length = to_floor.min(to_wall);
            for j in 0..=rows {
                let t = length * j as f32 / rows as f32;
                let p = start - sun * t + across * offset;
                mesh.vertices.push(Vertex::new(
                    p.to_array(),
                    across.to_array(),
                    [u, 0.999 * t / length],
                ));
            }
        }
        let stride = rows + 1;
        for i in 0..columns {
            for j in 0..rows {
                let a = i * stride + j;
                mesh.indices
                    .extend([a, a + 1, a + stride + 1, a, a + stride + 1, a + stride]);
            }
        }
        sheets.at(&mesh, Vec3::ZERO, Quat::IDENTITY);
    }
    set.overlay(
        sheets,
        // A negative emissive strength draws the texture unlit; the colour sets its strength.
        StandardMaterial::new([0.95, 0.95, 0.95], 0.0, 1.0)
            .with_albedo_map(map)
            .with_emissive(-1.0)
            .additive()
            .with_depth_write(false)
            .with_double_sided(true),
        "sunbeam",
    );
    Ok(())
}

/// Builds the floor, the drum, the stair well and the sky.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<()> {
    floor(set)?;
    wall(set);
    stair_well(set);
    super::dome::build(set)?;
    sky(set)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_floor_leaves_the_stair_well_and_patches_open() {
        let mesh = floor_mesh(|x, z| STAIR.contains(x, z));
        let full = floor_mesh(|_, _| false);
        let cells = ((STAIR.2 - STAIR.0) / CELL * (STAIR.3 - STAIR.1) / CELL).round() as usize;
        assert_eq!(full.triangle_count() - mesh.triangle_count(), cells * 2);
    }

    #[test]
    fn the_wall_hole_is_round_and_faces_inward() {
        let (wall, lining) = wall_meshes();
        let axis_point = wall_point(SLIDE_ANGLE, 0.0, MOUTH_HEIGHT);
        let outward = dir(SLIDE_ANGLE);
        for v in &lining.vertices {
            let d = Vec3::from(v.pos) - axis_point;
            let across = d - outward * d.dot(outward);
            assert!((across.length() - HOLE_RADIUS).abs() < 2e-3);
        }
        // No wall triangle covers the hole's axis.
        for tri in wall.indices.as_chunks::<3>().0 {
            let p = |i: u16| Vec3::from(wall.vertices[i as usize].pos);
            let centre = (p(tri[0]) + p(tri[1]) + p(tri[2])) / 3.0;
            let d = centre - axis_point;
            let across = d - outward * d.dot(outward);
            assert!(across.length() > HOLE_RADIUS * 0.9 || d.dot(outward) < 0.0);
            let n = (p(tri[1]) - p(tri[0])).cross(p(tri[2]) - p(tri[0]));
            assert!(n.dot(-centre.with_y(0.0)) >= 0.0);
        }
    }
}
