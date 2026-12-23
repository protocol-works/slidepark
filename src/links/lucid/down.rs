//! The ride to the Deep Sky, the star tube. Out of Terminus the roof stops, and the trough runs on by
//! itself through the night, in a lattice of iron hoops with a lamp at every joint and lit glass from
//! lamp to lamp: a constellation one can slide through. Then it goes down through the great cloud, and
//! under the cloud is the sea. The same lattice runs on through the water, a shoal winds round it, and
//! what was a shooting star is a fish.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::{Vertex, sphere_mesh};
use relic::glam::Vec4;
use relic::prelude::*;

use super::super::cord::Aboard;
use super::super::meshkit::{Batch, add_batch, hoop, smooth};
use super::super::rail::Rail;
use super::kit::{Metals, RIDER, add_glasses, along, glass, round};
use super::strike::{STRUCK_WGSL, Strikes, glow};
use crate::interact::kit::Parts;
use crate::shared::Shared;
use crate::zone::{Animator, BuildCtx, BuildResult};
use crate::zones::deep_sky::looks::life::shoals::{BLUE, GOLD, SILVER, School, Shoal};
use crate::zones::deep_sky::looks::sparks::{self, Spark};
use crate::zones::deep_sky::looks::water::sunken;
use crate::zones::deep_sky::looks::{puffs, sky, unseen, water};
use crate::zones::deep_sky::plan::Puff;
use crate::zones::guests::Act;
use crate::zones::guests::summer::{Bottom, Casual, Holiday, Outfit, Top};

/// Where the trough has no roof, as fractions of the ride, and where the glass is in reach.
pub const OPEN: (f32, f32) = (0.124, 0.880);
pub const REACH: (f32, f32) = (0.128, 0.862);
/// Where the top of the cloud is, as a fraction of the ride: the middle of the steep straight.
const PLUNGE: f32 = 0.523;
/// The hoops: how far they stand off the middle, how far that is over the ride, how far apart they are
/// and how many lamps one has.
const HOOP: f32 = 2.35;
const LIFT: f32 = 0.75;
const APART: f32 = 2.15;
const LAMPS: u32 = 9;
/// How much each hoop is turned on from the last, in lamps.
const LEAN: f32 = 0.5;
/// How far one sees under the cloud.
const MURK: f32 = 36.0;

/// A pane of coloured glass between three lamps, in a frame of lead. `uv` = how near it is to the first
/// lamp and to the second. Uniform 0 = its colour and how bright it is, 1 = (how much brighter now,
/// whether it is in the sea), 2 = the way to the moon.
const PANE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let b = vec3<f32>(in.uv, 1.0 - in.uv.x - in.uv.y);
    let edge = min(b.x, min(b.y, b.z));
    let wet = model.custom[1].y;
    // Blown, not rolled: streaks and seeds in it, and the streaks bend what it throws back.
    let p = in.world_pos;
    let at = vec2<f32>(b.x * 5.0 + p.x * 0.4, b.y * 19.0 + p.z * 0.4);
    let streak = noise2(at);
    let bent = vec2<f32>(noise2(at + vec2<f32>(0.0, 0.35)) - streak, noise2(at * 0.6 + 7.0) - 0.5);
    let flat = normalize(in.world_normal);
    let side = normalize(cross(flat, vec3<f32>(0.21, 0.97, 0.11)));
    let n = normalize(flat + side * bent.x * 0.55 + cross(flat, side) * bent.y * 0.30);
    let slant = 1.0 - abs(dot(flat, view));
    let seed = smoothstep(0.80, 0.95, noise2(vec2<f32>(b.x, b.y) * 46.0 + p.xz));
    let tint = model.custom[0].rgb;
    let corner = max(b.x, max(b.y, b.z));
    // Thicker, and so darker, towards the lead.
    let thin = smoothstep(0.0, 0.16, edge);
    let light = (0.10 + 0.72 * streak * streak + 0.26 * slant) * (0.42 + 0.58 * thin) + 0.30 * seed;
    let rung = struck(p);
    var c = tint * light * model.custom[0].w * (1.0 + model.custom[1].x + 3.2 * rung);
    c += mix(tint, vec3<f32>(1.0), 0.4) * rung * 0.35;
    // The lamps at its corners shine into it, and stand in it as small lights.
    c += mix(tint, vec3<f32>(1.0, 0.78, 0.48), 0.6) * pow(corner, 5.0) * 0.9;
    let r = reflect(-view, n);
    let moon = mix(model.custom[2].xyz, SUN, wet);
    let glint = pow(max(dot(r, moon), 0.0), 90.0) * 2.6 + pow(max(dot(-r, moon), 0.0), 90.0) * 1.1;
    c += mix(vec3<f32>(0.85, 0.92, 1.0), vec3<f32>(0.5, 0.95, 0.85), wet) * glint;
    let lamp = pow(max(1.0 - abs(corner - 0.80 - bent.x * 0.5) * 22.0, 0.0), 2.0) * smoothstep(0.5, 0.9, slant + streak * 0.5);
    c += vec3<f32>(1.0, 0.76, 0.44) * lamp * 0.8;
    let lead = smoothstep(0.024, 0.016, edge);
    let bright = smoothstep(0.020, 0.008, edge) * pow(max(dot(normalize(flat + side), moon), 0.0), 6.0);
    c = mix(c, vec3<f32>(0.035, 0.035, 0.045) + 0.35 * bright, lead);
    if (wet > 0.5) { c = drowned(c, p); }
    let alpha = mix(0.40 + 0.34 * slant + 0.24 * (1.0 - thin) + 0.3 * clamp(glint + rung, 0.0, 1.0), 1.0, lead) * smoothstep(0.25, 0.9, far);
    return vec4<f32>(c, clamp(alpha, 0.0, 1.0));
}
"#;

