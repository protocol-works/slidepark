//! The ride back, through the whale, on nothing but water: it wells up on her tongue, runs down her throat, and carries
//! whoever sits in it all the way. No trough is under it. Behind her throat she is as wide as a church: gilded ribs stand from
//! her spine to the floor, her sides are skin so thin that the galaxy shows through it, and in the middle
//! hangs her heart, a lantern as large as a room, that the way goes once and a half round. All the light
//! there is comes and goes with it, slowly. Then it climbs into the light of the moon, out by the
//! blowhole and over her brow, turns, and one sees who that was. The tube to the Terminus begins within a bank of
//! cloud, where nothing is to be seen.
//!
//! `through/flow.rs`: the water; `through/her.rs`: her shape round the ride; `through/heart.rs`: the lantern, and who warms their hands
//! at it; `through/shaders.rs`.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::glam::Vec4;
use relic::prelude::*;

use super::super::cord::Aboard;
use super::super::meshkit::{Batch, smooth};
use super::super::rail::Rail;
use super::super::seam::SLEEVE;
use super::super::slides::course::Course;
use super::down::veil_the_rings;
use super::kit::{RIDER, add_glass, along, glass, quiet_rings};
use super::strike::{IN_A_ROW, Strikes, glow};
use crate::interact::kit::{Parts, find_all};
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::shared::Shared;
use crate::zone::{Animator, BuildCtx, BuildResult};
use crate::zones::deep_sky::looks::sky::VEIL_WGSL;
use crate::zones::deep_sky::looks::sparks::{self, quads};
use crate::zones::deep_sky::looks::whale::Abroad;
use crate::zones::deep_sky::looks::whale::gullet::GULLET_WGSL;
use crate::zones::deep_sky::looks::whale::skins::{INTO_WGSL, LAID_WGSL, WITHIN_WGSL};
use crate::zones::deep_sky::looks::{ground, hash, puffs, sky, unseen, webs};
use crate::zones::deep_sky::plan::Puff;

mod flow;
mod heart;
mod her;
mod shaders;
#[cfg(test)]
mod tests;

use flow::{Behind, Flow};
use her::Her;
use shaders::{
    AHEAD_WGSL, FLESH_WGSL, GILT_WGSL, HALO_WGSL, LIP_WGSL, LOST_WGSL, MIST_WGSL, PLUG_WGSL,
    SHAFT_WGSL, SPOUT_WGSL, THINS_WGSL,
};

/// Where the tube to the Terminus begins, as a fraction of the ride: within the cloud. Before it there is only water.
pub const CLOSES: f32 = 0.935;
/// From where to where the cloud lies about the rider so that they see nothing of that, metres before it and behind, and
/// over how many metres it thickens and thins.
const BLIND: (f32, f32) = (1.0, 0.0);
const THICKENS: (f32, f32) = (30.0, 7.9);
/// How many metres before it there is anything of that tube at all.
const THERE: f32 = 5.0;
/// The colour of it there, full of the light of the moon: as white as it gets without being blown out.
const WHITE: [f32; 3] = [1.75, 1.81, 1.90];
/// Where the last of it hangs, metres from where the tube begins, and how wide.
const PLUGS: [(f32, f32); 2] = [(2.4, 1.2), (-0.5, 2.6)];
/// And metres before the end of the ride: what comes after that is of another tube, which knows nothing of any vapour.
const AHEAD: (f32, f32) = (SLEEVE + 0.1, 1.25);
/// How wide the tube is.
const TUBE: f32 = 0.85;
/// How far one sees in it; and how far once it begins to hide what is near, which it does more slowly.
const SEES: f32 = 0.5;
const DIMS: (f32, f32) = (0.22, 38.0);
/// How thick it is when the vapour on its bank begins to go into it, and when none of that is left.
const GONE: (f32, f32) = (0.06, 0.34);
/// How many heads of mist there are before it.
const HEADS: usize = 80;
/// Where a rib is in reach.
pub const REACH: (f32, f32) = (0.120, 0.440);
/// The one turn of the way about her heart that its middle is taken from, in metres along the ride.
const TURN: (f32, f32) = (44.0, 30.8);
/// Where the way comes out of her, about: [`Her::out`] for whoever has not got the rail.
pub const BLOWHOLE: f32 = 0.480;
/// How long one beat of her heart takes.
const BEAT: f32 = 6.5;
/// How high the top of the cloud is that she lies in.
const CLOUD: f32 = -3.4;
/// How far over the middle of the turns her heart hangs: high enough to be seen in full over the water from her
/// lips.
const HANGS: f32 = 1.7;

