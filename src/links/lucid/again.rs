//! The last slide: lap one again. Out of a tube at the height of the clouds a river of gold winds down
//! the hillside of the first lap, through its four buildings at three times their size, past everybody
//! one has met; and then uphill, into a sun that is a rose of glass.
//!
//! - `again/course.rs`: the way, its height, its times, and everything that is told by metres along it;
//! - `again/river.rs`: the water and what it runs in; `again/ground.rs`: the hill and its mushrooms;
//! - `again/shells.rs`: the buildings; `again/rose.rs`: the sun;
//! - `again/company.rs`: the guests, the tram and the whale; `again/ball.rs`: the ball one can hit.
//!
//! It stands in grey boxes for now: the shapes, the times and what it costs, not yet the looks.

mod ball;
mod company;
pub mod course;
mod ground;
mod river;
mod rose;
mod shells;

use relic::prelude::*;

use super::kit::{RIDER, along};
use super::{ENDS, style};
use crate::assets::register;
use crate::interact::kit::{find, plain};
use crate::interact::things::Stuff;
use crate::links::cord::{Aboard, Cord};
use crate::links::hill::{GOLDEN, Hour, add_light};
use crate::links::meshkit::tint;
use crate::links::rail::Rail;
use crate::links::tube::{Form, Section, TubeStyle, add_tube};
use crate::links::{Bore, Link, RideMark};
use crate::shared::Shared;
use crate::zone::{BakeSpec, BakedLights, BuildCtx, BuildResult, blank_scene};
use company::Company;
use course::{Way, looks, spec, way};
use ground::Ground;
use river::River;
use rose::Rose;
use shells::{Shells, Sites};

/// What everything is made of until it has its looks.
fn grey(hex: u32) -> StandardMaterial {
    plain(hex, 0.8, 0.0)
}

/// The evening of the first lap, with the sun down the valley, where the rose is.
fn evening() -> Hour {
    Hour {
        sun_dir: Vec3::new(0.0, 0.22, 0.975).normalize(),
        fog: (120.0, 1500.0),
        ..GOLDEN
    }
}

/// How far away the sky is drawn.
const SKY: f32 = 870.0;

/// The painted sky of the rides, but without a disc: the rose is where the sun would be. `custom` =
/// towards the rose and the horizon's height; gain and the azimuth of the picture's middle; haze; light.
const SKY_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let dir = normalize(in.world_pos - scene.camera_pos.xyz);
    let sun = model.custom[0].xyz;
    let horizon = model.custom[0].w;
    let u = fract((atan2(dir.z, dir.x) - model.custom[1].w) / 6.2831853 + 0.5);
    let elevation = asin(clamp(dir.y, -1.0, 1.0));
    let v = clamp(1.0 - (elevation - horizon) / (1.5707963 - horizon), 0.004, 0.996);
    // The picture does not close on itself: about its seam it is its own mirror image.
    let own = textureSampleLevel(tex0, tex_sampler, vec2<f32>(u, v), 0.0).rgb;
    let other = textureSampleLevel(tex0, tex_sampler, vec2<f32>(1.0 - u, v), 0.0).rgb;
    let near = 0.5 * smoothstep(0.06, 0.0, min(u, 1.0 - u));
    var color = mix(own, other, near) * model.custom[1].rgb;
    color = mix(color, model.custom[2].rgb, smoothstep(horizon, horizon - 0.3, elevation) * 0.8);
    let toward = max(dot(dir, sun), 0.0);
    color += model.custom[3].rgb * (pow(toward, 60.0) * 0.8 + pow(toward, 9.0) * 0.22);
    return vec4<f32>(color, 1.0);
}
"#;

fn sky(scene: &mut Scene, hour: &Hour, panorama: &Texture2D) -> NodeId {
    let texture = register(scene, panorama);
    let (haze, warm) = (tint(hour.haze, 1.0), tint(hour.sun_color, 1.0));
    let [r, g, b] = hour.sky_gain;
    let look = ShaderMaterial::from_fragment(SKY_WGSL)
        .with_uniform(0, hour.sun_dir.extend(-0.05).to_array())
        .with_uniform(1, [r, g, b, hour.sun_dir.z.atan2(hour.sun_dir.x)])
        .with_uniform(2, [haze[0], haze[1], haze[2], 1.0])
        .with_uniform(3, [warm[0], warm[1], warm[2], 1.0])
        .with_texture(0, texture)
        .with_depth_write(false)
        .with_double_sided(true);
    scene.add(
        Mesh::new(SphereGeometry::new(SKY, 32), StandardMaterial::default())
            .with_shader(look)
            .with_name("again-sky")
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false)
            .with_frustum_culled(false),
    )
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
        (s.nave.1 + 60.0, "round-the-meadow"),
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
    let panorama = add_light(&mut scene, ctx, &hour)?;
    let sky = sky(&mut scene, &hour, &panorama);
    let look = TubeStyle {
        sun_dir: hour.sun_dir,
        seen: true,
        ..style()
    };
    tube(&mut scene, ctx, way, (0.0, stops.mouth), &look)?;
    tube(&mut scene, ctx, way, (stops.tail, way.rail.length()), &look)?;

    let sites = Sites::new(way);
    let ground = Ground::new(way, &sites);
    ground::hill(&mut scene, &ground);
    ground::mushrooms(&mut scene, &ground);
    let river = River::new(&mut scene, way, |x, z| ground.height(x, z));
    let shells = Shells::new(&mut scene, way, &sites);
    let mut rose = Rose::new(&mut scene, way);
    let stuff = Stuff::new(ctx, &mut scene);
    let aboard = Shared::<Aboard>::default();
    let mut company = Company::new(&mut scene, way, &stuff, aboard.clone());
    let carriage = find(&scene, RIDER).first().copied();
    let sun = way.water(stops.rose).0;

    let mut s = 0.0;
    let animate = move |scene: &mut Scene, time: f32| {
        let at = carriage
            .and_then(|rider| scene.transform_mut(rider))
            .map_or(Vec3::ZERO, |t| t.position);
        s = along(&way.rail, s, at);
        if let Some(transform) = scene.transform_mut(sky) {
            transform.position = at;
        }
        if let Some(shader) = scene.shader_mut(sky) {
            let to = (sun - at).with_y((sun.y - at.y).max(-20.0)) + Vec3::Z * 60.0;
            shader.uniforms[0] = to.normalize_or(Vec3::Z).extend(-0.05).to_array();
            shader.uniforms[1][3] = to.z.atan2(to.x);
        }
        river.show(scene, way, s);
        shells.show(scene, way, s);
        rose.show(scene, way, s, time);
        company.show(scene, way, s, time);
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
            within: ((stops.wide - 22.0) / length, (stops.lift + 193.0) / length),
            scripted: SCRIPTED.map(|at| (stops.wide + at) / length).to_vec(),
            aboard,
        }),
        carriage,
        baked: BakedLights::default(),
        bake: BakeSpec::disabled(),
        animate: Some(Box::new(animate)),
    })
}
