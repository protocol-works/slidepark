//! Automated 3D clearance regression tests for outdoor rides (`slide-cinema-depot` roof/wall
//! breach and the full 383 m `tram-depot-observatory` track envelope).

use std::f32::consts::TAU;

use relic::prelude::*;

use crate::bake::BakeQuality;
use crate::world::{LoadOptions, World};

fn load_link(index: usize) -> World {
    World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-clearance-test-cache"),
        only_zone: None,
        only_link: Some(index),
        ..LoadOptions::default()
    })
    .expect("link scene builds")
}

/// World-space triangle list and bounding box extracted from one named scene mesh.
struct WorldMesh {
    name: String,
    min: Vec3,
    max: Vec3,
    tris: Vec<[Vec3; 3]>,
}

fn collect_meshes(scene: &Scene, names: &[&str]) -> Vec<WorldMesh> {
    let mut out = Vec::new();
    for entry in scene.meshes() {
        let Some(node) = scene.graph().node(entry.node) else {
            continue;
        };
        if !names.contains(&node.name.as_str()) {
            continue;
        }
        let Geometry::Custom(mesh) = &entry.geometry else {
            continue;
        };
        let world = scene.world_matrix(entry.node);
        let mut min = Vec3::splat(f32::MAX);
        let mut max = Vec3::splat(f32::MIN);
        let mut tris = Vec::with_capacity(mesh.indices.len() / 3);
        for tri in mesh.indices.as_chunks::<3>().0 {
            let a = world.transform_point3(Vec3::from(mesh.vertices[tri[0] as usize].pos));
            let b = world.transform_point3(Vec3::from(mesh.vertices[tri[1] as usize].pos));
            let c = world.transform_point3(Vec3::from(mesh.vertices[tri[2] as usize].pos));
            min = min.min(a).min(b).min(c);
            max = max.max(a).max(b).max(c);
            tris.push([a, b, c]);
        }
        if !tris.is_empty() {
            out.push(WorldMesh {
                name: node.name.clone(),
                min,
                max,
                tris,
            });
        }
    }
    out
}

