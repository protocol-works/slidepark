//! The last slide: lap one again. Out of a tube at the height of the clouds a river of gold winds down
//! the hillside of the first lap, through its four buildings at three times their size, past everybody
//! one has met; and then uphill, into a sun that is a rose of glass.
//!
//! - `again/course.rs`: the way, its height, its times, and everything that is told by metres along it;
//! - `again/river.rs`: the water and what it runs in; `again/ground.rs`: the hill and its mushrooms;
//! - `again/shells.rs`: the buildings; `again/rose.rs`: the sun; `again/sky.rs`: the evening round it;
//! - `again/company.rs`: the guests, the tram and the whale; `again/ball.rs`: the ball one can hit.
//!
//! - `again/heart.rs`: what is behind it; `again/sheen.rs`: what light and shadow lie on the river.

mod ball;
mod company;
pub mod course;
mod ground;
mod heart;
mod river;
mod rose;
mod sheen;
mod shells;
mod sky;

use relic::prelude::*;

use super::kit::{RIDER, along};
use super::{ENDS, style};
use crate::interact::kit::{find, plain};
use crate::interact::things::Stuff;
use crate::links::cord::{Aboard, Cord};
use crate::links::rail::Rail;
use crate::links::tube::{Form, Section, TubeStyle, add_tube};
use crate::links::{Bore, Link, RideMark};
use crate::shared::Shared;
use crate::zone::{BakeSpec, BakedLights, BuildCtx, BuildResult, blank_scene};
use company::Company;
use course::{Way, looks, spec, way};
use ground::Ground;
use heart::Heart;
use rose::Rose;
use sheen::Sheen;
use shells::{Shells, Sites};
use sky::{Sky, evening};

/// What everything is made of until it has its looks.
fn grey(hex: u32) -> StandardMaterial {
    plain(hex, 0.8, 0.0)
}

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

/// When the scripted player tries for the ball, as metres after the river has got as wide as it gets.
const SCRIPTED: [f32; 6] = [0.0, 25.0, 50.0, 75.0, 100.0, 140.0];

/// The pictures of the playthrough: seconds are in the names of nothing, so that they can move.
fn marks(way: &Way) -> Vec<RideMark> {
    let s = way.stops;
    [
        (s.mouth + 12.0, "out-over-it-all"),
        (s.mouth + 60.0, "the-river-below"),
        (s.dome.0 - 16.0, "the-slit"),
        (s.dome.0 + 16.0, "in-the-dome"),
        (s.dome.1 + 40.0, "down-to-the-greenhouse"),
        (s.nave.0 + 12.0, "in-the-nave"),
        (s.nave.0 + 55.0, "palms-of-glass"),
        (s.nave.1 + 30.0, "round-the-meadow"),
        (s.hall.0 + 21.0, "one's-shadow"),
        (s.wide + 14.0, "tram-14"),
        (s.wide + 44.0, "everybody"),
        (s.wide + 80.0, "she-swims-over"),
        (s.lift + 25.0, "off-the-ground"),
        (s.lift + 110.0, "they-fall-back"),
        (s.rose - 60.0, "it-opens"),
        (s.rose + 14.0, "still-water"),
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
    let sky = Sky::new(&mut scene, ctx, &hour)?;
    let look = TubeStyle {
        sun_dir: hour.sun_dir,
        seen: true,
        ..style()
    };
    tube(&mut scene, ctx, way, (0.0, stops.mouth), &look)?;
    tube(&mut scene, ctx, way, (stops.tail, way.rail.length()), &look)?;

    let sites = Sites::new(way);
    let ground = Ground::new(way, &sites);
    ground::hill(&mut scene, ctx, &ground)?;
    ground::mushrooms(&mut scene, &ground);
    ground::turf(&mut scene, ctx, &hour, &ground)?;
    ground::paths(&mut scene, ctx, &ground)?;
    river::lay(&mut scene, ctx, way, |x, z| ground.height(x, z))?;
    let heart = Heart::new(&mut scene, way);
    let shells = Shells::new(&mut scene, ctx, (way, &hour), &sites)?;
    // In the still water nobody sees any of it any more.
    let behind: Vec<NodeId> = (scene.meshes().iter().map(|entry| entry.node))
        .chain(scene.instanced_meshes().iter().map(|entry| entry.node))
        .filter(|node| {
            (scene.graph().node(*node)).is_some_and(|n| {
                n.name == "meadow"
                    || n.name.starts_with("again-")
                        && !matches!(
                            n.name.as_str(),
                            "again-heart" | "again-veil" | "again-projector"
                        )
            })
        })
        .collect();
    // Nor does it mirror any of it: only the rose stands over it.
    for node in &behind {
        if let Some(mut node) = scene.node_mut_by_id(*node) {
            node.set_reflect_in_mirrors(false);
        }
    }
    let mut hidden = false;
    let sheen = Sheen::new(&mut scene, way);
    let mut rose = Rose::new(&mut scene, way);
    let stuff = Stuff::new(ctx, &mut scene);
    let aboard = Shared::<Aboard>::default();
    let mut company = Company::new(
        &mut scene,
        ctx,
        way,
        (&stuff, &hour, &sites.cinema),
        aboard.clone(),
    )?;
    let carriage = find(&scene, RIDER).first().copied();

    let mut s = 0.0;
    let animate = move |scene: &mut Scene, time: f32| {
        let at = carriage
            .and_then(|rider| scene.transform_mut(rider))
            .map_or(Vec3::ZERO, |t| t.position);
        s = along(&way.rail, s, at);
        sky.show(scene, at, (rose.at, 2.0 * rose::WIDE), time);
        heart.show(scene, way, s, time);
        let past = s > way.stops.rose + 2.0;
        if past != hidden {
            hidden = past;
            for node in &behind {
                scene.set_visible(*node, !past);
            }
        }
        shells.show(scene, way, s, rose.at);
        sheen.show(scene, way, (s, time), company::whale::shadow(way, s));
        rose.show(scene, way, s, time);
        company.show(scene, way, (s, time), rose.at);
    };

    let length = way.rail.length();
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
        cord: Some(Cord {
            verb: "Bat",
            object: "ball",
            within: ((stops.hall.0 + 2.0) / length, (stops.lift + 193.0) / length),
            scripted: ([stops.hall.0 + 13.0].into_iter())
                .chain(SCRIPTED.map(|at| stops.wide + at))
                .map(|at| at / length)
                .collect(),
            aboard,
        }),
        carriage,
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
        let mut looks = [4.0, 24.0, 36.0, 47.0, 60.0, 78.0, 92.0, 105.0]
            .into_iter()
            .peekable();
        for step in 0..530 {
            let time = step as f32 * 0.2;
            let s = (0..1100).find(|s| way.when(*s as f32) >= time);
            if let Some(t) = link.scene.transform_mut(rider) {
                t.position = way.rail.position(s.unwrap_or(1100) as f32);
            }
            animate(&mut link.scene, time);
            if looks.next_if(|at| time >= *at).is_none() {
                continue;
            }
            let scene = &link.scene;
            let mut all = std::collections::BTreeMap::<String, [usize; 3]>::new();
            let mut count = |node: NodeId, faces: usize, casts: bool| {
                if scene.world_visible(node) {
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
            assert!(whole(0) < 1_300_000, "at {time} s");
        }
        assert!(looks.next().is_none());
    }
}
