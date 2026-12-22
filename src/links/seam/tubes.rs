//! Building the hidden bend of a ride twice, into the room and into the ride, and clearing out of
//! its way what stands there.

use relic::prelude::*;

use super::crossing::{extent, intruders, named, nodes_since};
use super::{CAP_SIZE, Lining, Opening, SLEEVE};
use crate::links::Bore;
use crate::links::join::{self, Approach};
use crate::links::reels::Trace;
use crate::links::tube::TubeStyle;
use crate::zone::{BuildCtx, BuildResult, Zone};

/// What lining a link leaves to see to: the things that cross the tube, with where each does so for
/// the last time, and the lining itself.
pub(super) type Lined = (Vec<(NodeId, f32)>, Vec<NodeId>);

/// The hidden meshes that stand exactly where `node` does under the same name: how it looks at
/// another time ([`crate::interact::kit::twin`]). What a ride does to one it does to all.
fn twins(scene: &Scene, node: NodeId) -> Vec<NodeId> {
    let name = |node| scene.graph().node(node).map(|n| n.name.as_str());
    let Some(own) = scene.node_world_aabb(node) else {
        return Vec::new();
    };
    scene
        .meshes()
        .iter()
        .map(|m| m.node)
        .filter(|other| {
            *other != node
                && name(*other) == name(node)
                && !scene.graph().world_visible(*other)
                && scene
                    .node_world_aabb(*other)
                    .is_some_and(|aabb| aabb.min == own.min && aabb.max == own.max)
        })
        .collect()
}

/// Sorts what stands in a zone's tube into end caps, which are taken out for good, and screens,
/// which are shown again and hidden only while the rider is inside. What the game moves about
/// (`moving`: the grating that slides out of a mouth, say) is never an end cap.
fn screens(
    scene: &mut Scene,
    found: Vec<(NodeId, f32, f32)>,
    moving: &[NodeId],
    what: &str,
) -> Vec<(NodeId, f32)> {
    let mut kept = Vec::new();
    for (node, at, last) in found {
        let name = scene
            .graph()
            .node(node)
            .map_or_else(String::new, |n| n.name.clone());
        let size = extent(scene, node).unwrap_or(0.0);
        if size < CAP_SIZE && !moving.contains(&node) {
            println!("  {what}: '{name}' ({size:.1} m) stands in the tube at {at:.1} m: removed");
            for node in twins(scene, node).into_iter().chain([node]) {
                scene.remove_node(node);
            }
        } else {
            println!(
                "  {what}: '{name}' ({size:.1} m) crosses the tube from {at:.1} to {last:.1} m: hidden while inside"
            );
            kept.extend(twins(scene, node).into_iter().map(|twin| (twin, last)));
            scene.set_visible(node, true);
            kept.push((node, last));
        }
    }
    kept
}

/// Removes the dark length and the plug with which the tube builder closes the end of the
/// link's own tube at `at`, where `back` points out of the tube: the ride carries on there.
fn open_course_end(scene: &mut Scene, at: Vec3, back: Vec3) {
    let doomed: Vec<NodeId> = scene
        .meshes()
        .iter()
        .map(|m| m.node)
        .filter(|node| {
            let name = scene.graph().node(*node).map(|n| n.name.as_str());
            if !matches!(name, Some("tube-sleeve" | "tube-end")) {
                return false;
            }
            scene.node_world_aabb(*node).is_some_and(|aabb| {
                let mid = (aabb.min + aabb.max) * 0.5 - at;
                let along = mid.dot(back);
                (2.0..=9.5).contains(&along) && (mid - back * along).length() < 2.5
            })
        })
        .collect();
    for node in doomed {
        scene.remove_node(node);
    }
}