/// Möller–Trumbore segment intersection test (`t in [0.0, 1.0]`).
fn segment_hits_tri(p0: Vec3, p1: Vec3, [v0, v1, v2]: [Vec3; 3]) -> Option<f32> {
    let dir = p1 - p0;
    let e1 = v1 - v0;
    let e2 = v2 - v0;
    let h = dir.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-7 {
        return None;
    }
    let inv = 1.0 / det;
    let s = p0 - v0;
    let u = inv * s.dot(h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = inv * dir.dot(q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = inv * e2.dot(q);
    (0.0..=1.0).contains(&t).then_some(t)
}

fn first_hit(meshes: &[WorldMesh], p0: Vec3, p1: Vec3) -> Option<(&str, Vec3)> {
    let seg_min = p0.min(p1);
    let seg_max = p0.max(p1);
    for mesh in meshes {
        if seg_max.x < mesh.min.x
            || seg_min.x > mesh.max.x
            || seg_max.y < mesh.min.y
            || seg_min.y > mesh.max.y
            || seg_max.z < mesh.min.z
            || seg_min.z > mesh.max.z
        {
            continue;
        }
        for &tri in &mesh.tris {
            if let Some(t) = segment_hits_tri(p0, p1, tri) {
                return Some((mesh.name.as_str(), p0.lerp(p1, t)));
            }
        }
    }
    None
}

/// Along the approach to the Depot roof breach in `slide-cinema-depot`, no exterior Depot wall,
/// roof sheet, purlin, or iron truss may intrude into the open circular slide bore.
#[test]
fn slide_cinema_depot_bore_is_clear_of_depot_exterior() {
    let world = load_link(2);
    let loaded = world.link(2).expect("slide-cinema-depot link loaded");
    let meshes = collect_meshes(
        &loaded.link.scene,
        &[
            "exterior-brick",
            "depot-inside",
            "depot-roof",
            "depot-roof-inside",
            "depot-iron",
            "depot-doors",
            "depot-wood",
            "depot-glass",
        ],
    );
    assert!(!meshes.is_empty(), "expected exterior depot meshes");

    let rail = &loaded.link.rail;
    let len = rail.length();
    let start = (len - 28.0).max(0.0);
    const STEP: f32 = 0.5;
    const BORE_R: f32 = 0.72;

    let mut s = start;
    while s < len - 0.05 {
        let next = (s + STEP).min(len);
        let (p0, (_, r0, u0)) = (rail.position(s), rail.frame(s));
        let (p1, (_, r1, u1)) = (rail.position(next), rail.frame(next));
        // Center ray + 8 rays around the inner circular bore.
        if let Some((name, hit)) = first_hit(&meshes, p0, p1) {
            panic!("slide-cinema-depot bore center hit '{name}' at s={s:.1} ({hit})");
        }
        for k in 0..8 {
            let a = k as f32 / 8.0 * TAU;
            let a0 = p0 + (r0 * a.cos() + u0 * a.sin()) * BORE_R;
            let a1 = p1 + (r1 * a.cos() + u1 * a.sin()) * BORE_R;
            if let Some((name, hit)) = first_hit(&meshes, a0, a1) {
                panic!("slide-cinema-depot bore rim hit '{name}' at s={s:.1} ({hit})");
            }
        }
        s = next;
    }
}

/// Along the entire 383 m `tram-depot-observatory` track (from Depot departure through the doors
/// to Observatory arrival including the front 5.3 m of the tram car inside the stone portal), no
/// exterior wall, observatory drum, moulding, weather skin, or portal back wall may intersect the
/// car's clearance envelope.
#[test]
fn tram_rail_is_clear_of_exterior_walls_and_portal() {
    let world = load_link(3);
    let loaded = world.link(3).expect("tram-depot-observatory link loaded");
    let meshes = collect_meshes(
        &loaded.link.scene,
        &[
            "exterior-brick",
            "exterior-stone",
            "depot-inside",
            "depot-doors",
            "observatory-drum",
            "observatory-trim",
            "portal",
            "portal-lining",
            "weather",
        ],
    );
    assert!(!meshes.is_empty(), "expected exterior building meshes");

    let mut pts = super::hill::track().to_vec();
    let n = pts.len();
    assert!(n > 20, "expected full tram track");
    // Extend 5.3 m past the passenger's stopping point to cover the front of the tram car.
    let end = pts[n - 1];
    let dir = Vec3::new(end.x - pts[n - 8].x, 0.0, end.z - pts[n - 8].z).normalize();
    for step in 1..=6 {
        let d = (step as f32 * 0.9).min(5.3);
        pts.push(end + dir * d);
    }

    for (i, pair) in pts.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let along = Vec3::new(b.x - a.x, 0.0, b.z - a.z).normalize_or(Vec3::Z);
        let right = along.cross(Vec3::Y).normalize_or(Vec3::X);
        for x_off in [-1.05_f32, 0.0, 1.05] {
            for y_off in [0.75_f32, 1.8, 2.9] {
                let offset = right * x_off + Vec3::Y * y_off;
                if let Some((name, hit)) = first_hit(&meshes, a + offset, b + offset) {
                    panic!(
                        "tram clearance envelope hit '{name}' at segment {i} (x_off={x_off}, y_off={y_off}, hit={hit})"
                    );
                }
            }
        }
    }
}

/// The trestle under the teal slide holds it up from outside.
#[test]
fn the_trestle_of_the_cinema_stays_outside_its_slide() {
    let index = crate::zones::ZONES
        .iter()
        .position(|zone| zone.name == "cinema")
        .expect("there is a cinema");
    let mut assets = crate::assets::Assets::new();
    let mut ctx = crate::zone::BuildCtx {
        assets: &mut assets,
        dir: "cinema",
    };
    let room = (crate::zones::ZONES[index].build)(&mut ctx).expect("the cinema builds");
    let gates = super::seam::Gates::of("cinema", &room);
    let crate::zone::Gate::Chute(chute) = &gates.way_in else {
        panic!("one arrives there by a slide");
    };
    let steel = collect_meshes(&room.scene, &["slide-steel"]);
    assert!(!steel.is_empty(), "expected the trestle");
    for pair in chute.path.windows(2) {
        let way = pair[1] - pair[0];
        let right = way.cross(Vec3::Y).normalize();
        let up = right.cross(way).normalize();
        for k in 0..24 {
            let a = k as f32 / 24.0 * TAU;
            let off = (right * a.cos() + up * a.sin()) * 0.76;
            let hit = first_hit(&steel, pair[0] + off, pair[1] + off)
                .or_else(|| first_hit(&steel, pair[0], pair[0] + off));
            assert!(hit.is_none(), "it comes through at {hit:?}");
        }
    }
}
