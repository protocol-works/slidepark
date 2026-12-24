//! The last slide: a river out of the dark and down a valley of mushrooms as high as houses to the sea. It
//! begins with all it has, and from then on there is less and less: the light in the mushrooms goes out, the
//! evening loses its colours, and in the end there is nothing but the still sea of the last door.
//!
//! - `again/course.rs`: the way, its height, its times, and how pale it is where;
//! - `again/river.rs`: the water and its bed; `again/calm.rs`: the water close by; `again/rim.rs`: the gilt
//!   channel it runs in;
//! - `again/ground.rs`: the valley, and where everything in it grows; `again/caps.rs`: mushrooms;
//!   `again/palms.rs`: palms;
//! - `again/rose.rs`: the sun, a rose of glass; `again/sky.rs`: the evening; `again/sea.rs`: the sea.

mod calm;
mod caps;
pub mod course;
mod ground;
mod palms;
mod rim;
mod river;
mod rose;
mod sea;
mod sky;

use relic::prelude::*;

use super::kit::{RIDER, along, paint_end};
use super::{ENDS, style};
use crate::interact::kit::{find, plain};
use crate::links::rail::Rail;
use crate::links::tube::{Form, Section, TubeStyle, add_tube};
use crate::links::{Bore, Link, RideMark};
use crate::zone::{BakeSpec, BakedLights, BuildCtx, BuildResult, blank_scene};
use calm::Calm;
use course::{Way, looks, spec, way};
use ground::Ground;
use rose::Rose;
use sea::Sea;
use sky::{Sky, evening};

/// The tube at one end of the ride, from `from` to `to` metres along it, open towards the river.
fn tube(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    way: &Way,
    (from, to): (f32, f32),
    look: &TubeStyle,
) -> BuildResult<()> {
    let many = ((to - from) / 0.5).ceil() as usize;
    let points = (0..=many)
        .map(|k| {
            way.rail
                .position(from + (to - from) * k as f32 / many as f32)
        })
        .collect();
    let rail = Rail::from_curve(&CatmullRomCurve::new(points), 0.3);
    add_tube(scene, ctx, &rail, look, &|_, _| Section {
        color: ENDS,
        form: Form::Closed,
    })?;
    // The builder closes both its ends for the dark behind them.
    let (mouth, out) = if from <= 0.0 {
        (rail.position(rail.length()), rail.tangent(rail.length()))
    } else {
        (rail.position(0.0), -rail.tangent(0.0))
    };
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
        (s.sea + 12.0, "still-water"),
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
    let dawn = sea::dawn(way);
    let sky = Sky::new(&mut scene, ctx, &hour)?;
    let look = TubeStyle {
        sun_dir: hour.sun_dir,
        seen: true,
        ..style()
    };
    tube(&mut scene, ctx, way, (0.0, stops.mouth), &look)?;
    tube(&mut scene, ctx, way, (stops.tail, way.rail.length()), &look)?;
    paint_end(&mut scene, way.rail.position(way.rail.length()), 9.0);

    let ground = Ground::new(way);
    ground::hill(&mut scene, ctx, &ground)?;
    let lights = ground::mushrooms(&mut scene, way, &ground);
    ground::turf(&mut scene, ctx, &hour, &ground)?;
    ground::trees(&mut scene, ctx, &ground)?;
    let river = river::lay(&mut scene, ctx, way)?;
    let calm = Calm::new(&mut scene, way, sky.mirrored);
    let rim = rim::raise(&mut scene, way);
    let sea = Sea::new(&mut scene, way);
    // The sea mirrors the sky: what stands in the valley is too far away from it.
    let land: Vec<NodeId> = (scene.meshes().iter().map(|entry| entry.node))
        .chain(scene.instanced_meshes().iter().map(|entry| entry.node))
        .filter(|node| {
            (scene.graph().node(*node)).is_some_and(|n| {
                n.name == "meadow" || n.name.starts_with("again-") && n.name != "again-sky"
            })
        })
        .collect();
    for node in land {
        if let Some(mut node) = scene.node_mut_by_id(node) {
            node.set_reflect_in_mirrors(false);
        }
    }
    let rose = Rose::new(&mut scene);
    let carriage = scene.add_group(RIDER, Transform::from_translation(way.rail.position(0.0)));

    let mut s = 0.0;
    let animate = move |scene: &mut Scene, time: f32| {
        let at = (scene.transform_mut(carriage)).map_or(Vec3::ZERO, |t| t.position);
        s = along(&way.rail, s, at);
        let pale = way.pale(s);
        let sun = rose::stands(dawn, pale);
        sky.show(scene, at, sun, pale, time);
        rose.show(scene, at, sun, pale, time);
        sea.show(scene, sun.0, pale, time);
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
