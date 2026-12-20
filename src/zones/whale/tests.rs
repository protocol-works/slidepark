//! What must hold in Phase Two: today's hall gives nothing away, a wrong length is turned down
//! and never lost, and the whale touches nothing on its way round.

use std::collections::{BTreeSet, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use relic::prelude::*;

use super::pipes::{self, GAPS, HALF};
use super::puzzle;
use crate::assets::Assets;
use crate::interact::{install, show_then};
use crate::zone::{BuildCtx, Collider, Gate, Zone};

mod shaders;
mod stuck;
mod swims;

/// The hall with its puzzle, as the player first finds it. One test at a time has one: it is big.
fn hall() -> (MutexGuard<'static, ()>, Zone) {
    static TURN: Mutex<()> = Mutex::new(());
    let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let mut assets = Assets::new();
    let mut ctx = BuildCtx {
        assets: &mut assets,
        dir: "whale",
    };
    let mut zone = super::build(&mut ctx).unwrap_or_else(|e| panic!("{e}"));
    install(&mut zone);
    (turn, zone)
}

/// What `node` is called.
fn name(zone: &Zone, node: NodeId) -> &str {
    zone.scene.graph().node(node).map_or("", |n| &n.name)
}

/// Everything to be seen near the gap at `x`, measured from its middle: the colour and name of
/// each mesh there and the corners it has in reach.
fn round_gap(zone: &Zone, x: f32) -> Vec<String> {
    let middle = pipes::on(x);
    let (low, high) = (
        Vec3::new(-HALF - 0.1, -0.5, -0.54),
        Vec3::new(HALF + 0.1, 0.85, 0.6),
    );
    let mut seen = Vec::new();
    for mesh in zone.scene.meshes() {
        // The walls run past all three and know nothing of pipes.
        let called = name(zone, mesh.node);
        if !zone.scene.graph().world_visible(mesh.node)
            || called.starts_with("wall")
            || called == "floor"
        {
            continue;
        }
        let Geometry::Custom(data) = &mesh.geometry else {
            continue;
        };
        let world = zone.scene.world_matrix(mesh.node);
        let mut corners: Vec<[i32; 3]> = data
            .vertices
            .iter()
            .map(|v| world.transform_point3(Vec3::from(v.pos)) - middle)
            .filter(|p| p.cmpge(low).all() && p.cmple(high).all())
            .map(|p| (p * 200.0).round().to_array().map(|c| c as i32))
            .collect();
        corners.sort_unstable();
        corners.dedup();
        if !corners.is_empty() {
            seen.push(format!("{} {:?} {corners:?}", called, mesh.material.color));
        }
    }
    seen.sort();
    seen
}

#[test]
fn today_gives_nothing_away() {
    let (_turn, zone) = hall();
    let first = round_gap(&zone, GAPS[0]);
    assert!(
        first.iter().any(|m| m.starts_with("pipe-run")),
        "the run's ends are there: {first:?}"
    );
    assert!(first.len() > 2, "so are the plugs of the plates: {first:?}");
    for x in &GAPS[1..] {
        assert_eq!(
            first,
            round_gap(&zone, *x),
            "the gap at {x} looks different"
        );
    }
    for mesh in zone.scene.meshes() {
        let called = name(&zone, mesh.node);
        let past = called.starts_with("then-") || called.starts_with("bunting");
        assert!(
            !past || !zone.scene.graph().world_visible(mesh.node),
            "{called} shows today"
        );
    }
    // Nor do the words: every gap says the same.
    let sockets = puzzle::sockets();
    for s in &sockets {
        assert_eq!(
            (s.name, s.verb, s.missing),
            (sockets[0].name, sockets[0].verb, sockets[0].missing)
        );
    }
}

/// What is there in both times, as it is.
const IN_BOTH: &[&str] = &[
    // The building.
    "hall",
    "roof-beams",
    "roof-boards",
    "roof-purlins",
    "skylight-curbs",
    "rockwork",
    "slide-plug",
    "arrival-water",
    // The lamp over the slide, and the string of them along the deck.
    "way-glass",
    "festoon",
    "festoon-bulbs",
    // The run and what opens it, the balls and the chair are what they are.
    "valve-wheel",
    "ball-one",
    "ball-two",
    "ball-white",
    "chair-frame",
    "chair-shell",
];

/// Everything in `zone` that is drawn now.
fn drawn(zone: &Zone) -> HashSet<NodeId> {
    let scene = &zone.scene;
    let nodes = scene.meshes().iter().map(|m| m.node);
    nodes
        .chain(scene.skinned_meshes().iter().map(|m| m.node))
        .chain(scene.instanced_meshes().iter().map(|m| m.node))
        .filter(|n| scene.graph().world_visible(*n))
        .collect()
}

/// Goes through everything that is drawn, name by name: what is there today and in 1988 has to be
/// on the list, so nothing of the building site can be forgotten.
#[test]
fn the_building_site_is_gone_in_1988() {
    let (_turn, mut zone) = hall();
    let today = drawn(&zone);
    show_then(&mut zone);
    let then = drawn(&zone);
    let left: BTreeSet<&str> = today
        .intersection(&then)
        .map(|node| name(&zone, *node))
        .filter(|called| !IN_BOTH.contains(called))
        .collect();
    assert!(left.is_empty(), "still there in 1988: {left:#?}");
    for called in IN_BOTH {
        let there = today
            .intersection(&then)
            .any(|n| name(&zone, *n) == *called);
        assert!(there, "{called} is not in both");
    }
    // And whatever can be picked up is something in both times.
    for item in &zone.gameplay.items {
        for seen in [&today, &then] {
            let parts = item.parts.iter().filter(|n| seen.contains(n)).count();
            assert!(parts > 0, "{} is nothing", item.name);
        }
    }
}

/// The goggles turn the work lamps down; without them they are as bright as before.
#[test]
fn the_work_lamps_come_back_after_the_goggles() {
    let (_turn, mut zone) = hall();
    let bright = |zone: &Zone| -> Vec<f32> {
        (zone.scene.spot_lights().iter())
            .map(|l| l.intensity)
            .collect()
    };
    let today = bright(&zone);
    show_then(&mut zone);
    assert_ne!(bright(&zone), today);
    let Zone { scene, animate, .. } = &mut zone;
    if let Some(animate) = animate {
        animate(scene, 1.0);
    }
    assert_eq!(bright(&zone), today);
}

/// Whatever one walks into in 1988 is there to be seen: somewhere in the box of every collider
/// there has to be some of what is drawn then, or just above it, where a handrail runs over a
/// fence that is solid to the knee.
#[test]
fn nothing_invisible_is_in_the_way_in_1988() {
    let (_turn, mut zone) = hall();
    show_then(&mut zone);
    let scene = &zone.scene;
    let mut points: Vec<Vec3> = Vec::new();
    for m in scene.meshes() {
        if !scene.graph().world_visible(m.node) {
            continue;
        }
        let world = scene.world_matrix(m.node);
        if let Geometry::Custom(mesh) = &m.geometry {
            points.extend(
                mesh.vertices
                    .iter()
                    .map(|v| world.transform_point3(Vec3::from(v.pos))),
            );
        }
    }
    for collider in &zone.colliders {
        let Collider::Box {
            center,
            half_extents,
            rotation,
        } = collider
        else {
            continue;
        };
        // The walls, floors and the thin things on them aside.
        let half = *half_extents;
        if half.max_element() > 3.0 || half.y < 0.06 {
            continue;
        }
        let over = if half.y < 0.3 { 0.6 } else { 0.04 };
        let inside = points
            .iter()
            .filter(|p| {
                let q = rotation.inverse() * (**p - *center);
                let beside = q.x.abs() > half.x + 0.04 || q.z.abs() > half.z + 0.04;
                !beside && q.y > -half.y - 0.04 && q.y < half.y + over
            })
            .count();
        assert!(inside > 8, "nothing to see at {center}, {half} across");
    }
}

/// The goggles call things by their names of the time, and only things that are there.
#[test]
fn things_have_their_names_of_1988() {
    let (_turn, zone) = hall();
    let gameplay = &zone.gameplay;
    assert_eq!(gameplay.called("hard hat", false), "hard hat");
    assert_eq!(gameplay.called("hard hat", true), "sun hat");
    assert_eq!(gameplay.called("slide", true), "slide");
    for (now, _) in gameplay.then_names {
        let item = gameplay.items.iter().any(|item| item.name == *now);
        let toy = gameplay.toys.iter().any(|toy| toy.name == *now);
        assert!(item || toy, "there is no {now}");
    }
}

#[test]
fn a_wrong_length_is_offered_and_turned_down() {
    let (sockets, steps) = (puzzle::sockets(), puzzle::steps());
    for gap in 0..GAPS.len() {
        for length in 0..puzzle::LENGTHS.len() {
            let takers: Vec<_> = sockets[gap * 2..gap * 2 + 2]
                .iter()
                .filter(|s| s.accepts.contains(&length))
                .collect();
            assert_eq!(takers.len(), 1, "length {length} at gap {gap}");
            let free = steps.steps[takers[0].step].needs == 0;
            assert_eq!(free, length == gap, "length {length} at gap {gap}");
        }
    }
}

/// Where the ray from `eye` towards `to` enters the box, in metres.
fn enters(eye: Vec3, to: Vec3, solid: &Collider) -> Option<f32> {
    let Collider::Box {
        center,
        half_extents,
        ..
    } = solid
    else {
        return None;
    };
    let way = (to - eye).normalize();
    let (a, b) = (
        (*center - *half_extents - eye) / way,
        (*center + *half_extents - eye) / way,
    );
    let (near, far) = (a.min(b).max_element(), a.max(b).min_element());
    (near <= far && near >= 0.0).then_some(near)
}

#[test]
fn a_filled_gap_takes_nothing_more() {
    // The second socket of a gap must be hidden by the length that fills it: otherwise a spare
    // length could be fitted on top and open the valve.
    let sockets = puzzle::sockets();
    for pair in sockets.chunks(2) {
        let (own, other) = (&pair[0], &pair[1]);
        let Some(solid) = &own.solid else {
            panic!("nothing stands in the filled gap")
        };
        for i in 0..=24 {
            for j in 0..=8 {
                for eye in [0.9, 1.62, 2.4] {
                    let x = own.focus.x + (i as f32 - 12.0) * 0.2;
                    let z = pipes::RUN.1 + 0.75 + j as f32 * 0.25;
                    let eye = Vec3::new(x, eye, z);
                    let clear = (other.focus - eye).length() - other.radius - 0.05;
                    if clear + 0.05 > 2.2 {
                        continue;
                    }
                    let hit = enters(eye, other.focus, solid);
                    assert!(
                        hit.is_some_and(|d| d < clear),
                        "seen from {eye}: {hit:?} against {clear}"
                    );
                }
            }
        }
    }
}

/// Whether `p` is inside `solid`, or nearer to it than `room`.
fn touches(solid: &Collider, p: Vec3, room: f32) -> bool {
    match solid {
        Collider::Box {
            center,
            half_extents,
            rotation,
        } => (rotation.inverse() * (p - *center))
            .abs()
            .cmplt(*half_extents + Vec3::splat(room))
            .all(),
        Collider::Mesh {
            mesh,
            position,
            rotation,
            scale,
        } => {
            // Near enough: its bounds.
            let local = rotation.inverse() * (p - *position) / *scale;
            let (lo, hi) = mesh
                .vertices
                .iter()
                .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), v| {
                    (lo.min(Vec3::from(v.pos)), hi.max(Vec3::from(v.pos)))
                });
            local.cmpgt(lo - room).all() && local.cmplt(hi + room).all()
        }
    }
}

