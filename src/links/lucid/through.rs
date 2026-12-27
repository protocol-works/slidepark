//! The ride back, through the whale. Behind her mouth she is as wide as a church: gilded ribs stand from
//! her spine to the floor, her sides are skin so thin that the galaxy shows through it, and in the middle
//! hangs her heart, a lantern as large as a room, that the way goes once and a half round. All the light
//! there is comes and goes with it, slowly. Then it climbs into the light of the moon, out by the
//! blowhole and over her brow, turns, and one sees who that was.
//!
//! `through/her.rs`: her shape round the ride; `through/heart.rs`: the lantern, and who warms their hands
//! at it; `through/shaders.rs`.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::glam::Vec4;
use relic::prelude::*;

use super::super::cord::Aboard;
use super::super::meshkit::{Batch, hoop, smooth};
use super::super::rail::Rail;
use super::kit::{RIDER, add_glass, along, glass, quiet_rings};
use super::strike::{IN_A_ROW, Strikes, glow};
use crate::interact::kit::{Parts, find_all};
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::shared::Shared;
use crate::zone::{Animator, BuildCtx, BuildResult};
use crate::zones::deep_sky::looks::sparks::{self, quads};
use crate::zones::deep_sky::looks::whale::Abroad;
use crate::zones::deep_sky::looks::whale::skins::WITHIN_WGSL;
use crate::zones::deep_sky::looks::{ground, hash, puffs, sky, unseen, webs};
use crate::zones::deep_sky::plan::Puff;

mod heart;
mod her;
mod shaders;

use her::Her;
use shaders::{FLESH_WGSL, GILT_WGSL, LIP_WGSL, SHAFT_WGSL, SPOUT_WGSL};

/// Where the trough is, which has no roof, as fractions of the ride: before it there is only her throat, and
/// after it a tube. And where a rib is in reach.
pub const OPEN: (f32, f32) = (0.082, 0.923);
pub const REACH: (f32, f32) = (0.120, 0.440);
/// The one turn of the way about her heart that its middle is taken from, in metres along the ride.
const TURN: (f32, f32) = (44.0, 30.8);
/// Where the way comes out of her, about: [`Her::out`] for whoever has not got the rail.
pub const BLOWHOLE: f32 = 0.480;
/// How long one beat of her heart takes.
const BEAT: f32 = 6.5;
/// How high the top of the cloud is that she lies in.
const CLOUD: f32 = -3.4;
/// How far over the middle of the turns her heart hangs: high enough to be seen in full over the rim of
/// the trough from the end of her throat.
const HANGS: f32 = 1.7;

/// How bright her heart is at `time`, `0.0..=1.0`.
pub fn beat(time: f32) -> f32 {
    let k = (time / BEAT).fract() * TAU;
    (0.62 * (1.0 - k.cos()) * 0.5 + 0.38 * (1.0 - (2.0 * k - 0.9).cos()) * 0.5).clamp(0.0, 1.0)
}

/// The middle of what the ride goes round.
fn heart_of(rail: &Rail) -> Vec3 {
    const STEPS: u32 = 48;
    let sum: Vec3 = (0..STEPS)
        .map(|k| rail.position(TURN.0 + TURN.1 * k as f32 / STEPS as f32))
        .sum();
    (sum / STEPS as f32).with_y(-3.3)
}

/// The light that falls in by the hole: sheets of it that cross in the middle.
fn shaft(her: &Her) -> MeshData {
    let top = her.blows() + Vec3::Y * 0.4;
    let foot = top + Vec3::new(3.6, -8.6, 0.5);
    let mut parts = Parts::new();
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU * 0.5 + 0.3;
        let across = Vec3::new(a.cos() * 1.9, 0.0, a.sin() * 1.35);
        parts.sheet(6, 12, |u, v| {
            let x = u * 2.0 - 1.0;
            (top.lerp(foot, v) + across * x * (1.0 + 0.7 * v), [x, v])
        });
    }
    parts.mesh()
}

