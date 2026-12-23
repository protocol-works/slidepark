//! The ride to the Deep Sky, the star tube. Out of Terminus the roof stops, and the trough runs on by
//! itself through the night, in a lattice of iron hoops with a lamp at every joint and lit glass from
//! lamp to lamp: a constellation one can slide through. Then it goes down through the great cloud, and
//! under the cloud is the sea. The same lattice runs on through the water, a shoal winds round it, and
//! what was a shooting star is a fish.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hoop};
use super::super::rail::Rail;
use super::kit::{Metals, RIDER, add_glass, glass, round};
use crate::interact::kit::Parts;
use crate::sea::COMMON_WGSL;
use crate::zone::{Animator, BuildCtx, BuildResult};
use crate::zones::deep_sky::looks::life::shoals::{BLUE, GOLD, SILVER, School, Shoal};
use crate::zones::deep_sky::looks::{sky, unseen, water};

/// Where the trough has no roof, as fractions of the ride.
pub const OPEN: (f32, f32) = (0.215, 0.80);
/// Where the top of the cloud is, as a fraction of the ride: the middle of the steep straight.
const PLUNGE: f32 = 0.505;
/// The hoops: how far they stand off the middle, how far that is over the ride, how far apart they are
/// and how many lamps one has.
const HOOP: f32 = 2.35;
const LIFT: f32 = 0.75;
const APART: f32 = 2.15;
const LAMPS: u32 = 9;
/// How much each hoop is turned on from the last, in lamps.
const LEAN: f32 = 0.5;

/// A pane of coloured glass between three lamps, in a frame of lead. `uv` = how near it is to the first
/// lamp and to the second. Uniform 0 = its colour and how bright it is, 1.x = how much brighter now.
const PANE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let b = vec3<f32>(in.uv, 1.0 - in.uv.x - in.uv.y);
    let edge = min(b.x, min(b.y, b.z));
    let n = normalize(in.world_normal);
    let slant = 1.0 - abs(dot(n, view));
    // Blown, not rolled: streaks and seeds in it.
    let p = in.world_pos;
    let streak = noise2(vec2<f32>(b.x * 5.0 + p.x * 0.4, b.y * 19.0 + p.z * 0.4));
    let seed = smoothstep(0.80, 0.95, noise2(vec2<f32>(b.x, b.y) * 46.0 + p.xz));
    let tint = model.custom[0].rgb;
    let lamps = pow(max(b.x, max(b.y, b.z)), 5.0);
    let light = 0.34 + 0.46 * streak + 0.30 * slant + 0.35 * seed;
    var c = tint * light * model.custom[0].w * (1.0 + model.custom[1].x);
    // The lamps at its corners shine into it.
    c += mix(tint, vec3<f32>(1.0, 0.78, 0.48), 0.6) * lamps * 1.1;
    let lead = smoothstep(0.024, 0.016, edge);
    c = mix(c, vec3<f32>(0.035, 0.035, 0.045), lead);
    let alpha = mix(0.46 + 0.34 * slant + 0.2 * lamps, 1.0, lead) * smoothstep(0.25, 0.9, far);
    return vec4<f32>(c, clamp(alpha, 0.0, 1.0));
}
"#;

/// Lamp `k` of hoop `i`.
fn lamp(rail: &Rail, from: f32, i: u32, k: u32) -> Vec3 {
    let (middle, right, up) = round(rail, from + APART * i as f32, LIFT);
    let a = (k as f32 + LEAN * i as f32) / LAMPS as f32 * TAU;
    middle + (right * a.cos() + up * a.sin()) * HOOP
}