/// The light of the lamps on the iron they sit on. `uv.x` = turns of the hoop in lamps. Uniform 1.y =
/// whether it is in the sea.
const WARM_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let off = (abs(fract(in.uv.x + 0.5) - 0.5)) * 1.64;
    let c = vec3<f32>(1.0, 0.60, 0.26) * (0.020 / (0.022 + off * off)) * (0.55 + 0.45 * noise2(in.world_pos.xy * 21.0 + in.world_pos.z * 17.0));
    let far = length(in.world_pos - scene.camera_pos.xyz);
    let keep = exp(-far * mix(0.012, 0.045, model.custom[1].y));
    return vec4<f32>(c * keep * 0.55, 1.0);
}
"#;

/// The light that the swell gathers, running over the trough. `uv` = metres along it and across.
const THREADS_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let n = -normalize(in.world_normal);
    let q = (in.world_pos.xz - SUN.xz / SUN.y * in.world_pos.y) / 1.15;
    let threads = net(q, scene.time.x * 0.7);
    let far = length(in.world_pos - scene.camera_pos.xyz);
    let c = vec3<f32>(0.34, 0.80, 0.72) * pow(threads, 2.0) * clamp(dot(n, SUN) * 0.8 + 0.2, 0.0, 1.0);
    return vec4<f32>(c * 0.62 * exp(-far * 0.05) * in.uv.y, 1.0);
}
"#;

/// Who floats beside the first bend, in a swimming ring, and waves for nothing with their feet.
const FLOATER: [Outfit; 1] = [Outfit::new(
    Top::Shirt {
        cloth: 0xf2ece0,
        trim: Some(0xe8543a),
    },
    Bottom::Shorts(0xe8543a),
)
.bands(0xe8543a)
.ring(0xe8543a)];

/// Lamp `k` of hoop `i`.
fn lamp(rail: &Rail, from: f32, i: u32, k: u32) -> Vec3 {
    let (middle, right, up) = round(rail, from + APART * i as f32, LIFT);
    let a = (k as f32 + LEAN * i as f32) / LAMPS as f32 * TAU;
    middle + (right * a.cos() + up * a.sin()) * HOOP
}

