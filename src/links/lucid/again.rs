//! The last slide: a river out of the dark and down a valley of mushrooms as high as houses to the sea. It
//! begins with all it has, and from then on there is less and less: the light in the mushrooms goes out, the
//! evening loses its colours, and in the end there is nothing but a still sea with the last door in it. There is no
//! tube at that end: one glides slower and slower over open water, and gets up before the door.
//!
//! - `again/course.rs`: the way, its height, its times, and how pale it is where;
//! - `again/river.rs`: the water and its bed; `again/calm.rs`: the water close by; `again/rim.rs`: the gilt
//!   channel it runs in;
//! - `again/ground.rs`: the valley, and where everything in it grows; `again/caps.rs`: mushrooms;
//!   `again/palms.rs`: palms;
//! - `again/rose.rs`: the sun, a rose of glass; `again/sky.rs`: the evening; `again/sea.rs`: the sea, with
//!   the door in it; `again/wake.rs`: what the water does about whoever it carries; `again/mist.rs`: what takes the
//!   valley in the end.

mod calm;
mod caps;
pub mod course;
mod ground;
mod mist;
mod palms;
mod rim;
mod river;
mod rose;
mod sea;
mod sky;
mod wake;

use relic::prelude::*;

use super::kit::{RIDER, along};
use super::{ENDS, style};
use crate::interact::kit::{find, plain};
use crate::links::rail::Rail;
use crate::links::tube::{Form, Section, TubeStyle, add_tube};
use crate::links::{Bore, Link, RideMark};
use crate::zone::{BakeSpec, BakedLights, BuildCtx, BuildResult, blank_scene};
use calm::Calm;
use course::{Way, looks, spec, way};
use ground::Ground;
use mist::{HIDES, Mist};
use rose::Rose;
use sea::Sea;
use sky::{Sky, evening};
use wake::Wake;

/// The tube the ride begins in, open towards the river.
fn tube(scene: &mut Scene, ctx: &mut BuildCtx<'_>, way: &Way, look: &TubeStyle) -> BuildResult<()> {
    let to = way.stops.mouth;
    let many = (to / 0.5).ceil() as usize;
    let points = (0..=many)
        .map(|k| way.rail.position(to * k as f32 / many as f32))
        .collect();
    let rail = Rail::from_curve(&CatmullRomCurve::new(points), 0.3);
    add_tube(scene, ctx, &rail, look, &|_, _| Section {
        color: ENDS,
        form: Form::Closed,
    })?;
    // The builder closes both its ends for the dark behind them.
    let (mouth, out) = (rail.position(rail.length()), rail.tangent(rail.length()));
    let plugs: Vec<NodeId> = (scene.meshes().iter())
        .map(|entry| entry.node)
        .filter(|node| {
            let named = (scene.graph().node(*node))
                .is_some_and(|n| matches!(n.name.as_str(), "tube-sleeve" | "tube-end"));
            named
                && scene.node_world_aabb(*node).is_some_and(|aabb| {
                    let off = 0.5 * (aabb.min + aabb.max) - mouth;
                    off.length() < 10.0 && off.dot(out) > 0.5
                })
        })
        .collect();
    for node in plugs {
        scene.remove_node(node);
    }
    // The mouth itself is in the evening sun, and no pipe through a wall.
    let sleeves: Vec<NodeId> = (find(scene, "tube-sleeve").into_iter())
        .filter(|node| {
            (scene.node_world_aabb(*node))
                .is_some_and(|aabb| (0.5 * (aabb.min + aabb.max)).distance(mouth) < 8.0)
        })
        .collect();
    for node in sleeves {
        if let Some(material) = scene.material_mut(node) {
            *material = plain(ENDS, 0.45, 0.0).with_double_sided(true);
        }
    }
    Ok(())
}

/// What there still is of the ride when the valley is not.
const OF_THE_SEA: [&str; 5] = [
    "again-sky",
    "again-veil",
    "again-calm",
    "again-mist",
    "again-wake",
];

/// What the sea has to do with the valley.
#[derive(Clone, Copy, PartialEq)]
enum Valley {
    /// One is still in it, and the sea mirrors only the sky.
    Ahead,
    /// One is out of the last bend: from here on it is to be seen in the sea as well, before the rims sink away and there
    /// is more of the sea before it.
    Beside,
    /// The rims have sunk too low to throw a shadow on anything.
    Behind,
    /// The river lies where nobody can turn to, and only the hills are still to be seen.
    Left,
    /// The mist has taken all of it.
    Gone,
}

