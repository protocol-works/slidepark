//! What the hall costs: it is drawn twice where water mirrors it, and the nine bores behind its
//! mouths come on top.

use std::collections::BTreeMap;

use super::*;

/// Triangles of everything that shows at each visit, today and in 1988, and the dearest of it.
#[test]
fn stays_within_its_budget() {
    for pick in 0..4 {
        for then in [false, true] {
            let mut stage = Stage::new();
            let (seen, _) = stage.look(clue(pick, 3), then);
            let mut by_name: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
            for (node, name, ..) in &seen {
                let meshes = stage.zone.scene.meshes().iter();
                for mesh in meshes.filter(|mesh| mesh.node == *node) {
                    let Geometry::Custom(data) = &mesh.geometry else {
                        continue;
                    };
                    assert!(data.vertices.len() < 65_535, "{name}");
                    let entry = by_name.entry(name).or_default();
                    entry.0 += 1;
                    entry.1 += data.indices.len() / 3;
                }
            }
            let mut rows: Vec<_> = by_name.into_iter().collect();
            rows.sort_by_key(|(_, (_, triangles))| std::cmp::Reverse(*triangles));
            let total: usize = rows.iter().map(|(_, (_, triangles))| triangles).sum();
            println!("visit {pick}, then {then}: {total} triangles");
            for (name, (meshes, triangles)) in rows.iter().take(28) {
                println!("  {name}: {meshes} meshes, {triangles}");
            }
            // In 1988 no water mirrors it and nobody has strewn it.
            let most = if then { 720_000 } else { 710_000 };
            assert!(
                total < most,
                "{total} triangles at visit {pick}, then {then}"
            );
        }
    }
}

/// Not a promise: what costs most, for whoever has to make the hall cheaper. Run it with
/// `--ignored --nocapture`.
#[test]
#[ignore = "prints a list"]
fn what_the_hall_is_made_of() {
    let stage = Stage::new();
    let scene = &stage.zone.scene;
    let mut list: Vec<(String, usize, usize, usize)> = Vec::new();
    for mesh in scene.meshes() {
        let name = scene.graph().node(mesh.node).map(|n| n.name.clone());
        let name = name.unwrap_or_default();
        let tris = mesh.geometry.to_mesh_data().indices.len() / 3;
        let cast = if mesh.cast_shadow { tris } else { 0 };
        match list.iter_mut().find(|(n, ..)| *n == name) {
            Some(entry) => {
                (entry.1, entry.2, entry.3) = (entry.1 + 1, entry.2 + tris, entry.3 + cast);
            }
            None => list.push((name, 1, tris, cast)),
        }
    }
    list.sort_by_key(|(_, _, tris, _)| std::cmp::Reverse(*tris));
    for (name, count, tris, cast) in list.iter().take(90) {
        println!("{tris:>8} triangles, {cast:>7} of them cast, in {count:>3} of {name}");
    }
}
