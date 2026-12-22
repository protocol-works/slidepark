//! What a scene puts into one picture, mesh by mesh: to see what the triangles and draws of a
//! room are spent on. For measuring only.

use std::collections::BTreeMap;
use std::fmt::Write;

use relic::core::Frustum;
use relic::prelude::*;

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
    let mut add = |node: NodeId, triangles: usize, casts: bool| {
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
            row.shades += triangles;
        }
    };
    for mesh in scene.meshes() {
        add(mesh.node, triangles(&mesh.geometry), mesh.cast_shadow);
    }
    for mesh in scene.instanced_meshes() {
        let one = triangles(mesh.mesh.geometry());
        let all = one * mesh.mesh.instance_count();
        add(mesh.node, all, mesh.mesh.cast_shadow);
    }
    for skin in scene.skinned_meshes() {
        let count = skin.base_mesh.triangle_count();
        add(skin.node, count, skin.cast_shadow);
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
                "  spot {at} {:.1} to {:.0} m shadow {}",
                lamp.intensity, lamp.range, lamp.cast_shadow
            );
        }
    }
    for (at, lamp) in scene.point_lights().iter().enumerate() {
        if lamp.intensity > 0.0 {
            let _ = writeln!(
                text,
                "  point {at} {:.2} to {:.1} m",
                lamp.intensity, lamp.range
            );
        }
    }
    text
}

fn triangles(geometry: &Geometry) -> usize {
    match geometry {
        Geometry::Custom(mesh) => mesh.triangle_count(),
        other => other.to_mesh_data().triangle_count(),
    }
}
