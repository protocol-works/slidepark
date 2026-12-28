//! Fewer triangles for the rooms and rides of the third lap: each surface is thinned until it is off
//! by what one pixel of a headset covers from the nearest place the player's eyes get to. All of it
//! is done while a place loads; meshes that are shared stay shared.

use std::collections::HashMap;
use std::sync::Arc;

use relic::prelude::*;

use super::super::thin::thin;
use super::levels;
use crate::links::Rail;

/// What a pixel of the headset covers, in metres for each metre it is away.
const PIXEL: f32 = 0.0015;
/// Nothing is looked at from nearer than this.
const NEAREST: f32 = 0.4;
/// What is no larger than this in a room may be picked up and held before one's eyes.
const HANDY: f32 = 0.7;
/// What is no larger than so many times what it was modelled as is not to be seen yet.
const HIDDEN: f32 = 1e-3;
/// How far apart along a ride the places are from which its surroundings are looked at.
const APART: f32 = 1.0;
/// By how many pixels a surface may be off that rushes past.
const RUSHING: f32 = 1.5;

/// Where in a scene the player's eyes get to.
enum Eyes<'a> {
    Room(Aabb),
    Ride(&'a [Vec3]),
}

/// Somewhere a mesh hangs, and how far it is from the eyes if that is not told by where it hangs.
struct Use {
    world: Mat4,
    scale: f32,
    /// How many times as coarse it may be as other things.
    rough: f32,
    away: Option<f32>,
}

/// Every place where one mesh is used.
struct Uses {
    mesh: Arc<MeshData>,
    all: Vec<Use>,
    /// The meshes and the instanced meshes that have it.
    nodes: Vec<NodeId>,
    instanced: Vec<NodeId>,
}

/// The part of the room called `name` that the eyes get to, for the rooms of the third lap.
fn room(name: &str) -> Option<Aabb> {
    let (min, max) = match name {
        "house" => ([-6.4, 0.9, -10.0], [6.4, 3.6, 12.5]),
        "pier" => ([-9.6, -1.0, -18.0], [9.6, 6.2, 18.6]),
        "hotel" => ([-6.9, 0.6, -7.0], [6.9, 7.2, 6.8]),
        "miniature" => ([-4.4, 0.3, -2.5], [4.4, 2.0, 3.4]),
        _ => return None,
    };
    Some(Aabb::new(Vec3::from_array(min), Vec3::from_array(max)))
}

/// Whether the ride called `name` belongs to the third lap and has more triangles than it needs.
fn is_ride(name: &str) -> bool {
    // The strip of film never had many triangles, and everything on it is looked at.
    super::super::lamps::are_chosen(name) && room(name).is_none() && name != "film-house-pier"
}

/// How far from the eyes something is on a ride that does not stay where it was made.
fn comes_near(name: &str) -> Option<f32> {
    let starts = |with: &[&str]| with.iter().any(|start| name.starts_with(start));
    if starts(&["trolley"]) {
        Some(0.6)
    } else if starts(&["waiter", "guest-"]) {
        Some(1.0)
    } else {
        None
    }
}

/// What has parts that lie so close upon each other, or upon the wall behind, that one would come
/// through the other.
fn is_kept(name: &str) -> bool {
    let layers = ["film-sky", "sky-", "canvas-"];
    name == "headlamps" || layers.iter().any(|start| name.starts_with(start))
}

/// What stays where it was built although no light was baked for it, or keeps its distance.
fn stays(name: &str) -> bool {
    matches!(
        name,
        "sponge" | "park" | "loft" | "hook" | "birches" | "waves" | "waves-back" | "lamps"
    ) || name.starts_with("shell-")
        || name.starts_with("tree-")
}

/// How many times as coarse something may be: nobody knows the outline of a tree, but everybody looks
/// into the collar of somebody without a head.
fn roughness(name: &str) -> f32 {
    match name {
        "sponge" => 4.0,
        "outside-sponge" | "outside-trees" => 2.5,
        "hotel-guest" => 0.8,
        _ => 1.0,
    }
}

/// Thins what is in the zone called `name`.
pub(super) fn thin_room(scene: &mut Scene, name: &str) {
    if let Some(room) = room(name) {
        thin_all(scene, &Eyes::Room(room));
    }
}

/// Thins what is in the ride called `name` along `rail`.
pub(super) fn thin_ride(scene: &mut Scene, name: &str, rail: &Rail) {
    if !is_ride(name) {
        return;
    }
    let steps = (rail.length() / APART).ceil().max(1.0);
    let stops: Vec<Vec3> = (0..=steps as usize)
        .map(|step| rail.position(rail.length() * step as f32 / steps))
        .collect();
    thin_all(scene, &Eyes::Ride(&stops));
}