pub fn dress(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
) -> BuildResult<Option<Animator>> {
    let length = rail.length();
    let (from, to) = (OPEN.0 * length + 0.6, OPEN.1 * length - 0.6);
    let hoops = ((to - from) / APART) as u32 + 1;
    let metals = Metals::new(scene, ctx)?;

    // Iron: the hoops, a boss for every lamp, and two rails the trough hangs from.
    let mut iron = Batch::new();
    let mut gilt = Parts::new();
    let mut lamps = Parts::new();
    // Glass in three colours that wind round each other.
    let mut glasses: [Parts; 3] = std::array::from_fn(|_| Parts::new());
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
    for i in 0..hoops {
        let s = from + APART * i as f32;
        let (middle, right, up) = round(rail, s, LIFT);
        let along = rail.tangent(s);
        let radii = (HOOP - 0.035, HOOP + 0.035);
        hoop(
            &mut iron,
            middle,
            along,
            right,
            up,
            radii,
            0.045,
            TAU / 2.0,
            54,
        );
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
            lamps.bead(0.082, at - out * 0.075, Quat::IDENTITY);
            let stands = Quat::from_rotation_arc(Vec3::Y, -out);
            gilt.turned(
                &[
                    (0.0, -0.05),
                    (0.052, -0.05),
                    (0.060, -0.01),
                    (0.040, 0.012),
                    (0.058, 0.030),
                ],
                10,
                at,
                stands,
            );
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
                    glasses[hue as usize].rod(a, b, 0.017, 7);
                    for (end, back) in [(a, way), (b, -way)] {
                        gilt.rod(end - back * 0.05, end + back * 0.045, 0.024, 7);
                    }
                }
            }
        }
    }
    add_batch(scene, iron, metals.iron, "star-hoops", false);
    gilt.spawn(
        scene,
        metals.gilt,
        "star-bosses",
        crate::interact::spec::Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    );
    let lit = add_glass(scene, lamps, glass([1.0, 0.72, 0.38], 1.5), "star-lamps");
    let hues = [[0.05, 0.55, 1.0], [0.50, 0.16, 1.0], [0.06, 0.95, 0.72]];
    let rods = (glasses.into_iter().zip(hues))
        .map(|(parts, hue)| add_glass(scene, parts, glass(hue, 0.85), "star-glass"))
        .collect::<Vec<_>>();

    let panes = (panes.into_iter().zip(hues))
        .map(|(mesh, [r, g, b])| {
            let look = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{PANE_WGSL}"))
                .with_uniform(0, [r, g, b, 1.0])
                .transparent()
                .with_depth_write(false)
                .with_double_sided(true);
            scene.add(unseen(Geometry::custom(mesh), look, "star-panes"))
        })
        .collect::<Vec<_>>();

    // The night over the cloud, and the sea under it.
    let plunge = PLUNGE * length;
    let through = rail.position(plunge);
    let mut heavens = sky::Heavens::new(scene, ctx, through)?;
    let deep = through.with_y(rail.position(length).y - 14.0);
    let sea = water::add(scene, deep, through.y);
    let school = School::new();
    let mut fish = Vec::new();
    let mut stars = Vec::new();
    // Round the trough on either side of the cloud, and further off.
    let under = rail.position(0.68 * length);
    let over = rail.position(0.33 * length);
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

    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    let surface = through.y;
    Ok(Some(Box::new(move |scene: &mut Scene, time: f32| {
        let at = (scene.transform_mut(rider)).map_or(Vec3::ZERO, |t| t.position);
        // The eye is a little over the ride; the cloud closes over it.
        let wet = at.y + 0.3 < surface;
        heavens.light(scene, wet);
        // Below it, it closes behind the rider at once, or they would still be in it.
        let near = if wet {
            0.0
        } else {
            (1.0 - (at.y - surface).max(0.0) / 5.0).clamp(0.0, 1.0)
        };
        heavens.dent(scene, at, 2.6 * near);
        for node in sea.iter().chain(&fish) {
            scene.set_visible(*node, wet);
        }
        for node in &stars {
            scene.set_visible(*node, !wet);
        }
        // A swell of light goes through the glass, one colour after the other, no faster than a breath.
        for (k, node) in rods.iter().chain(&panes).enumerate() {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[1][0] = 0.32 * (time * 0.9 + k as f32 * TAU / 3.0).sin();
            }
        }
        if let Some(shader) = scene.shader_mut(lit) {
            shader.uniforms[1][0] = 0.12 * (time * 0.7).sin();
        }
    })))
}
