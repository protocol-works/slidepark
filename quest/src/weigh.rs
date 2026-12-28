//! What a scene puts into one picture, mesh by mesh: to see what the triangles and draws of a
//! room are spent on. For measuring only.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use relic::core::Frustum;
use relic::prelude::*;
use slidepark::film::{FilmPatch, Filmed};

/// Meshes of one name.
#[derive(Clone, Copy, Debug, Default)]
struct Row {
    /// How many there are in the picture, and how many triangles they have.
    seen: usize,
    triangles: usize,
    /// How many throw a shadow, seen or not, and with how many triangles.
    casters: usize,
    shades: usize,
}

/// The heaviest names of `scene` for `camera`, one line each, and its lamps that burn.
pub fn list(scene: &Scene, camera: &Camera) -> String {
    let frustum = Frustum::from_camera(camera);
    let mut rows: BTreeMap<String, Row> = BTreeMap::new();
    // Of instances with coarser shapes, only those in the picture count, each in its own shape.
    let mut add = |node: NodeId, (triangles, all): (usize, usize), casts: bool| {
        if triangles == 0 || !scene.graph().world_visible(node) {
            return;
        }
        let name = (scene.graph().node(node)).map_or("?", |n| n.name.as_str());
        let name = if name.is_empty() { "(no name)" } else { name };
        let row = rows.entry(name.to_owned()).or_default();
        let seen = (scene.node_world_aabb(node)).is_none_or(|b| frustum.intersects_aabb(&b));
        if seen {
            row.seen += 1;
            row.triangles += triangles;
        }
        if casts {
            row.casters += 1;
            row.shades += all;
        }
    };
    for mesh in scene.meshes() {
        let all = triangles(&mesh.geometry);
        add(mesh.node, (all, all), mesh.cast_shadow);
    }
    for mesh in scene.instanced_meshes() {
        let one = triangles(mesh.mesh.geometry());
        let all = one * mesh.mesh.instance_count();
        let world = scene.world_matrix(mesh.node);
        let near = levels(&mesh.mesh, world, (&frustum, camera.eye));
        let near = near.iter().map(|(_, count, one)| count * one).sum();
        add(mesh.node, (near, all), mesh.mesh.cast_shadow);
    }
    for skin in scene.skinned_meshes() {
        let count = skin.base_mesh.triangle_count();
        add(skin.node, (count, count), skin.cast_shadow);
    }
    let mut rows: Vec<_> = rows.into_iter().collect();
    rows.sort_by_key(|(_, row)| std::cmp::Reverse(row.triangles + row.shades));
    let sum = |of: fn(&Row) -> usize| rows.iter().map(|(_, row)| of(row)).sum::<usize>();
    let mut text = format!(
        "  seen {} with {} k, casters {} with {} k\n",
        sum(|r| r.seen),
        sum(|r| r.triangles) / 1000,
        sum(|r| r.casters),
        sum(|r| r.shades) / 1000,
    );
    for (name, row) in &rows {
        let _ = writeln!(
            text,
            "  {name:<30} {:>3} {:>8}   casts {:>3} {:>8}",
            row.seen, row.triangles, row.casters, row.shades
        );
    }
    for mesh in scene.instanced_meshes() {
        if mesh.mesh.lod_levels().is_empty() || !scene.graph().world_visible(mesh.node) {
            continue;
        }
        let name = (scene.graph().node(mesh.node)).map_or("?", |n| n.name.as_str());
        let world = scene.world_matrix(mesh.node);
        let levels = levels(&mesh.mesh, world, (&frustum, camera.eye));
        if levels.iter().map(|level| level.1 * level.2).sum::<usize>() > 0 {
            let _ = write!(text, "  levels of {name}:");
            for (from, count, one) in levels {
                let _ = write!(text, "  {from:.0} m {count} x {one}");
            }
            text.push('\n');
        }
    }
    text.push_str(&lit(scene, camera.eye));
    text
}

/// The lamps that burn in `scene`, how far they are from `eye`, and the patches of colour in its film.
pub fn lit(scene: &Scene, eye: Vec3) -> String {
    let mut text = String::new();
    let sun = scene.directional_light;
    let _ = writeln!(
        text,
        "  sun {:.2} shadow {}",
        sun.intensity, sun.cast_shadow
    );
    for (at, lamp) in scene.spot_lights().iter().enumerate() {
        if lamp.intensity > 0.0 {
            let _ = writeln!(
                text,
                "  spot {at} {:.1} to {:.0} m, {:.2} wide, at {:.1}, {:.1} m away, shadow {}",
                lamp.intensity,
                lamp.range,
                lamp.outer_angle,
                lamp.position,
                lamp.position.distance(eye),
                lamp.cast_shadow
            );
        }
    }
    for (at, lamp) in scene.point_lights().iter().enumerate() {
        if lamp.intensity > 0.0 {
            let _ = writeln!(
                text,
                "  point {at} {:.2} to {:.1} m, at {:.1}, {:.1} m away",
                lamp.intensity,
                lamp.range,
                lamp.position,
                lamp.position.distance(eye)
            );
        }
    }
    if let Some(film) = scene.film() {
        let patches = (film.patches.iter())
            .filter(|patch| FilmPatch::is_active(patch))
            .count();
        let _ = writeln!(text, "  film with {patches} patches");
    }
    text
}