/// What the trough hangs from where it climbs through her: a gilt cradle every few metres, on two rods
/// from her spine, and a keel under it from one to the next.
fn hang(gilt: &mut Batch, rail: &Rail, her: &Her) {
    const APART: f32 = 2.8;
    const WIDE: f32 = 0.99;
    let from = rail.length() * 0.405;
    let last = her.out - 2.2;
    let many = ((last - from) / APART).max(0.0) as u32;
    let mut cradles = Batch::new();
    let foot = |s: f32| rail.position(s) - rail.frame(s).2 * (WIDE + 0.03);
    for k in 0..=many {
        let s = from + APART * k as f32;
        let at = rail.position(s);
        let (_, right, up) = rail.frame(s);
        let on = rail.tangent(s);
        hoop(
            &mut cradles,
            at,
            on,
            right,
            up,
            (WIDE, WIDE + 0.05),
            0.05,
            0.62 * PI,
            30,
        );
        let spine = her.skin(her.share(at.x), 0.0, 0.75);
        for side in [-1.0_f32, 1.0] {
            let a = 0.62 * PI * side;
            let rim = at + (right * a.sin() - up * a.cos()) * (WIDE + 0.02);
            cradles.rod(rim, spine, 0.03, 10);
        }
        for piece in 0..4 {
            let a = s + APART * piece as f32 / 4.0;
            if k < many {
                cradles.rod(foot(a), foot(a + APART / 4.0), 0.035, 8);
            }
        }
    }
    for mut mesh in cradles.finish() {
        for vertex in &mut mesh.vertices {
            // None of her ribs.
            vertex.uv[1] = 60.0;
        }
        gilt.append(&mesh, Mat4::IDENTITY);
    }
}

/// Keeps the bank of cloud out of the tube that goes into it: its top runs right across the mouth, and stood in it
/// like a plate.
fn clear_the_mouth(scene: &mut Scene, rail: &Rail) {
    const APART: f32 = 1.2;
    const WIDE: f32 = 0.86;
    let length = rail.length();
    let from = OPEN.1 * length - 7.0;
    let many = ((length - from) / APART).ceil() as usize + 1;
    let points: String = (0..=many)
        .map(|k| rail.position((from + APART * k as f32).min(length)))
        .map(|p| format!("vec3<f32>({:.3}, {:.3}, {:.3}), ", p.x, p.y, p.z))
        .collect();
    let bore = format!(
        "var<private> BORE: array<vec3<f32>, {}> = array<vec3<f32>, {0}>({points});
fn in_the_bore(p: vec3<f32>) -> bool {{
    if (distance(p, BORE[0]) > {:.2}) {{ return false; }}
    for (var k = 0; k < {many}; k++) {{
        let way = BORE[k + 1] - BORE[k];
        let on = clamp(dot(p - BORE[k], way) / max(dot(way, way), 1e-4), 0.0, 1.0);
        if (distance(p, BORE[k] + way * on) < {WIDE:.2}) {{ return true; }}
    }}
    return false;
}}
",
        many + 1,
        length - from + 1.0
    );
    const FIRST: &str = "    let p = in.world_pos.xz;\n";
    for node in find_all(scene, |name| name == "great-cloud") {
        if let Some(shader) = scene.shader_mut(node) {
            let cut = format!("    if (in_the_bore(in.world_pos)) {{ discard; }}\n{FIRST}");
            shader.wgsl = format!("{}{bore}", shader.wgsl.replacen(FIRST, &cut, 1)).into();
        }
    }
}