impl Eyes<'_> {
    /// How far `p` is from the nearest place they get to.
    fn away(&self, p: Vec3) -> f32 {
        match self {
            Self::Room(room) => p.distance(p.clamp(room.min, room.max)),
            Self::Ride(stops) => {
                let nearest = (stops.iter())
                    .map(|stop| stop.distance_squared(p))
                    .fold(f32::MAX, f32::min);
                nearest.sqrt() - APART * 0.5
            }
        }
    }

    /// By how much a surface may be off from so far `away`.
    fn error(&self, away: f32) -> f32 {
        let pixels = match self {
            Self::Room(_) => 1.0,
            Self::Ride(_) => RUSHING,
        };
        away.max(NEAREST) * PIXEL * pixels
    }

    /// Where something hangs whose own space becomes the scene's by `world`.
    /// Something in a room that is not `fixed` may be moved by the game, to right before the eyes.
    fn use_of(&self, world: Mat4, bounds: &Aabb, name: &str, fixed: bool) -> Use {
        let scale = world.to_scale_rotation_translation().0.abs().max_element();
        // It was made without a size, for when it is needed: nobody knows yet where that will be.
        if scale < HIDDEN {
            return Use {
                world: Mat4::IDENTITY,
                scale: 1.0,
                rough: roughness(name),
                away: Some(NEAREST),
            };
        }
        let away = match self {
            Self::Room(_) => {
                let size = bounds.size().max_element() * scale;
                (size < HANDY || !fixed).then_some(NEAREST)
            }
            Self::Ride(_) => comes_near(name),
        };
        Use {
            world,
            scale,
            rough: roughness(name),
            away,
        }
    }
}

fn thin_all(scene: &mut Scene, eyes: &Eyes<'_>) {
    // Before any of them is thinned: they are told by being the same.
    let shapes = levels::known(scene);
    let mut found: Vec<Uses> = Vec::new();
    let mut known: HashMap<*const MeshData, usize> = HashMap::new();
    let mut meet = |geometry: &Geometry| -> Option<usize> {
        let Geometry::Custom(mesh) = geometry else {
            return None;
        };
        Some(*known.entry(Arc::as_ptr(mesh)).or_insert_with(|| {
            found.push(Uses {
                mesh: Arc::clone(mesh),
                all: Vec::new(),
                nodes: Vec::new(),
                instanced: Vec::new(),
            });
            found.len() - 1
        }))
    };
    let mut hung = Vec::new();
    let graph = scene.graph();
    let name = |node: NodeId| graph.node(node).map_or("", |n| n.name.as_str());
    for entry in scene.meshes() {
        // Some shaders move each corner on the way to the screen, and need them all.
        let still = entry.shader.as_ref().is_none_or(|s| s.is_fragment_only);
        if still
            && entry.morph_targets.is_empty()
            && !is_kept(name(entry.node))
            && let Some(at) = meet(&entry.geometry)
        {
            let fixed = entry.lightmap.is_some() || stays(name(entry.node));
            hung.push((at, entry.node, false, fixed, vec![Mat4::IDENTITY]));
        }
    }
    for entry in scene.instanced_meshes() {
        // Grass and leaves are as thin as they can be.
        let grows = entry.mesh.material.wind_sway > 0.0 || entry.mesh.material.alpha_cutoff > 0.0;
        if !grows
            && !is_kept(name(entry.node))
            && let Some(at) = meet(entry.mesh.geometry())
        {
            hung.push((at, entry.node, true, true, entry.mesh.matrices().to_vec()));
        }
    }
    let mut many = Vec::new();
    for (at, node, instanced, fixed, places) in hung {
        let Some(bounds) = found[at].mesh.local_aabb() else {
            continue;
        };
        let world = graph.world_matrix(node);
        let uses = (places.iter()).map(|own| eyes.use_of(world * *own, &bounds, name(node), fixed));
        let first = found[at].all.len();
        found[at].all.extend(uses);
        if instanced {
            let largest =
                (found[at].all[first..].iter()).fold(0.0_f32, |most, u: &Use| most.max(u.scale));
            if (places.len() > FEW || levels::is_guest(name(node))) && largest > 0.0 {
                many.push((node, name(node).to_owned(), largest));
            }
            found[at].instanced.push(node);
        } else {
            found[at].nodes.push(node);
        }
    }
    for uses in found {
        let Some(light) = uses.thinned(eyes).map(Arc::new) else {
            continue;
        };
        for node in uses.nodes {
            if let Some(entry) = scene.mesh_mut(node) {
                entry.geometry = Geometry::Custom(Arc::clone(&light));
            }
        }
        for node in uses.instanced {
            if let Some(entry) = scene.instanced_mesh_mut(node) {
                entry.set_geometry(Geometry::Custom(Arc::clone(&light)));
            }
        }
    }
    for (node, name, scale) in many {
        if let Some(entry) = scene.instanced_mesh_mut(node) {
            let rough = roughness(&name) / scale;
            levels::level(entry, &name, &shapes, |away| eyes.error(away) * rough);
        }
    }
}