/// Takes the course's own water out of its `sleeve`, where the lining brings its own: two streams one
/// on the other are darker than one, and start at a line. `lining` is what the lining is made of and
/// `open` the end of the sleeve towards the course and the way from there onto it.
fn end_water(scene: &mut Scene, lining: &[NodeId], sleeve: &[Vec3], open: (Vec3, Vec3)) {
    let inside =
        |p: Vec3| (p - open.0).dot(open.1) < 0.0 && sleeve.iter().any(|at| at.distance(p) < 1.6);
    let streams: Vec<NodeId> = (scene.meshes().iter())
        .map(|mesh| mesh.node)
        .filter(|node| !lining.contains(node))
        .filter(|node| (scene.graph().node(*node)).is_some_and(|n| n.name == "tube-water"))
        .collect();
    for node in streams {
        let Some(entry) = scene.mesh_mut(node) else {
            continue;
        };
        let mut mesh = entry.geometry.to_mesh_data();
        let at = |i: &u16| Vec3::from(mesh.vertices[usize::from(*i)].pos);
        let left: Vec<u16> = (mesh.indices.as_chunks::<3>().0.iter())
            .filter(|tri| !tri.iter().all(|i| inside(at(i))))
            .flatten()
            .copied()
            .collect();
        if left.is_empty() {
            scene.remove_node(node);
        } else if left.len() < mesh.indices.len() {
            mesh.indices = left;
            entry.geometry = Geometry::custom(mesh);
        }
    }
}

/// The tube style of the hidden length along `way`: the ride's own, at the zone's bore and lit
/// from where both copies agree.
pub(super) fn lined(bore: &Bore, way: &Approach, leaving: bool) -> TubeStyle {
    TubeStyle {
        radius: way.radius,
        sun_dir: if bore.style.lamps {
            way.lamplight(leaving)
        } else {
            way.light()
        },
        ..bore.style
    }
}

/// Lines the zone's tube along `way` and adds the hidden bend, or finds the lining another ride
/// has put there already. `at` is the zone and its opening and `what` names it in the log.
/// Returns its index in `linings`.
#[allow(
    clippy::too_many_arguments,
    reason = "one call per opening; a struct would only rename them"
)]
pub(super) fn line_zone(
    ctx: &mut BuildCtx<'_>,
    linings: &mut Vec<Lining>,
    link: usize,
    at: (usize, Opening),
    what: &str,
    room: &mut Zone,
    way: &Approach,
    style: &TubeStyle,
    color: u32,
    signs: Option<Trace>,
) -> BuildResult<usize> {
    let leaving = at.1 != Opening::In;
    if let Some(index) = linings
        .iter()
        .position(|l| l.serves(at, &way.path, style, color, signs))
    {
        if !linings[index].links.contains(&link) {
            linings[index].links.push(link);
        }
        return Ok(index);
    }
    let moving = room.gameplay.moving();
    let zone = &mut room.scene;
    // Linings other rides have here are out of the way while this one is built; the first of
    // them, the park's own, is the one shown until the game says otherwise.
    let mut shown: Vec<NodeId> = Vec::new();
    for other in linings.iter().filter(|l| (l.zone, l.opening) == at) {
        for node in other.walls.iter().chain(&other.water) {
            if zone.graph().world_visible(*node) {
                zone.set_visible(*node, false);
                shown.push(*node);
            }
        }
    }
    // Neither the lining nor the bend has an outer wall: they show only from inside, so nothing
    // new is seen from the room.
    let before = zone.meshes().len();
    let mut nodes = join::add_tunnel(zone, ctx, way.modelled(leaving), style, color)?;
    let bend_from = zone.meshes().len();
    nodes.extend(join::add_tunnel(zone, ctx, way.bend(), style, color)?);
    let all = nodes_since(zone, before);
    for node in named(zone, &all, "tube-section") {
        zone.remove_node(node);
    }
    nodes.retain(|node| zone.graph().node(*node).is_some());
    if let Some(signs) = signs {
        // A sign of the ride, out of sight of the place where the scenes are exchanged.
        let long = way.length();
        let span = if leaving {
            (1.6, way.swap - 0.4)
        } else {
            (long - join::length(way.modelled(leaving)), long - 1.6)
        };
        nodes.extend(signs.lay_faint(ctx, zone, (&way.path, way.radius), span)?);
    }
    let water = named(zone, &nodes_since(zone, bend_from), "tube-water");
    let found = intruders(zone, &way.path, way.radius, &nodes, way.hidden);
    let screens = screens(zone, found, &moving, what);
    if !shown.is_empty() {
        for node in &nodes {
            zone.set_visible(*node, false);
        }
        for node in shown {
            zone.set_visible(node, true);
        }
    }
    let walls = nodes
        .iter()
        .copied()
        .filter(|node| !water.contains(node))
        .collect();
    linings.push(Lining {
        zone: at.0,
        opening: at.1,
        links: vec![link],
        walls,
        water,
        screens,
        style: *style,
        color,
        signs,
        path: way.path.clone(),
    });
    Ok(linings.len() - 1)
}