pub fn dress(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    aboard: &Shared<Aboard>,
) -> BuildResult<Option<Animator>> {
    let length = rail.length();
    let middle = heart_of(rail);
    let her = Her::round(rail, middle);
    if her.out == 0.0 {
        return Err("the ride through the whale does not come out of her".into());
    }
    // The trough is told by metres from where it begins.
    let begins = rail.rest(OPEN.0 * length).1;
    let trough = (-10.0, OPEN.1 * length - begins);
    quiet_rings(scene, trough, her.out - begins);
    let [hole, long, wide] = her.way_out();
    let blows = her.blows();
    let at_heart = middle + Vec3::Y * HANGS;

    let bays = format!("const FIRST: f32 = {:.5};\n", her::FIRST);
    let module = [MODULE_WGSL, COMMON_WGSL, WITHIN_WGSL, &bays, FLESH_WGSL];
    let look = ShaderMaterial::new(module.concat())
        .with_double_sided(true)
        .with_uniform(0, [0.0, her.share(middle.x), her::APART, 0.0])
        .with_uniform(1, at_heart.extend(0.0).to_array())
        .with_uniform(2, her.middle())
        .with_uniform(3, [hole, long, wide, 1.0]);
    let sides = (her.sides(rail, OPEN.0 * length - 0.7).into_iter())
        .map(|mesh| scene.add(unseen(Geometry::custom(mesh), look.clone(), "her-inside")))
        .collect::<Vec<_>>();

    let mut gilt = Batch::new();
    let mut feet = Parts::new();
    for k in 0..her::PAIRS {
        her.rib(&mut gilt, &mut feet, k);
    }
    her.spine(&mut gilt);
    hang(&mut gilt, rail, &her);
    let look = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{GILT_WGSL}"))
        .with_uniform(0, at_heart.extend(0.0).to_array())
        .with_uniform(1, blows.extend(1.0).to_array());
    let mut bones = (gilt.finish().into_iter())
        .map(|mesh| scene.add(unseen(Geometry::custom(mesh), look.clone(), "her-ribs")))
        .collect::<Vec<_>>();
    let feet = add_glass(scene, feet, glass([1.0, 0.50, 0.20], 0.9), "rib-lights");
    let mut heart = heart::Heart::new(scene, ctx, at_heart, &her)?;
    bones.push(heart.cage(scene, look));
    let look = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{SHAFT_WGSL}"))
        .additive()
        .with_depth_write(false)
        .with_double_sided(true);
    let beam = scene.add(unseen(Geometry::custom(shaft(&her)), look, "moon-shaft"));

    // Outside: her, as she is in the Deep Sky once she has all her stars, in the top of the cloud.
    let mut abroad = Abroad::new(scene, ctx, her.place())?;
    let lip = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{WITHIN_WGSL}{LIP_WGSL}"))
        .with_uniform(0, middle.extend(0.0).to_array())
        .with_double_sided(true);
    scene.add(unseen(Geometry::custom(her.rim()), lip, "blowhole"));
    // Its folds are finest where the rider comes closest to it.
    let bank = blows.lerp(rail.position(length), 0.8);
    let mut heavens = sky::Heavens::new(scene, ctx, bank.with_y(CLOUD))?;
    // The tube comes out of one bank of it, at her mouth, and goes into another.
    let last = rail.position(length);
    let on = rail.tangent(length);
    heavens.heap(
        scene,
        [
            (Vec3::X * -14.0, Vec3::X * 7.0, 3.6, 4.5),
            (last - on * 14.2, last + on * 14.0, 4.8, 7.5),
        ],
    );
    clear_the_mouth(scene, rail);
    // Beyond her the park goes on.
    let way: Vec<Vec3> = (0..=60)
        .map(|k| rail.position(length * k as f32 / 60.0))
        .collect();
    let park = ground::from_afar(scene, ctx, bank.with_y(CLOUD), &way)?;
    // Vapour lies on that bank, or its edge would be a hard one.
    let across = on.cross(Vec3::Y).normalize_or(Vec3::Z);
    let round_cloud = puffs::round();
    let mut vapour = Vec::new();
    for (k, (off, aside, high, radius)) in [
        (-17.0, 7.5, 0.6, 5.8),
        (-15.0, -8.0, 0.8, 6.0),
        (-8.0, 9.0, 2.0, 6.6),
        (-6.0, -9.5, 2.0, 6.6),
        (0.0, 3.5, 4.0, 6.8),
        (3.0, -5.0, 4.0, 6.8),
        (7.0, 11.0, 2.2, 7.0),
        (13.0, -3.0, 3.4, 7.2),
    ]
    .into_iter()
    .enumerate()
    {
        let puff = Puff {
            at: (last + on * off + across * aside).with_y(CLOUD + 3.4 + high),
            radius,
        };
        let mut look = puffs::vapour(&puff, 80 + k as u32);
        look.uniforms[2][3] = 0.60;
        let mut cloud = unseen(round_cloud.clone(), look, "wisp");
        cloud.transform = Transform::from_translation(puff.at).with_scale(Vec3::splat(radius));
        vapour.push(scene.add(cloud));
    }
    // Over the brow of the hill of cloud a wheel of stars comes up, as wide as the night.
    let wheel = unseen(
        Geometry::custom(sparks::mesh(&webs::arms())),
        sparks::lit(1.7, 0.30, 0.45).with_uniform(0, [1.7, 0.30, 0.45, 2.4]),
        "star-wheel",
    );
    let wheel = scene.add(wheel);
    let spray = quads(3000, |k, corner| {
        let k = k as u32;
        let at = [hash(k, 901), hash(k, 902), hash(k, 903)];
        Vertex::new(at, [0.0, 1.0, 0.0], corner)
    });
    let look = ShaderMaterial::new(format!("{MODULE_WGSL}{SPOUT_WGSL}"))
        .additive()
        .with_depth_write(false)
        .with_double_sided(true)
        .with_uniform(1, (blows - Vec3::Y * 0.4).extend(0.0).to_array())
        .with_uniform(2, [0.0, 1.0, 0.0, 0.0])
        .with_uniform(3, [0.0, 0.0, 1.0, 0.0]);
    let spout = scene.add(unseen(Geometry::custom(spray), look, "spout"));

    // Her heart is a light, too: the only one in there that moves, and that slowly.
    let shines = move |much: f32| PointLight::new(at_heart, 0xff8a5a, much, 24.0);
    let lamp = scene.add_point_light(shines(20.0));
    // What there is of its light under the trough where that climbs away over the throat.
    let climbs = rail.position(0.435 * length) - Vec3::Y * 2.1;
    let ember = move |much: f32| PointLight::new(climbs, 0xff9a62, much, 9.0);
    let under = scene.add_point_light(ember(2.0));
    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    let rises = blows + Vec3::new(-165.0, 16.0, -30.0);
    let mut strikes = Strikes::new(aboard.clone());
    let rail = rail.clone();
    let (mut s, mut then) = (0.0, 0.0);
    let mut origin: Option<f32> = None;
    Ok(Some(Box::new(move |scene: &mut Scene, time: f32| {
        let dt = (time - then).clamp(0.0, 0.1);
        then = time;
        let at = (scene.transform_mut(rider)).map_or(Vec3::ZERO, |t| t.position);
        s = along(&rail, s, at);
        // Whoever strikes her ribs three times running is answered: the light goes from rib to rib
        // both ways, her heart swells, and from then on she blows higher.
        let rib = |ahead: f32| {
            let x = rail.position((s + ahead).min(length)).x;
            ((her.share(x) - her::FIRST) / her::APART).clamp(0.0, (her::PAIRS - 1) as f32)
        };
        strikes.step(time, |_| Vec3::X * rib(2.2).round());
        let answered = strikes.answered();
        let swell = answered.map_or(0.0, |age| smooth(0.2, 2.0, age) * smooth(13.0, 7.0, age));
        // From where the rider was then; and it leaves them a little brighter for good.
        origin = answered.map(|age| {
            if age > 0.0 {
                origin.unwrap_or(rib(0.0))
            } else {
                rib(0.0)
            }
        });
        let mut answer = [Vec4::ZERO; 3];
        if let (Some(age), Some(from)) = (answered, origin) {
            answer[0] = Vec4::new(from, age * 3.2, 0.16, 1.15 * smooth(0.0, 0.5, age));
        }
        let mut glows = strikes.glows(answer);
        // Before the first of them is struck three beckon, one after the other.
        for (k, glow) in glows.iter_mut().enumerate().take(IN_A_ROW as usize) {
            let shows = strikes.beckon(time, k as u32);
            if shows > 0.0 && s > REACH.0 * length - 8.0 {
                *glow = [rib(2.2 + 2.2 * k as f32).round(), 0.0, 0.0, 0.7 * shows];
            }
        }

        // Two soft swells, the second lower, and a rest.
        let beat = beat(time);
        let much = beat + 0.55 * swell;
        let outside = s > her.out - 0.2;
        for node in &sides {
            scene.set_visible(*node, !outside);
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0][0] = much;
                shader.uniforms[0][3] = time;
                shader.uniforms[1][3] = swell;
            }
        }
        for node in &bones {
            scene.set_visible(*node, !outside);
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0][3] = much;
            }
            glow(scene, *node, &glows, (1.0, 1.0));
        }
        scene.set_visible(feet, !outside);
        for node in vapour.iter().chain(&park) {
            scene.set_visible(*node, outside);
        }
        if let Some(shader) = scene.shader_mut(feet) {
            shader.uniforms[1][0] = -0.25 + 0.5 * much;
        }
        scene.set_visible(beam, !outside);
        if let Some(shader) = scene.shader_mut(beam) {
            shader.uniforms[0] = [0.34, time, 0.0, 0.0];
        }
        heart.show(scene, time, dt, (beat, swell), !outside);
        if let Some(light) = scene.point_lights_mut().get_mut(lamp) {
            let there = f32::from(u8::from(!outside));
            *light = shines((7.0 + 15.0 * much) * there);
        }
        if let Some(light) = scene.point_lights_mut().get_mut(under) {
            let there = f32::from(u8::from(!outside));
            *light = ember((1.6 + 2.2 * much) * there);
        }
        let high = answered.map_or(0.0, |age| smooth(0.0, 3.0, age));
        if let Some(shader) = scene.shader_mut(spout) {
            shader.uniforms[0] = [time, 9.5 + 6.5 * high, 7.0 + 2.5 * high, 0.12];
        }
        abroad.show(scene, time, dt, outside);
        scene.set_visible(wheel, outside);
        if let Some(place) = scene.transform_mut(wheel) {
            place.position = rises;
            place.rotation = Quat::from_rotation_y(-0.35)
                * Quat::from_rotation_z(-1.05)
                * Quat::from_rotation_y(time * TAU / 120.0);
            place.scale = Vec3::splat(1.25);
        }

        // In her there is only her own light; the moon is outside.
        let out = if s > her.out {
            1.0
        } else {
            smooth(8.0, 0.5, at.distance(blows))
        };
        heavens.floor(outside);
        heavens.light(scene, false);
        heavens.dim(scene, 0.05 + 0.95 * out);
    })))
}