#[test]
fn every_mesh_fits_its_indices() {
    let (_turn, zone) = hall();
    for mesh in zone.scene.meshes() {
        let called = name(&zone, mesh.node);
        if let Geometry::Custom(data) = &mesh.geometry {
            assert!(
                data.vertices.len() < 65_535,
                "{called} has {}",
                data.vertices.len()
            );
            let sound = data
                .vertices
                .iter()
                .all(|v| Vec3::from(v.pos).is_finite() && Vec3::from(v.normal).is_finite());
            assert!(sound, "{called} has a corner that is nowhere");
        }
    }
}

/// The game hides whatever stands in the tubes while the player rides through them, so nothing that
/// is part of a bigger mesh may stand there.
#[test]
fn only_the_plugs_stand_in_the_tubes() {
    let (_turn, zone) = hall();
    let gates = zone.way_in.iter().chain(&zone.ways_out);
    let mut wrong = Vec::new();
    for gate in gates {
        let Gate::Chute(chute) = gate else {
            panic!("a slide")
        };
        let (from, to) = (chute.path[0], chute.path[chute.path.len() - 1]);
        let along = (to - from).normalize();
        for mesh in zone.scene.meshes() {
            let called = name(&zone, mesh.node);
            let Geometry::Custom(data) = &mesh.geometry else {
                continue;
            };
            let world = zone.scene.world_matrix(mesh.node);
            let at =
                |k: u16| world.transform_point3(Vec3::from(data.vertices[k as usize].pos)) - from;
            for corners in data.indices.as_chunks::<3>().0 {
                // Through the middle of the tube, so a pane right across it is found as well.
                let [a, b, c] = corners.map(&at);
                let (da, db, dc) = (a.dot(along), b.dot(along), c.dot(along));
                let [p, q, r] = [a - along * da, b - along * db, c - along * dc];
                let sides = [
                    p.cross(q).dot(along),
                    q.cross(r).dot(along),
                    r.cross(p).dot(along),
                ];
                let covers = sides.iter().all(|s| *s > 1e-6) || sides.iter().all(|s| *s < -1e-6);
                let corner_in = [(p, da), (q, db), (r, dc)].iter().any(|(p, d)| {
                    p.length() < chute.radius - 0.1
                        && (0.02..(to - from).length() - 0.02).contains(d)
                });
                let depth = (da + db + dc) / 3.0;
                let crosses = covers && (0.02..(to - from).length() - 0.02).contains(&depth);
                // The water and its jets are meant to be there, and are meshes of their own.
                let own = matches!(
                    called,
                    "slide-water" | "arrival-water" | "run-water" | "slide-plug"
                );
                if (corner_in || crosses) && !own {
                    wrong.push(format!("{called} {:.2} m along at {:?}", depth, a + from));
                    break;
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What is smoothed once the bake has read it is found by its look, which nothing else checks:
/// the blocks of the stall, the boards, the notice board and the dust sheet.
#[test]
fn what_the_bake_has_read_is_smoothed_after_it() {
    let (_turn, zone) = hall();
    for relief in [0.06_f32, 0.45, 0.16, 0.22] {
        let smoothed = |m: &MeshEntry| (m.material.normal_scale - relief).abs() < 1e-6;
        let found = zone.scene.meshes().iter().any(smoothed);
        assert!(found, "nothing has a relief of {relief}");
    }
}

/// All there is, as if it were in view at once, counted as the renderer does: every mesh twice, for
/// depth and for colour, and whatever throws a shadow once more for each of the three lamps.
#[test]
fn the_hall_is_light_enough() {
    let (_turn, mut zone) = hall();
    for then in [false, true] {
        if then {
            show_then(&mut zone);
        }
        let scene = &zone.scene;
        let triangles = |g: &Geometry| {
            if let Geometry::Custom(d) = g {
                d.indices.len() / 3
            } else {
                12
            }
        };
        let shown = |node: NodeId| scene.graph().world_visible(node);
        let mut all: Vec<(usize, bool, &str)> = Vec::new();
        for m in scene.meshes().iter().filter(|m| shown(m.node)) {
            all.push((triangles(&m.geometry), m.cast_shadow, name(&zone, m.node)));
        }
        for m in scene.skinned_meshes().iter().filter(|m| shown(m.node)) {
            all.push((
                m.base_mesh.indices.len() / 3,
                m.cast_shadow,
                name(&zone, m.node),
            ));
        }
        for m in scene.instanced_meshes().iter().filter(|m| shown(m.node)) {
            let count = triangles(m.mesh.geometry()) * m.mesh.instance_count();
            all.push((count, m.mesh.cast_shadow, name(&zone, m.node)));
        }
        let seen: usize = all.iter().map(|m| m.0).sum();
        let thrown: usize = all.iter().filter(|m| m.1).map(|m| m.0).sum();
        println!(
            "{} meshes of {seen} triangles, {thrown} of them throw shadows",
            all.len()
        );
        all.sort_unstable_by_key(|m| std::cmp::Reverse(m.0));
        let mut kinds = std::collections::BTreeMap::new();
        for m in &all {
            let kind = kinds.entry((m.2, m.1)).or_insert((0, 0));
            *kind = (kind.0 + 1, kind.1 + m.0);
        }
        println!("{kinds:?}");
        assert!(
            2 * seen + 3 * thrown < 1_700_000,
            "{seen} seen, {thrown} in the shadows, then: {then}"
        );
        assert!(all.len() < 200, "{} meshes, then: {then}", all.len());
    }
}