/// The way through her and away.
pub fn course(course: Course) -> Course {
    course
        // Down her throat, and aside to where the round about her heart begins.
        .straight(14.5, 1.0)
        .arc(8.4, -35.0, 0.2)
        .arc(8.4, 35.0, 0.2)
        // Once and a half round it.
        .arc(4.9, 540.0, 3.9)
        // Up and out by the blowhole.
        .straight(6.5, -0.3)
        .arc(8.4, 45.0, -3.0)
        .arc(8.4, -45.0, -4.4)
        .straight(13.0, -2.6)
        // Over her brow, back towards her, along her side and away.
        .arc(13.0, 214.0, 3.1)
        .straight(12.0, 1.4)
        .arc(12.0, -124.0, 1.6)
        .straight(7.0, 0.6)
}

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

/// From where to where after the hole the cloud on her brow sinks, in metres, until none of it stands over her skin; and then
/// from where to where that comes out over it. Until then whoever looks over their shoulder sees down into her.
const SINKS: (f32, f32) = (6.0, 13.0);
const COMES: f32 = 7.0;
const CLEARS: (f32, f32) = (12.0, 21.0);

/// How thick the cloud is about whoever is `off` metres past where the tube begins.
fn thick(off: f32) -> f32 {
    // It thins evenly, or all of the tube would be there within a few steps.
    let left = ((BLIND.1 + THICKENS.1 - off) / THICKENS.1).clamp(0.0, 1.0);
    // First as a breath and then faster and faster: it is white all round for a moment only.
    let comes = ((off + BLIND.0 + THICKENS.0) / THICKENS.0).clamp(0.0, 1.0);
    comes * comes * (0.6 * left + 0.4 * smooth(0.0, 1.0, left))
}