/// How `mesh`, which hangs at `world`, is drawn from `eye`: for each of its shapes from where on it is
/// drawn, how many instances have it, and its triangles. Those outside `frustum` do not count if the
/// mesh is culled one by one.
fn levels(
    mesh: &InstancedMesh,
    world: Mat4,
    (frustum, eye): (&Frustum, Vec3),
) -> Vec<(f32, usize, usize)> {
    let mut levels = vec![(0.0, 0, triangles(mesh.geometry()))];
    let others = mesh.lod_levels().iter();
    levels.extend(others.map(|level| (level.threshold.value(), 0, triangles(&level.geometry))));
    let radius = match mesh.geometry() {
        Geometry::Custom(shape) => (shape.vertices.iter())
            .map(|v| Vec3::from(v.pos).length())
            .fold(0.0, f32::max),
        _ => 1.0,
    };
    for own in mesh.matrices() {
        let whole = world * *own;
        let at = whole.w_axis.truncate();
        let grown = radius * whole.x_axis.truncate().length();
        if mesh.frustum_culled && !frustum.intersects_sphere(at, grown) {
            continue;
        }
        let far = at.distance(eye);
        if let Some(level) = levels.iter_mut().rev().find(|(from, ..)| far >= *from) {
            level.1 += 1;
        }
    }
    levels
}

fn triangles(geometry: &Geometry) -> usize {
    match geometry {
        Geometry::Custom(mesh) => mesh.triangle_count(),
        other => other.to_mesh_data().triangle_count(),
    }
}

/// What `scene` takes in memory, the largest first: its pictures, for the GPU and beside them for
/// the CPU, and its meshes.
pub fn memory(scene: &Scene) -> String {
    const MIB: f32 = 1024.0 * 1024.0;
    let mut text = String::new();
    let mut known = BTreeSet::new();
    let mut pictures: Vec<(usize, usize, String)> = (scene.textures().iter().enumerate())
        .filter(|(_, picture)| known.insert(picture.content_id()))
        .map(|(at, picture)| {
            let (width, height) = (picture.width(), picture.height());
            let packed = (picture.compressed()).map(|c| c.format().level_byte_len(width, height));
            let one = packed.unwrap_or((width * height * 4) as usize);
            let whole = if picture.mip_level_count() > 1 {
                one * 4 / 3
            } else {
                one
            };
            let kind = if packed.is_some() { "packed" } else { "plain" };
            let said = format!("{at:>4} {width:>5} x {height:<5} {kind}");
            (whole, picture.rgba().len(), said)
        })
        .collect();
    pictures.sort_by_key(|(gpu, cpu, _)| std::cmp::Reverse(gpu + cpu));
    let mib = |bytes: usize| bytes as f32 / MIB;
    let _ = writeln!(
        text,
        "  {} pictures: {:.1} MiB for the GPU, {:.1} MiB beside it",
        pictures.len(),
        mib(pictures.iter().map(|p| p.0).sum()),
        mib(pictures.iter().map(|p| p.1).sum())
    );
    for (gpu, cpu, said) in pictures.iter().take(24) {
        let _ = writeln!(text, "  {said} {:>7.2} {:>7.2}", mib(*gpu), mib(*cpu));
    }
    let mut shapes: BTreeMap<&str, (usize, usize, usize, usize)> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let single = scene.meshes().iter().map(|m| (m.node, &m.geometry));
    let many = (scene.instanced_meshes().iter()).map(|m| (m.node, m.mesh.geometry()));
    for (node, geometry) in single.chain(many) {
        let Geometry::Custom(mesh) = geometry else {
            continue;
        };
        let name = (scene.graph().node(node)).map_or("?", |n| n.name.as_str());
        let row = shapes.entry(name).or_default();
        row.0 += 1;
        if seen.insert(std::sync::Arc::as_ptr(mesh)) {
            row.1 += size_of_val(&mesh.vertices[..]) + size_of_val(&mesh.indices[..]);
            row.2 += mesh.triangle_count();
            row.3 += usize::from(mesh.has_cached_bvh()) * mesh.triangle_count();
        }
    }
    let mut shapes: Vec<_> = shapes.into_iter().collect();
    shapes.sort_by_key(|(_, row)| std::cmp::Reverse(row.1));
    let sum = |of: fn(&(usize, usize, usize, usize)) -> usize| {
        shapes.iter().map(|(_, row)| of(row)).sum::<usize>()
    };
    let _ = writeln!(
        text,
        "  shapes: {:.1} MiB, {} k triangles, {} k of them with a hierarchy",
        mib(sum(|r| r.1)),
        sum(|r| r.2) / 1000,
        sum(|r| r.3) / 1000
    );
    for (name, row) in shapes.iter().take(16) {
        let (bytes, k) = (mib(row.1), row.2 / 1000);
        let _ = writeln!(text, "  {name:<30} {:>3} {bytes:>7.2} {k:>5} k", row.0);
    }
    let skins = scene.skinned_meshes();
    let bones: usize = skins.iter().map(|s| s.base_mesh.triangle_count()).sum();
    let _ = writeln!(text, "  {} skins with {} k", skins.len(), bones / 1000);
    text
}