/// The rod that is struck by hand number `pull` from `s` metres along the ride: a little ahead, on the
/// one side and then on the other.
fn rod_at(rail: &Rail, from: f32, s: f32, pull: u32) -> Vec3 {
    let i = ((s + 2.9 - from) / APART).round().max(0.0);
    let side = if pull.is_multiple_of(2) { 0.06 } else { 0.44 };
    let k = (side * LAMPS as f32 - LEAN * i)
        .round()
        .rem_euclid(LAMPS as f32);
    let (i, k) = (i as u32, k as u32);
    (lamp(rail, from, i, k) + lamp(rail, from, i + 1, k)) * 0.5
}

/// The lattice: what is lit in it.
struct Lattice {
    lamps: Vec<NodeId>,
    halos: NodeId,
    warm: NodeId,
    /// The rods and the panes, by colour.
    glass: [Vec<NodeId>; 3],
}

fn lattice(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    (from, to): (f32, f32),
) -> BuildResult<Lattice> {
    let hoops = ((to - from) / APART) as u32 + 1;
    let metals = Metals::new(scene, ctx)?;
    // Iron: the hoops, and what the trough hangs from; a boss for every lamp.
    let mut iron = Batch::new();
    let mut gilt = Batch::new();
    let mut lamps = Batch::new();
    let mut warm = Batch::new();
    let mut halos = Vec::new();
    // Glass in three colours that wind round each other.
    let mut rods: [Batch; 3] = std::array::from_fn(|_| Batch::new());
    let mut panes: [MeshData; 3] = std::array::from_fn(|_| MeshData::new(Vec::new(), Vec::new()));
    let mut pane = |hue: u32, corners: [Vec3; 3]| {
        let Some(mesh) = panes.get_mut(hue as usize % 3) else {
            return;
        };
        let middle = (corners[0] + corners[1] + corners[2]) / 3.0;
        let n = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
        let n = n.normalize_or(Vec3::Y).to_array();
        let first = mesh.vertices.len() as u16;
        for (at, uv) in corners
            .into_iter()
            .zip([[1.0, 0.0], [0.0, 1.0], [0.0, 0.0]])
        {
            // Clear of the lamps and their bosses.
            let at = middle + (at - middle) * 0.90;
            (mesh.vertices).push(Vertex::new(at.to_array(), n, uv));
        }
        mesh.indices.extend([first, first + 1, first + 2]);
    };
    let ball = sphere_mesh(1.0, 10, 16);
    let mut boss = Parts::new();
    boss.turned(
        &[
            (0.0, -0.05),
            (0.052, -0.05),
            (0.060, -0.01),
            (0.040, 0.012),
            (0.058, 0.030),
        ],
        10,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let boss = boss.mesh();
    for i in 0..hoops {
        let s = from + APART * i as f32;
        let (middle, right, up) = round(rail, s, LIFT);
        let along = rail.tangent(s);
        let radii = (HOOP - 0.035, HOOP + 0.035);
        let ring = |batch: &mut Batch, by: f32, sides: u32| {
            let radii = (radii.0 - by, radii.1 + by);
            hoop(
                batch,
                middle,
                along,
                right,
                up,
                radii,
                0.045 + by,
                TAU / 2.0,
                sides,
            );
        };
        ring(&mut iron, 0.0, 54);
        let mut glow = Batch::new();
        ring(&mut glow, 0.002, 54);
        for mut mesh in glow.finish() {
            for vertex in &mut mesh.vertices {
                let off = Vec3::from(vertex.pos) - middle;
                let turn = off.dot(up).atan2(off.dot(right)) / TAU;
                vertex.uv = [turn * LAMPS as f32 - LEAN * i as f32, 0.0];
            }
            warm.append(&mesh, Mat4::IDENTITY);
        }
        // The trough leans into its bends, and what it hangs from holds it by its rims.
        let trough = rail.position(s);
        let (_, across, over) = rail.frame(s);
        for side in [-1.0, 1.0] {
            let rim = trough + across * (side * 1.04) + over * 0.02;
            iron.rod(
                rim,
                middle + (right * side * 0.86 - up * 0.51) * HOOP,
                0.028,
                8,
            );
        }
        for k in 0..LAMPS {
            let at = lamp(rail, from, i, k);
            let out = (at - middle).normalize_or(Vec3::Y);
            lamps.append(
                &ball,
                Mat4::from_scale_rotation_translation(
                    Vec3::splat(0.082),
                    Quat::IDENTITY,
                    at - out * 0.075,
                ),
            );
            halos.push(Spark {
                at: at - out * 0.075,
                size: 0.62,
                warm: 0.96,
            });
            let stands = Quat::from_rotation_arc(Vec3::Y, -out);
            gilt.append(&boss, Mat4::from_rotation_translation(stands, at));
            if i + 1 < hoops {
                let (ahead, behind) = (
                    lamp(rail, from, i + 1, k),
                    lamp(rail, from, i + 1, (k + LAMPS - 1) % LAMPS),
                );
                // Two ribbons of glass wind round the way, and between them one looks out.
                if (k + 2 * i) % LAMPS < 3 {
                    pane(k + i, [at, lamp(rail, from, i, (k + 1) % LAMPS), ahead]);
                }
                if (k + 2 * i + 4) % LAMPS < 2 {
                    pane(k + i + 1, [at, behind, ahead]);
                }
                // One to the next hoop's lamp on either side of it: triangles all the way round.
                for (on, hue) in [(0, (k + i) % 3), (LAMPS - 1, (k + 2 * i) % 3)] {
                    let next = lamp(rail, from, i + 1, (k + on) % LAMPS);
                    let way = (next - at).normalize_or(Vec3::Y);
                    let (a, b) = (at + way * 0.10, next - way * 0.10);
                    rods[hue as usize].rod(a, b, 0.010, 7);
                    for (end, back) in [(a, way), (b, -way)] {
                        gilt.rod(end - back * 0.05, end + back * 0.045, 0.019, 7);
                    }
                }
            }
        }
    }
    add_batch(scene, iron, metals.iron, "star-hoops", false);
    add_batch(scene, gilt, metals.gilt, "star-bosses", false);
    let mut shine = MeshData::new(Vec::new(), Vec::new());
    if let Some(mesh) = warm.finish().into_iter().next() {
        shine = mesh;
    }
    let look = sunken(false, &[WARM_WGSL])
        .additive()
        .with_depth_write(false);
    let warm = scene.add(unseen(Geometry::custom(shine), look, "star-warmth"));
    let lamps = add_glasses(scene, lamps, &glass([1.0, 0.70, 0.36], 0.95), "star-lamps");
    let look = sparks::lit(0.5, 0.12, 0.10);
    let halos = Geometry::custom(sparks::mesh(&halos));
    let halos = scene.add(unseen(halos, look, "star-halos"));
    let hues = [[0.05, 0.55, 1.0], [0.50, 0.16, 1.0], [0.06, 0.95, 0.72]];
    let mut lit = (rods.into_iter().zip(hues))
        .map(|(rods, hue)| add_glasses(scene, rods, &glass(hue, 0.62), "star-glass"))
        .collect::<Vec<_>>()
        .into_iter();
    let mut glass: [Vec<NodeId>; 3] = std::array::from_fn(|_| lit.next().unwrap_or_default());
    for ((mesh, [r, g, b]), nodes) in panes.into_iter().zip(hues).zip(&mut glass) {
        let look = sunken(false, &[STRUCK_WGSL, PANE_WGSL])
            .with_uniform(0, [r, g, b, 1.0])
            .with_uniform(2, sky::MOON.normalize().extend(0.0).to_array())
            .transparent()
            .with_depth_write(false)
            .with_double_sided(true);
        nodes.push(scene.add(unseen(Geometry::custom(mesh), look, "star-panes")));
    }
    Ok(Lattice {
        lamps,
        halos,
        warm,
        glass,
    })
}

/// The inside of the trough from `from` to `to`, a hair above it, for the light that runs over it.
fn threads(rail: &Rail, from: f32, to: f32) -> MeshData {
    const ACROSS: u32 = 14;
    let mut parts = Parts::new();
    // In lengths, each short enough for its share of the patches.
    let pieces = ((to - from) / 12.0).ceil();
    for piece in 0..pieces as u32 {
        parts.sheet(ACROSS, 20, |u, v| {
            let s = from + (to - from) * (piece as f32 + v) / pieces;
            let (_, right, up) = rail.frame(s);
            let a = (u * 2.0 - 1.0) * 1.5;
            let at = rail.position(s) + (right * a.sin() - up * a.cos()) * 0.838;
            (at, [s, smooth(from, from + 5.0, s)])
        });
    }
    parts.mesh()
}

pub fn dress(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    aboard: &Shared<Aboard>,
) -> BuildResult<Option<Animator>> {
    let length = rail.length();
    let (from, to) = (OPEN.0 * length + 0.6, OPEN.1 * length - 0.6);
    let lit = lattice(scene, ctx, rail, (from, to))?;

    // The night over the cloud, and the sea under it.
    let plunge = PLUNGE * length;
    let through = rail.position(plunge);
    let surface = through.y;
    let mut heavens = sky::Heavens::new(scene, ctx, through)?.murky(scene, MURK);
    let under = rail.position(0.70 * length);
    let mut sea = water::add(scene, under.with_y(rail.position(length).y - 14.0), surface);
    let look = sunken(false, &[THREADS_WGSL])
        .additive()
        .with_depth_write(false)
        .with_double_sided(true);
    let light = threads(rail, plunge + 1.0, OPEN.1 * length);
    sea.push(scene.add(unseen(Geometry::custom(light), look, "sea-threads")));
    // Vapour where the trough goes under: one is in it before one is through.
    let round_cloud = puffs::round();
    let mut vapour = Vec::new();
    for (k, (off, aside, high, radius)) in [
        (-2.6, 2.6, 1.5, 2.7),
        (-0.4, -2.9, 1.3, 3.0),
        (1.6, 1.0, 1.7, 3.1),
        (-5.0, -4.6, 0.9, 3.4),
        (4.2, -4.4, 1.6, 4.6),
        (6.4, 2.6, 1.6, 4.8),
    ]
    .into_iter()
    .enumerate()
    {
        let (at, right, up) = round(rail, plunge + off, 0.0);
        let puff = Puff {
            at: at.with_y(surface) + right * aside + up * high,
            radius,
        };
        let mut look = puffs::vapour(&puff, 60 + k as u32);
        // As dim as the hills of the great cloud about it.
        look.uniforms[2][3] = 0.55;
        let mut cloud = unseen(round_cloud.clone(), look, "wisp");
        cloud.transform = Transform::from_translation(puff.at).with_scale(Vec3::splat(radius));
        vapour.push(scene.add(cloud));
    }

    let school = School::new();
    let mut fish = Vec::new();
    let mut stars = Vec::new();
    // Round the trough on either side of the cloud, and further off.
    let over = rail.position(0.30 * length);
    for (k, (at, wide, colours)) in [
        (under, 5.2, SILVER),
        (under - Vec3::Y * 1.5, 8.5, GOLD),
        (under + Vec3::Y * 2.0, 13.0, SILVER),
        (under - Vec3::Y * 4.0, 19.0, BLUE),
    ]
    .into_iter()
    .enumerate()
    {
        let k = k as f32;
        let shoal = Shoal {
            round: [
                at.extend(wide).to_array(),
                [2.4 + 0.5 * k, 2.6, 1.3 + k * 0.8, 3.4 + k],
                [1.6, 0.26 + 0.05 * k, 1.0 + k, 2.4],
            ],
            colours,
        };
        fish.push(school.fish(scene, &shoal));
    }
    for (k, wide) in [6.0, 15.0, 34.0].into_iter().enumerate() {
        let k = k as f32;
        let shoal = Shoal {
            round: [
                (over + Vec3::Y * (1.0 + 2.0 * k)).extend(wide).to_array(),
                [5.5 + 2.0 * k, 2.8, 1.6 + 3.0 * k, 4.0 + 2.0 * k],
                [2.0 + k, 0.3, 4.0 + k, 2.4 + 1.2 * k],
            ],
            colours: SILVER,
        };
        stars.push(school.streaks(scene, &shoal));
    }

    // Somebody in a swimming ring, right ahead where the first bend turns away.
    let bend = rail.position(16.0) + rail.tangent(16.0) * 13.0 + Vec3::new(0.0, 0.1, 1.9);
    let who = Holiday::new(scene, &FLOATER);
    let mut floater = Casual::on_foot(bend, FRAC_PI_2);
    floater.act(Act::ClapHigh);

    // The lamps nearest to the rider light the trough and the iron a little.
    let near = scene.add_point_light(PointLight::new(Vec3::ZERO, 0xffc48a, 2.6, 6.5));
    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    let mut strikes = Strikes::new(aboard.clone());
    let rail = rail.clone();
    let (mut s, mut then) = (0.0, 0.0);
    Ok(Some(Box::new(move |scene: &mut Scene, time: f32| {
        let dt = (time - then).clamp(0.0, 0.1);
        then = time;
        let at = (scene.transform_mut(rider)).map_or(Vec3::ZERO, |t| t.position);
        s = along(&rail, s, at);
        // The eye is a little over the ride; the cloud closes over it.
        let wet = at.y + 0.3 < surface;
        heavens.light(scene, wet);
        // Below it, it closes behind the rider at once, or they would still be in it.
        let dents = if wet {
            0.0
        } else {
            (1.0 - (at.y - surface).max(0.0) / 5.0).clamp(0.0, 1.0)
        };
        heavens.dent(scene, at, 1.1 * dents);
        for node in &sea {
            scene.set_visible(*node, wet);
        }
        for node in &fish {
            scene.set_visible(*node, wet);
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[3] = (at + Vec3::Y * 0.3).extend(0.0).to_array();
            }
        }
        for node in stars.iter().chain(&vapour) {
            scene.set_visible(*node, !wet);
        }
        for node in &vapour {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[1][3] = time;
            }
        }
        if let Some(light) = scene.point_lights_mut().get_mut(near) {
            let there = (from..to).contains(&(s + 2.4));
            let (middle, ..) = round(&rail, (s + 2.4).min(rail.length()), LIFT + 0.9);
            let much = if there { 2.6 } else { 0.0 };
            *light = PointLight::new(middle, 0xffc48a, much, 6.5);
        }

        // What rings; and after three in a row a spiral of light runs on through the glass ahead.
        strikes.step(time, |pull| rod_at(&rail, from, s, pull));
        let answer = std::array::from_fn(|k| {
            let Some(age) = strikes.answered() else {
                return Vec4::ZERO;
            };
            let much = 1.15 * smooth(0.0, 0.5, age) * smooth(5.4, 3.6, age);
            let ahead = (s + 1.0 + 6.5 * age).min(to);
            let (middle, right, up) = round(&rail, ahead, LIFT);
            let a = age * 2.6 + k as f32 / 3.0 * TAU;
            (middle + (right * a.cos() + up * a.sin()) * HOOP).extend(much)
        });
        let glows = strikes.glows(answer);
        let sea = f32::from(u8::from(wet));
        // A swell of light goes through the glass, one colour after the other, no faster than a breath.
        for (k, nodes) in lit.glass.iter().enumerate() {
            let swell = 0.26 * (time * 0.9 + k as f32 * TAU / 3.0).sin();
            for node in nodes {
                if let Some(shader) = scene.shader_mut(*node) {
                    shader.uniforms[1] = [swell, sea, 0.0, 0.0];
                }
                glow(scene, *node, &glows, 0.55);
            }
        }
        if let Some(shader) = scene.shader_mut(lit.halos) {
            shader.uniforms[0][0] = 0.5 - 0.22 * sea;
        }
        for node in lit.lamps.iter().chain([&lit.warm]) {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[1] = [0.10 * (time * 0.7).sin(), sea, 0.0, 0.0];
            }
            glow(scene, *node, &glows, 0.9);
        }

        // Up and down on nothing at all.
        floater.slide(bend + Vec3::Y * 0.22 * (time * 0.8).sin());
        floater.watch(Some(at));
        floater.step(dt, time * 0.5);
        who.draw(scene, |_| (!wet).then_some(floater));
    })))
}