/// The air `air` with so much of the cloud in it: one sees less and less far, by the same share every metre, and what one sees
/// is the light in it.
fn whitens(air: &Fog, thick: f32) -> Fog {
    let mut fog = *air;
    let (from, to, share) = if thick < DIMS.0 {
        (air.far, DIMS.1, thick / DIMS.0)
    } else {
        (DIMS.1, SEES, (thick - DIMS.0) / (1.0 - DIMS.0))
    };
    fog.far = from * (to / from).powf(share);
    fog.near = (air.near * (1.0 - thick)).min(0.08 * fog.far);
    // What is far off goes into the night first, and only what the cloud itself hides into the white of it.
    let pale = smooth(DIMS.0, 0.50, thick);
    for (own, white) in fog.color.iter_mut().zip(WHITE) {
        *own += (white - *own) * pale;
    }
    fog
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
    let [hole, long, wide] = her.way_out();
    let blows = her.blows();
    let at_heart = middle + Vec3::Y * HANGS;

    let bays = format!("const FIRST: f32 = {:.5};\n", her::FIRST);
    let module = [
        MODULE_WGSL,
        COMMON_WGSL,
        WITHIN_WGSL,
        GULLET_WGSL,
        &bays,
        FLESH_WGSL,
    ];
    let look = ShaderMaterial::new(module.concat())
        .with_double_sided(true)
        .with_uniform(0, [0.0, her.share(middle.x), her::APART, 0.0])
        .with_uniform(1, at_heart.extend(0.0).to_array())
        .with_uniform(2, her.middle())
        .with_uniform(3, [hole, long, wide, 1.0])
        .with_uniform(5, blows.extend(her::HOLE.0).to_array())
        .with_uniform(6, her.up_there().extend(her::HOLE.1).to_array());
    let sides = (her.sides(rail).into_iter())
        .map(|mesh| scene.add(unseen(Geometry::custom(mesh), look.clone(), "her-inside")))
        .collect::<Vec<_>>();

    let mut gilt = Batch::new();
    let mut feet = Parts::new();
    for k in 0..her::PAIRS {
        her.rib(&mut gilt, &mut feet, k);
    }
    her.spine(&mut gilt);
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

    let flow = Flow::new(scene, rail, &her, at_heart);
    let behind = Behind::new(scene, at_heart);

    // The air round her heart is full of its light: that is what one sees of it from her lips.
    let look = ShaderMaterial::new(format!("{MODULE_WGSL}{COMMON_WGSL}{HALO_WGSL}"))
        .additive()
        .with_depth_write(false)
        .with_double_sided(true)
        .with_uniform(0, at_heart.extend(0.0).to_array());
    let corners = quads(1, |_, at| Vertex::new([0.0; 3], [0.0, 1.0, 0.0], at));
    let halo = scene.add(unseen(Geometry::custom(corners), look, "heart-light"));

    let [x, y, z] = blows.to_array();
    let [up_x, up_y, up_z] = her.up_there().to_array();
    let (half, narrow) = her::HOLE;
    let on_her = format!(
        "const BLOWS = vec4<f32>({x:.4}, {y:.4}, {z:.4}, {half:.4});\n\
         const BLOWS_UP = vec4<f32>({up_x:.4}, {up_y:.4}, {up_z:.4}, {narrow:.4});\n{INTO_WGSL}"
    );
    // Outside: her, as she is in the Deep Sky once she has all her stars, in the top of the cloud.
    let mut abroad = Abroad::new(scene, ctx, her.place(), her.way_out(), &on_her)?;
    let lip = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{WITHIN_WGSL}{LIP_WGSL}"))
        .with_uniform(0, middle.extend(0.0).to_array())
        .with_double_sided(true);
    scene.add(unseen(Geometry::custom(her.rim()), lip, "blowhole"));
    // Its folds are finest where the rider comes closest to it.
    let bank = blows.lerp(rail.position(length), 0.8);
    let mut heavens = sky::Heavens::new(scene, ctx, bank.with_y(CLOUD))?;
    // She lies with her mouth in one bank of it, and the water goes into another.
    let last = rail.position(length);
    let on = rail.tangent(length);
    heavens.heap(
        scene,
        [
            (Vec3::X * -14.0, Vec3::X * 7.0, 3.6, 4.5),
            (last - on * 14.2, last + on * 14.0, 4.8, 7.5),
        ],
    );
    // What lies on her brow is the same cloud, without a seam between the two.
    let laid = heavens
        .lay(scene, her.brow(), &format!("{on_her}{LAID_WGSL}"))
        .ok_or("the cloud has no look")?;
    for node in find_all(scene, |name| name == "great-cloud") {
        if let Some(shader) = scene.shader_mut(node) {
            let (starts, clear) = (
                "@fragment\nfn fs_main(in: VertOut) -> @location(0) vec4<f32> {",
                "    if (is_within(in.world_pos)) { discard; return vec4<f32>(0.0); }",
            );
            let cut = format!("{on_her}{starts}\n{clear}");
            shader.wgsl = shader.wgsl.replace(starts, &cut).into();
        }
    }
    // The rings of that tube, told by metres from where it begins, come up out of the vapour as pale as its walls.
    quiet_rings(scene, (-10.0, 8.0), -5.0);
    veil_the_rings(scene, 0.0);
    for node in find_all(scene, |name| name == "tube-lining") {
        if let Some(shader) = scene.shader_mut(node) {
            let lit = "return vec4<f32>(light, 1.0);";
            let veiled = "return vec4<f32>(veiled(light, distance(scene.camera_pos.xyz, in.world_pos)), 1.0);";
            shader.wgsl = format!("{VEIL_WGSL}{}", shader.wgsl.replace(lit, veiled)).into();
        }
    }
    // What closes the tube there, for whoever is not in it yet: vapour.
    let mut discs = Parts::new();
    for (off, wide) in PLUGS {
        let at = rail.position(CLOSES * length + off);
        let (_, right, up) = rail.frame(CLOSES * length + off);
        discs.sheet(1, 1, |u, v| {
            let (x, y) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
            (at + (right * x + up * y) * wide, [x, y])
        });
    }
    let discs = Geometry::custom(discs.mesh());
    let look = ShaderMaterial::from_fragment(PLUG_WGSL).with_double_sided(true);
    // From further off there is nothing behind it at all, or the corners of the tube would show in it as shade.
    let wall = scene.add(unseen(discs.clone(), look.clone(), "vapour-in-the-tube"));
    let look = look.transparent().with_depth_write(false);
    let plug = scene.add(unseen(discs, look, "vapour-in-the-tube"));
    let mut disc = Parts::new();
    let (_, right, up) = rail.frame(length - AHEAD.0);
    disc.sheet(1, 1, |u, v| {
        let (x, y) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
        let at = rail.position(length - AHEAD.0) + (right * x + up * y) * AHEAD.1;
        (at, [x, y])
    });
    let look = ShaderMaterial::from_fragment(format!("{VEIL_WGSL}{AHEAD_WGSL}"))
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true)
        .with_uniform(0, [AHEAD.1 / TUBE, 0.0, 0.0, 0.0]);
    let ahead = scene.add(unseen(Geometry::custom(disc.mesh()), look, "vapour-ahead"));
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
        let (own, seen) = (
            "seen * model.custom[4].rgb",
            "veiled(seen * model.custom[4].rgb, near * wide)",
        );
        look.wgsl = format!("{VEIL_WGSL}{}", look.wgsl.replace(own, seen)).into();
        let mut cloud = unseen(round_cloud.clone(), look, "wisp");
        cloud.transform = Transform::from_translation(puff.at).with_scale(Vec3::splat(radius));
        vapour.push(scene.add(cloud));
    }
    // And it thickens about whoever comes to it, the more the nearer they are.
    let begins = CLOSES * length;
    let heads = quads(HEADS, |k, corner| {
        let roll = |seed: u32| hash(k as u32, seed);
        let s = begins + BLIND.1 - (BLIND.0 + THICKENS.0) * roll(961).powf(1.5);
        let (_, right, up) = rail.frame(s);
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let at = rail.position(s)
            + right * (side * (0.6 + 3.8 * roll(962)))
            + up * (2.9 * roll(963) - 0.9);
        Vertex::new(at.to_array(), [0.0, 1.0, 0.0], corner)
    });
    let look = ShaderMaterial::new(format!("{MODULE_WGSL}{COMMON_WGSL}{MIST_WGSL}"))
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true);
    let mist = scene.add(unseen(Geometry::custom(heads), look, "bank-mist"));
    let air = scene.fog.ok_or("the night has no air")?;
    // What is outside is lost in it for good before one is in the midst of it, however near it is: the top of the cloud
    // would cross the picture as a shadow. In the tube it thins as mist does, and nothing in it has a rim.
    let tube_nodes = find_all(scene, |name| name.starts_with("tube-"));
    let mut veiled = tube_nodes.clone();
    veiled.push(ahead);
    for node in find_all(scene, |_| true) {
        let within = veiled.contains(&node);
        if let Some(shader) = scene.shader_mut(node)
            && shader.wgsl.contains(VEIL_WGSL)
        {
            let veil = if within { THINS_WGSL } else { LOST_WGSL };
            shader.wgsl = shader.wgsl.replace(VEIL_WGSL, veil).into();
        }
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
    // What there is of its light under the water where that climbs away over the throat.
    let climbs = rail.position(0.435 * length) - Vec3::Y * 2.1;
    let ember = move |much: f32| PointLight::new(climbs, 0xff9a62, much, 9.0);
    let under = scene.add_point_light(ember(2.0));
    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    let rises = blows + Vec3::new(-165.0, 16.0, -30.0);
    let mut strikes = Strikes::new(aboard.clone());
    let rail = rail.clone();
    let (mut s, mut then) = (0.0, 0.0);
    let mut origin: Option<f32> = None;
    let mut shown = true;
    let eyes = find_all(scene, |name| name == "galaxy-eye");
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
        // What is far off comes up over the rim of the hole as the rider does.
        let beyond = s > her.out - 4.0;
        // In the bank of cloud one sees one's own feet.
        let tube = CLOSES * length;
        let thick = thick(s - tube);
        flow.show(scene, time, (s, at), (much, swell));
        behind.show(scene, time, s, s < her.out - 3.5);
        let lies = smooth(CLEARS.1, CLEARS.0, s - her.out);
        let at_hole = f32::from(u8::from(s > her.out - COMES));
        for node in &sides {
            // Whoever has just come out sees down into her still.
            scene.set_visible(*node, lies > 0.0);
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0][0] = much;
                shader.uniforms[0][3] = time;
                shader.uniforms[1][3] = swell;
                shader.uniforms[4] = [Behind::open(s), at_hole, 0.0, 0.0];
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
        // The islands have gone into the night before the cloud gets any paler than that.
        for node in &park {
            scene.set_visible(*node, beyond && s < tube && thick < DIMS.0 + 0.01);
        }
        for node in &vapour {
            scene.set_visible(*node, outside && thick < GONE.1);
            if let Some(shader) = scene.shader_mut(*node) {
                // They have gone into it before it gets paler than they are.
                shader.uniforms[4][3] = smooth(GONE.0, GONE.1, thick);
            }
        }
        if let Some(place) = scene.transform_mut(laid) {
            *place = her.lies(smooth(SINKS.1, SINKS.0, s - her.out));
        }
        scene.set_visible(laid, outside && lies > 0.0);
        // Nobody sees the tube from outside: until they are at its mouth it is not there.
        let there = s > tube - THERE;
        if !there || !shown {
            for node in &tube_nodes {
                scene.set_visible(*node, there);
            }
        }
        shown = there;
        scene.set_visible(mist, thick > 0.0 && s < tube + BLIND.1);
        if let Some(shader) = scene.shader_mut(mist) {
            shader.uniforms[0] = [time, thick, 0.0, 0.0];
        }
        scene.fog = Some(whitens(&air, thick));
        scene.set_visible(ahead, thick > 0.0 && s > tube - BLIND.0);
        // Behind whoever has come through it hangs there still, for a look over the shoulder.
        let after = smooth(3.0, 5.0, s - tube);
        scene.set_visible(plug, there && thick.max(after) > 0.0);
        scene.set_visible(wall, thick >= 1.0 && s < tube + PLUGS[1].0 - 2.3);
        if let Some(shader) = scene.shader_mut(plug) {
            let [r, g, b] = WHITE;
            shader.uniforms[0] = [thick.max(after), f32::from(u8::from(s > tube)), 0.0, 0.0];
            shader.uniforms[1] = [r, g, b, 0.0];
        }
        if let Some(shader) = scene.shader_mut(feet) {
            shader.uniforms[1][0] = -0.25 + 0.5 * much;
        }
        scene.set_visible(beam, !outside);
        if let Some(shader) = scene.shader_mut(beam) {
            shader.uniforms[0] = [0.34, time, 0.0, 0.0];
        }
        scene.set_visible(halo, !outside);
        if let Some(shader) = scene.shader_mut(halo) {
            shader.uniforms[0][3] = much;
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
        abroad.show(scene, time, dt, outside, lies);
        // From within they would hang in the air: her throat is narrower there than she is.
        for node in eyes.iter().filter(|_| lies > 0.0) {
            scene.set_visible(*node, false);
        }
        // On the way round her heart the hole is behind the rider, and then it is in it already.
        scene.set_visible(wheel, s > her.out - 35.0);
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
        heavens.floor(s > her.out - 2.2);
        heavens.light(scene, false);
        heavens.dim(scene, 0.05 + 0.95 * out);
    })))
}
