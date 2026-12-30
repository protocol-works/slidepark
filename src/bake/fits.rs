//! Whether the lights the page downloads belong to the rooms as they are built. They are found by the
//! name of the room alone, and a light made before a wall was moved lies on the wrong surfaces.

use std::path::Path;

use super::*;
use crate::assets::Assets;
use crate::zone::BuildCtx;
use crate::zones::ZONES;

/// Texels per metre the mesh `entry` of `scene` can have been given a square of `side` texels for: more than
/// the first, up to the second. `None` if it has nothing to lay a light on.
fn density(scene: &Scene, entry: &MeshEntry, side: f64) -> Option<(f64, f64)> {
    let mesh = entry.geometry.to_mesh_data();
    let world = scene.world_matrix(entry.node);
    let (mut metres, mut share) = (0.0_f64, 0.0_f64);
    for corners in mesh.indices.as_chunks::<3>().0 {
        let ids = corners.map(usize::from);
        let [a, b, c] = ids.map(|i| world.transform_point3(Vec3::from(mesh.vertices[i].pos)));
        metres += f64::from((b - a).cross(c - a).length()) * 0.5;
        let [a, b, c] = ids.map(|i| Vec2::from(mesh.lightmap_uv(i)));
        share += f64::from((b - a).perp_dot(c - a).abs()) * 0.5;
    }
    let long = (metres / share).sqrt();
    // The engine rounds up, but for a thousandth of a texel; another machine adds up a little differently.
    (metres > 0.0 && share > 1e-9)
        .then(|| ((side - 1.0) / long - 1e-3, (side + 2e-3) / long + 1e-3))
}

/// What is wrong with `light` for `scene`, whose meshes `lit` have their lightmap coordinates. Every mesh
/// has a square in the atlas whose side goes by its size, so many texels to the metre for all of them, and its
/// size goes by how its texture coordinates are laid out. No light is traced for this.
fn misfit(scene: &Scene, lit: &[NodeId], light: &BakedLight) -> Option<String> {
    let mut squares = light.placements.iter();
    let (mut least, mut most) = (0.0_f64, f64::INFINITY);
    for (index, entry) in scene.meshes().iter().enumerate() {
        let hidden = entry.shader.is_some() || !scene.graph().world_visible(entry.node);
        if hidden || !lit.contains(&entry.node) || density(scene, entry, 1.0).is_none() {
            continue;
        }
        let name = || {
            scene
                .graph()
                .node(entry.node)
                .map_or("", |node| node.name.as_str())
        };
        let Some((at, [wide, high], _)) = squares.next() else {
            return Some(format!("nothing for '{}', mesh {index}", name()));
        };
        if *at as usize != index {
            return Some(format!(
                "a light for mesh {at} and none for '{}', mesh {index}",
                name()
            ));
        }
        let side = (f64::from(*wide) * f64::from(light.width)).round();
        if side != (f64::from(*high) * f64::from(light.height)).round() {
            return Some(format!("the square of '{}' is none", name()));
        }
        let (low, up) = density(scene, entry, side)?;
        (least, most) = (least.max(low), most.min(up));
        if least > most {
            return Some(format!("'{}', mesh {index}, has another size now", name()));
        }
    }
    let left = squares.count();
    (left > 0).then(|| format!("a light for {left} meshes too many"))
}

/// If this fails, a room has changed since its light was baked. Bake it again with
/// `cargo run --release -- --export-web web`, and commit the light of the rooms this names.
#[test]
fn the_shipped_lights_are_those_of_the_rooms() {
    let files = Files::disk(Path::new(env!("CARGO_MANIFEST_DIR")).join("web"));
    let mut assets = Assets::new().with_max_texels(Some(64));
    let mut wrong = Vec::new();
    for room in &ZONES {
        let mut ctx = BuildCtx {
            assets: &mut assets,
            dir: room.name,
        };
        let mut zone = (room.build)(&mut ctx).expect("a room");
        if !zone.bake.enabled {
            continue;
        }
        let (settings, spacing) = BakeQuality::Shipped.settings(&zone.bake);
        let lit = receivers(&zone.scene, &zone.bake);
        generate_lightmap_uvs(&mut zone.scene, &settings.with_receivers(lit.clone()));
        let Some(light) = cache::shipped(&files, room.name) else {
            wrong.push(format!("{}: there is none", room.name));
            continue;
        };
        let (min, max) = zone
            .bake
            .volume
            .unwrap_or_else(|| default_volume(&zone.scene));
        let probes = (
            min.to_array(),
            max.to_array(),
            probe_counts(min, max, spacing),
        );
        if probes != (light.volume_min, light.volume_max, light.volume_counts) {
            wrong.push(format!("{}: its probes are elsewhere", room.name));
        }
        wrong.extend(misfit(&zone.scene, &lit, &light).map(|why| format!("{}: {why}", room.name)));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