/// The pictures of the playthrough: seconds are in the names of nothing, so that they can move.
fn marks(way: &Way) -> Vec<RideMark> {
    let s = way.stops;
    [
        (s.mouth + 13.0, "out-over-it-all"),
        (s.bends[0] + 30.0, "under-the-caps"),
        (s.bends[1], "the-valley"),
        (s.bends[2], "their-light-goes-out"),
        (s.bends[3], "the-last-bend"),
        (s.bends[4] + 20.0, "out-to-the-sea"),
        (s.sea - 4.0, "still-water"),
        (s.tail + 1.0, "a-door"),
        (s.end - 4.0, "over-the-shallows"),
    ]
    .into_iter()
    .map(|(at, name)| RideMark {
        at: at / way.rail.length(),
        name,
    })
    .collect()
}

/// Builds it.
pub fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let way = way();
    let stops = way.stops;
    let hour = evening();
    let mut scene = blank_scene(hour.haze);
    let dawn = way.dawn();
    let sky = Sky::new(&mut scene, ctx, &hour, &way.door())?;
    let look = TubeStyle {
        sun_dir: hour.sun_dir,
        seen: true,
        ..style()
    };
    tube(&mut scene, ctx, way, &look)?;

    let ground = Ground::new(way);
    ground::hill(&mut scene, ctx, &ground)?;
    let lights = ground::mushrooms(&mut scene, way, &ground);
    ground::turf(&mut scene, ctx, &hour, &ground)?;
    ground::trees(&mut scene, ctx, &ground)?;
    let river = river::lay(&mut scene, ctx, way)?;
    let calm = Calm::new(&mut scene, way, sky.mirrored);
    let rim = rim::raise(&mut scene, way);
    let sea = Sea::new(&mut scene, ctx, way, &sky)?;
    let wake = Wake::new(&mut scene, &sky);
    let mist = Mist::new(&mut scene, way, &sky);
    // The river sees none of the valley in the sea before it: what stands there is too far away from that.
    let land: Vec<NodeId> = (scene.meshes().iter().map(|entry| entry.node))
        .chain(scene.instanced_meshes().iter().map(|entry| entry.node))
        .filter(|node| {
            (scene.graph().node(*node)).is_some_and(|n| {
                n.name == "meadow"
                    || n.name.starts_with("again-") && !OF_THE_SEA.contains(&n.name.as_str())
            })
        })
        .collect();
    let mirrored = |scene: &mut Scene, nodes: &[NodeId], mirrored: bool| {
        for node in nodes {
            if let Some(mut node) = scene.node_mut_by_id(*node) {
                node.set_reflect_in_mirrors(mirrored);
            }
        }
    };
    mirrored(&mut scene, &land, false);
    // Only the hills are to be seen in the sea from there: everything else is too small, or behind them.
    let shore = find(&scene, "again-hill");
    let skins: Vec<NodeId> = (["again-veil", "again-calm", "again-wake"].iter())
        .flat_map(|name| find(&scene, name))
        .collect();
    mirrored(&mut scene, &skins, false);
    let rim_nodes = find(&scene, "again-rim");
    let rims: Vec<NodeId> = (scene.instanced_meshes().iter())
        .filter(|entry| entry.mesh.cast_shadow && rim_nodes.contains(&entry.node))
        .map(|entry| entry.node)
        .collect();
    let (beside, out) = (stops.bends[4] - 12.0, stops.sea - 20.0);
    let left = stops.sea + 5.0;
    let channel: Vec<NodeId> = (["again-rim", "again-bed", "again-calm"].iter())
        .flat_map(|name| find(&scene, name))
        .chain([river])
        .collect();
    let rose = Rose::new(&mut scene);
    let carriage = scene.add_group(RIDER, Transform::from_translation(way.rail.position(0.0)));

    let mut s = 0.0;
    let mut valley = Valley::Ahead;
    let animate = move |scene: &mut Scene, time: f32| {
        let at = (scene.transform_mut(carriage)).map_or(Vec3::ZERO, |t| t.position);
        s = along(&way.rail, s, at);
        let (pale, near) = (way.pale(s), way.near(s));
        let sun = rose::stands(dawn, pale);
        sky.show(scene, at, sun, (pale, near), time);
        rose.show(scene, at, sun, pale, time);
        sea.show(scene, &sky, (way.runs_on(s), near), time);
        wake.show(scene, &sky, way, s);
        let leaves = way.leaves(s);
        mist.show(scene, &sky, leaves);
        let now = match s {
            _ if leaves >= HIDES => Valley::Gone,
            _ if s > left => Valley::Left,
            _ if s > out => Valley::Behind,
            _ if s > beside => Valley::Beside,
            _ => Valley::Ahead,
        };
        if now != valley {
            valley = now;
            mirrored(scene, &shore, !matches!(now, Valley::Ahead | Valley::Gone));
            for node in &rims {
                if let Some(mut node) = scene.node_mut_by_id(*node) {
                    node.set_cast_shadow(matches!(now, Valley::Ahead | Valley::Beside));
                }
            }
            for node in &land {
                scene.set_visible(*node, now != Valley::Gone);
            }
            for node in &channel {
                scene.set_visible(*node, !matches!(now, Valley::Left | Valley::Gone));
            }
        }
        river::pale(scene, river, pale);
        calm.show(scene, river, pale);
        lights.show(scene, s);
        rim.show(scene, s);
    };

    let post = crate::vision::without_ghosts(crate::look::base())
        .with_exposure(1.05)
        .with_contact_shadows(ContactShadowConfig::disabled());
    Ok(Link {
        scene,
        rail: way.rail.clone(),
        ride: spec((&way.rail, &stops), look.radius),
        post,
        shots: Vec::new(),
        marks: marks(way),
        bore: Some(Bore {
            style: look,
            colors: (ENDS, ENDS),
            gaze: looks(),
            open: (false, true),
            signs: None,
        }),
        cord: None,
        carriage: Some(carriage),
        baked: BakedLights::default(),
        bake: BakeSpec::disabled(),
        animate: Some(Box::new(animate)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What there is in the whole ride, by name: triangles, and draws.
    #[test]
    fn it_is_not_too_much() {
        let mut assets = crate::assets::Assets::new().with_max_texels(Some(8));
        let mut ctx = BuildCtx {
            assets: &mut assets,
            dir: "links",
        };
        let link = build(&mut ctx).expect("it stands");
        let mut all = std::collections::BTreeMap::<String, (usize, usize)>::new();
        let mut count = |node: NodeId, faces: usize| {
            let name =
                (link.scene.graph().node(node)).map_or_else(String::new, |n| n.name.to_string());
            let sum = all.entry(name).or_default();
            sum.0 += faces;
            sum.1 += 1;
        };
        for entry in link.scene.meshes() {
            count(entry.node, entry.geometry.to_mesh_data().triangle_count());
        }
        for entry in link.scene.instanced_meshes() {
            count(
                entry.node,
                entry.mesh.geometry().to_mesh_data().triangle_count() * entry.mesh.instance_count(),
            );
        }
        let mut all: Vec<_> = all.into_iter().collect();
        all.sort_by_key(|(_, (faces, _))| std::cmp::Reverse(*faces));
        for (name, (faces, draws)) in all.iter().take(40) {
            println!("{faces:>9} faces {draws:>4} draws {name}");
        }
        let faces: usize = all.iter().map(|(_, (faces, _))| faces).sum();
        println!("{faces} faces");
        assert!(faces < 6_000_000, "{faces}");
    }

    /// All of it, and what lets one ride through it: calls `sees` with the scene, where on the way one is and where that is.
    fn ride(mut sees: impl FnMut(&mut Scene, usize, Vec3)) {
        let mut assets = crate::assets::Assets::new().with_max_texels(Some(8));
        let mut ctx = BuildCtx {
            assets: &mut assets,
            dir: "links",
        };
        let mut link = build(&mut ctx).expect("it stands");
        let way = way();
        let mut animate = link.animate.take().expect("it moves");
        let rider = link.carriage.expect("somebody rides");
        for s in 0..=way.stops.end as usize {
            let at = way.rail.position(s as f32);
            if let Some(t) = link.scene.transform_mut(rider) {
                t.position = at;
            }
            animate(&mut link.scene, way.when(s as f32));
            sees(&mut link.scene, s, at);
        }
    }

    /// The sand before the last door is 12 cm under the water. From high up in the valley the two cannot be told apart, and
    /// it flashed through the sea; low over the water its ripples went past so fast that they flickered. So there is none
    /// until the water is as milky as when one comes into the room.
    #[test]
    fn nobody_sees_sand_who_is_carried_over_the_sea() {
        let mut last = f32::INFINITY;
        let milky = crate::zones::clarity(0.0);
        ride(|scene, s, _| {
            let sand = find(scene, "shallows")[0];
            let there = scene.graph().world_visible(sand);
            let sea = find(scene, "again-sea")[0];
            let now = scene.water_mut(sea).expect("it is water").surface.clarity;
            assert!(now <= last);
            assert!(!there || (now - milky).abs() < 1e-4, "at {s} m: {now}");
            last = now;
        });
        assert!((last - milky).abs() < 1e-4, "{last}");
    }

    /// From the ride the top of the table is no deeper than a pixel, and what lies on it as thin as dust twinkled there.
    #[test]
    fn nobody_sees_the_dust_on_the_table_from_there() {
        ride(|scene, s, _| {
            let dust = find(scene, "table-dust")[0];
            assert!(!scene.graph().world_visible(dust), "at {s} m");
        });
    }

    /// What lets something through is drawn in the order in which the middles of it lie. If that of the ripples ever came
    /// before that of a skin of the water, they would be under it from one picture to the next.
    #[test]
    fn the_ripples_are_always_on_top_of_the_water() {
        let way = way();
        let mut seen = 0;
        ride(|scene, s, at| {
            let wake = find(scene, "again-wake")[0];
            if !scene.graph().world_visible(wake) {
                return;
            }
            seen += 1;
            let (_, on, _) = way.water(s as f32);
            let ahead = |name: &str| {
                let node = find(scene, name)[0];
                let entry = (scene.meshes().iter()).find(|entry| entry.node == node);
                let mesh = entry.expect("it is a mesh").geometry.to_mesh_data();
                let place = scene.graph().world_matrix(node);
                let on_it = (mesh.vertices.iter()).map(|v| place.transform_point3(v.pos.into()));
                let (low, high) = on_it.fold((Vec3::MAX, Vec3::MIN), |(low, high), p| {
                    (low.min(p), high.max(p))
                });
                (0.5 * (low + high) - at).dot(on)
            };
            let own = ahead("again-wake");
            let skin = ahead("again-veil");
            assert!(own < skin - 2.0, "at {s} m: {own} and {skin}");
        });
        assert!(seen > 40, "{seen}");
    }

    /// What of it there is to draw at one moment and the next, in the picture or for the shadows in it.
    #[test]
    fn nothing_is_drawn_that_nobody_sees() {
        let mut assets = crate::assets::Assets::new().with_max_texels(Some(8));
        let mut ctx = BuildCtx {
            assets: &mut assets,
            dir: "links",
        };
        let mut link = build(&mut ctx).expect("it stands");
        let way = way();
        let mut animate = link.animate.take().expect("it moves");
        let rider = link.carriage.expect("somebody rides");
        let mut looks = [3.0, 7.0, 13.0, 21.0, 29.0, 37.0, 43.0]
            .into_iter()
            .peekable();
        for step in 0..240 {
            let time = step as f32 * 0.2;
            let s = (0..460).find(|s| way.when(*s as f32) >= time);
            if let Some(t) = link.scene.transform_mut(rider) {
                t.position = way.rail.position(s.unwrap_or(460) as f32);
            }
            animate(&mut link.scene, time);
            if looks.next_if(|at| time >= *at).is_none() {
                continue;
            }
            let scene = &link.scene;
            let mut all = std::collections::BTreeMap::<String, [usize; 3]>::new();
            let mut count = |node: NodeId, faces: usize, casts: bool| {
                if scene.graph().world_visible(node) {
                    let name = scene.graph().node(node).map(|n| n.name.to_string());
                    let sum = all.entry(name.unwrap_or_default()).or_default();
                    sum[0] += faces;
                    sum[1] += if casts { faces } else { 0 };
                    sum[2] += 1;
                }
            };
            for entry in scene.meshes() {
                let faces = entry.geometry.to_mesh_data().triangle_count();
                count(entry.node, faces, entry.cast_shadow);
            }
            for entry in scene.instanced_meshes() {
                let mesh = &entry.mesh;
                let faces = mesh.geometry().to_mesh_data().triangle_count();
                count(entry.node, faces * mesh.instance_count(), mesh.cast_shadow);
            }
            let mut all: Vec<_> = all.into_iter().collect();
            all.sort_by_key(|(_, sum)| std::cmp::Reverse(sum[0] + 4 * sum[1]));
            let whole = |k: usize| all.iter().map(|(_, sum)| sum[k]).sum::<usize>();
            println!(
                "at {time:.0} s: {} faces, {} of them throw shadows, {} draws",
                whole(0),
                whole(1),
                whole(2)
            );
            for (name, [faces, casts, draws]) in all.iter().take(14) {
                println!("{faces:>9} {casts:>9} {draws:>4} {name}");
            }
            assert!(whole(0) < 1_450_000, "at {time} s");
        }
        assert!(looks.next().is_none());
    }
}