/// Builds the hidden bend along `way` into the link, with its outer wall, and returns what of
/// the link's scene crosses it.
#[allow(
    clippy::too_many_arguments,
    reason = "one call per end; a struct would only rename them"
)]
pub(super) fn line_link(
    ctx: &mut BuildCtx<'_>,
    what: &str,
    link: &mut Scene,
    way: &Approach,
    leaving: bool,
    course_radius: f32,
    style: &TubeStyle,
    color: u32,
    sleeve: &[Vec3],
) -> BuildResult<Lined> {
    let home = way.place.inverse();
    let points: Vec<Vec3> = way.bend().iter().map(|p| home.point(*p)).collect();
    let style = TubeStyle {
        sun_dir: home.direction(style.sun_dir),
        ..*style
    };
    let mut link_nodes = join::add_tunnel(link, ctx, &points, &style, color)?;
    let (at, back) = if leaving {
        let n = points.len();
        (
            points[n - 1],
            (points[n - 2] - points[n - 1]).normalize_or(Vec3::Z),
        )
    } else {
        (points[0], (points[1] - points[0]).normalize_or(Vec3::Z))
    };
    open_course_end(link, at, back);
    // The course begins and ends in a dark steel sleeve. The lining carries on through it,
    // so the rider comes out of the building in a lit tube rather than through a black one.
    link_nodes.extend(join::add_tunnel(link, ctx, sleeve, &style, color)?);
    let (open, facing) = if leaving {
        let n = sleeve.len();
        (
            sleeve[n - 1],
            (sleeve[n - 1] - sleeve[n - 2]).normalize_or(Vec3::Z),
        )
    } else {
        (sleeve[0], (sleeve[0] - sleeve[1]).normalize_or(Vec3::Z))
    };
    end_water(link, &link_nodes, sleeve, (open, facing));
    if course_radius - way.radius > 0.01 {
        let before = link.meshes().len();
        join::add_flange(link, ctx, open, facing, (way.radius, course_radius + 0.02))?;
        link_nodes.extend(link.meshes()[before..].iter().map(|mesh| mesh.node));
    }
    // Whatever of the hillside stands in the bend or in the sleeve is found along both.
    let mut probe = points.clone();
    if leaving {
        probe.extend_from_slice(sleeve);
    } else {
        probe.splice(0..0, sleeve.iter().copied());
    }
    // Distances are wanted from the start of the approach: the sleeve at the top of an
    // arrival comes before it.
    let before = if leaving {
        way.length() - join::length(&points)
    } else {
        -SLEEVE
    };
    let link_screens: Vec<(NodeId, f32)> =
        intruders(link, &probe, way.radius, &link_nodes, (0, probe.len() - 1))
            .into_iter()
            .map(|(node, _, last)| (node, before + last))
            .collect();
    for (node, _) in &link_screens {
        link.set_visible(*node, true);
    }
    if !link_screens.is_empty() {
        println!(
            "  {what}: {} parts of the hillside cross the hidden bend: hidden while inside",
            link_screens.len()
        );
    }
    Ok((link_screens, link_nodes))
}