/// With more uses than this, a mesh is as good as its middle needs, and not every corner by itself.
const FEW: usize = 4;

impl Uses {
    fn thinned(&self, eyes: &Eyes<'_>) -> Option<MeshData> {
        let bounds = self.mesh.local_aabb()?;
        let reach = bounds.size().length() * 0.5;
        let far = |place: &Use| {
            let middle = place.world.transform_point3(bounds.center());
            let away = (place.away).unwrap_or_else(|| eyes.away(middle) - reach * place.scale);
            eyes.error(away) * place.rough / place.scale
        };
        if self.all.is_empty() {
            return None;
        }
        if self.all.len() > FEW {
            let least = self.all.iter().map(far).fold(f32::MAX, f32::min);
            return thin(&self.mesh, |_| least);
        }
        thin(&self.mesh, |p| {
            (self.all.iter())
                .map(|place| {
                    let away =
                        (place.away).unwrap_or_else(|| eyes.away(place.world.transform_point3(p)));
                    eyes.error(away) * place.rough / place.scale
                })
                .fold(f32::MAX, f32::min)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::blank_scene;

    fn ball(scene: &mut Scene, mesh: &Arc<MeshData>, at: Vec3, size: f32, name: &str) -> NodeId {
        let look = StandardMaterial::from_hex(0xffffff);
        let place = Transform::from_translation(at).with_uniform_scale(size);
        scene.add(
            Mesh::new(Geometry::Custom(Arc::clone(mesh)), look)
                .with_name(name)
                .with_transform(place),
        )
    }

    fn count(scene: &mut Scene, node: NodeId) -> usize {
        match scene.mesh_mut(node).map(|m| m.geometry.clone()) {
            Some(Geometry::Custom(mesh)) => mesh.triangle_count(),
            _ => 0,
        }
    }

    #[test]
    fn what_is_farther_away_gets_fewer_triangles() {
        let mut scene = blank_scene(0);
        let [here, there, kept] =
            [(0.0, "a"), (60.0, "loft"), (60.0, "headlamps")].map(|(z, name)| {
                let mesh = Arc::new(MeshData::unit_sphere(96, 144));
                ball(&mut scene, &mesh, Vec3::new(0.0, 1.0, -z), 1.0, name)
            });
        let full = count(&mut scene, here);
        thin_room(&mut scene, "miniature");
        let (near, far) = (count(&mut scene, here), count(&mut scene, there));
        assert!(far * 4 < near && near < full, "{near} and {far} of {full}");
        assert_eq!(count(&mut scene, kept), full);
    }

    #[test]
    fn what_may_come_nearer_is_as_good_as_it_will_need_to_be() {
        let mut scene = blank_scene(0);
        let far = Vec3::new(0.0, -60.0, 0.0);
        let [parked, fixed] = ["boat-lamp", "loft"].map(|name| {
            let mesh = Arc::new(MeshData::unit_sphere(32, 48));
            ball(&mut scene, &mesh, far, 1.0, name)
        });
        thin_room(&mut scene, "pier");
        assert!(count(&mut scene, fixed) * 4 < count(&mut scene, parked));
    }

    #[test]
    fn what_has_no_size_yet_is_as_good_as_right_before_the_eyes() {
        let mut scene = blank_scene(0);
        let [near, hidden] = [1.0, 1e-4].map(|size| {
            let mesh = Arc::new(MeshData::unit_sphere(32, 48));
            ball(&mut scene, &mesh, Vec3::Y, size, "a")
        });
        thin_room(&mut scene, "miniature");
        assert_eq!(count(&mut scene, hidden), count(&mut scene, near));
    }

    #[test]
    fn a_shared_mesh_stays_shared_and_is_as_good_as_the_nearest_needs() {
        let mut scene = blank_scene(0);
        let mesh = Arc::new(MeshData::unit_sphere(96, 144));
        let near = ball(&mut scene, &mesh, Vec3::Y, 1.0, "a");
        let far = ball(&mut scene, &mesh, Vec3::new(0.0, 1.0, -90.0), 1.0, "b");
        thin_room(&mut scene, "miniature");
        let [a, b] = [near, far].map(|node| scene.mesh_mut(node).map(|m| m.geometry.clone()));
        let (Some(Geometry::Custom(a)), Some(Geometry::Custom(b))) = (a, b) else {
            panic!("two meshes");
        };
        assert!(Arc::ptr_eq(&a, &b) && !Arc::ptr_eq(&a, &mesh));
        assert!(a.triangle_count() > 400, "{}", a.triangle_count());
    }

    #[test]
    fn rooms_of_the_first_two_laps_are_left_alone() {
        let mut scene = blank_scene(0);
        let mesh = Arc::new(MeshData::unit_sphere(32, 48));
        let node = ball(&mut scene, &mesh, Vec3::ZERO, 1.0, "a");
        thin_room(&mut scene, "greenhouse");
        assert_eq!(count(&mut scene, node), mesh.triangle_count());
    }
}
