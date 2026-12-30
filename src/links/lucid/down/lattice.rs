//! The lattice round the star tube: iron hoops with a lamp at every joint, lit glass from lamp to
//! lamp and coloured panes between them.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::{Vertex, sphere_mesh};
use relic::prelude::*;

use super::super::super::meshkit::{Batch, add_batch, add_copies, hoop};
use super::super::super::rail::Rail;
use super::super::kit::{Metals, add_glasses, glass, round};
use super::super::strike::STRUCK_WGSL;
use crate::interact::kit::Parts;
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::deep_sky::looks::sparks::{self, Spark};
use crate::zones::deep_sky::looks::water::sunken;
use crate::zones::deep_sky::looks::{sky, unseen};

/// The hoops: how far they stand off the middle, how far that is over the ride, how far apart they are
/// and how many lamps one has.
pub const HOOP: f32 = 2.35;
pub const LIFT: f32 = 0.75;
const APART: f32 = 2.15;
const LAMPS: u32 = 9;
/// How much each hoop is turned on from the last, in lamps.
const LEAN: f32 = 0.5;

/// A pane of coloured glass between three lamps, in a frame of lead. `uv` = how near it is to the first
/// lamp and to the second. Uniform 0 = its colour and how bright it is, 1 = (how much brighter now,
/// whether it is in the sea), 2 = the way to the moon, 3 = its colour in the sea.
const PANE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let b = vec3<f32>(in.uv, 1.0 - in.uv.x - in.uv.y);
    let edge = min(b.x, min(b.y, b.z));
    let wet = model.custom[1].y;
    // Blown, not rolled: streaks in it bend a little what it throws back.
    let p = in.world_pos;
    let flat = normalize(in.world_normal);
    let side = normalize(cross(flat, vec3<f32>(0.21, 0.97, 0.11)));
    let on = vec2<f32>(dot(p, side), dot(p, cross(flat, side)));
    let at = vec2<f32>(on.x * 2.6, on.y * 11.0);
    let streak = noise2(at);
    let bent = vec2<f32>(noise2(at + vec2<f32>(0.0, 0.35)) - streak, noise2(at * 0.6 + 7.0) - 0.5);
    let n = normalize(flat + side * bent.x * 0.16 + cross(flat, side) * bent.y * 0.08);
    let slant = 1.0 - abs(dot(flat, view));
    // Seeds: round bubbles of a few millimetres, one here and one there.
    let cell = floor(on / 0.034);
    let roll = hash22(cell);
    let spot = (fract(on / 0.034) - 0.25 - 0.5 * roll) * 0.034;
    let wide = 0.0013 + 0.0024 * fract(roll.x * 7.0 + roll.y * 3.0);
    let seed = step(0.62, fract(roll.x * 13.7 + roll.y)) * smoothstep(wide, wide * 0.55, length(spot)) * smoothstep(5.0, 2.0, far);
    // In the sea, which is green itself, it is of the other colours.
    let tint = mix(model.custom[0].rgb, model.custom[3].rgb, wet);
    let corner = max(b.x, max(b.y, b.z));
    // Thicker, and so darker, towards the lead.
    let thin = smoothstep(0.0, 0.16, edge);
    let light = (0.14 + 0.36 * streak * streak + 0.30 * slant) * (0.42 + 0.58 * thin) + 0.45 * seed;
    let rung = struck(p);
    var c = tint * light * model.custom[0].w * (1.0 + model.custom[1].x + 3.0 * rung);
    c += mix(tint, vec3<f32>(1.0), 0.25) * rung * 0.45;
    // The lamps at its corners shine into it.
    c += mix(tint, vec3<f32>(1.0, 0.78, 0.48), 0.6) * pow(corner, 5.0) * 0.9;
    let r = reflect(-view, n);
    let moon = mix(model.custom[2].xyz, SUN, wet);
    let glint = pow(max(dot(r, moon), 0.0), 160.0) * 1.0 + pow(max(dot(-r, moon), 0.0), 160.0) * 0.5;
    c += mix(vec3<f32>(0.85, 0.92, 1.0), vec3<f32>(0.5, 0.95, 0.85), wet) * glint;
    let lead = smoothstep(0.024, 0.016, edge);
    let bevel = smoothstep(0.016, 0.036, edge) * (1.0 - smoothstep(0.036, 0.072, edge));
    let bright = smoothstep(0.020, 0.008, edge) * pow(max(dot(normalize(flat + side), moon), 0.0), 6.0);
    c += mix(tint, vec3<f32>(1.0, 0.96, 0.90), 0.45) * bevel * (0.22 + 0.35 * slant);
    c = mix(c, vec3<f32>(0.035, 0.035, 0.045) + 0.38 * bright, lead);
    if (wet > 0.5) { c = drowned(c, p); }
    let alpha = mix(0.20 + 0.34 * slant + 0.30 * (1.0 - thin) + 0.25 * clamp(rung, 0.0, 1.0) + 0.3 * seed, 1.0, lead) * smoothstep(0.25, 0.9, far) * (1.0 - veil(far));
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
    return vec4<f32>(c * keep * 0.55 * (1.0 - veil(far)), 1.0);
}
"#;

/// Lamp `k` of hoop `i`.
fn lamp(rail: &Rail, from: f32, i: u32, k: u32) -> Vec3 {
    let (middle, right, up) = round(rail, from + APART * i as f32, LIFT);
    let a = (k as f32 + LEAN * i as f32) / LAMPS as f32 * TAU;
    middle + (right * a.cos() + up * a.sin()) * HOOP
}

/// The rod that is struck by hand number `pull` from `s` metres along the ride: a little ahead, on the
/// one side and then on the other.
pub fn rod_at(rail: &Rail, from: f32, s: f32, pull: u32) -> Vec3 {
    let i = ((s + 2.9 - from) / APART).round().max(0.0);
    let side = if pull.is_multiple_of(2) { 0.06 } else { 0.44 };
    let k = (side * LAMPS as f32 - LEAN * i)
        .round()
        .rem_euclid(LAMPS as f32);
    let (i, k) = (i as u32, k as u32);
    (lamp(rail, from, i, k) + lamp(rail, from, i + 1, k)) * 0.5
}

/// The lattice: what is lit in it.
pub struct Lattice {
    pub lamps: Vec<NodeId>,
    pub halos: NodeId,
    pub warm: NodeId,
    /// The rods and the panes, by colour.
    pub glass: [Vec<NodeId>; 3],
}

pub fn lattice(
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
            // Clear of the lamps and their bosses, while sitting crisply near the brass fittings.
            let at = middle + (at - middle) * 0.935;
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
    let mut bosses = Vec::new();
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
                // How far round it is, in metres, begins at the top.
                let turn = (vertex.uv[0] / (radii.1 + 0.002) - FRAC_PI_2) / TAU;
                vertex.uv = [turn * LAMPS as f32 - LEAN * i as f32, 0.0];
            }
            warm.append(&mesh, Mat4::IDENTITY);
        }
        // The trough leans into its bends, and what it hangs from holds it by its rims, with
        // cast-iron clevis collars at both ends and a gilt turnbuckle sleeve in the middle.
        let trough = rail.position(s);
        let (_, across, over) = rail.frame(s);
        for side in [-1.0, 1.0] {
            let rim = trough + across * (side * 1.04) + over * 0.02;
            let anchor = middle + (right * side * 0.86 - up * 0.51) * HOOP;
            let dir = (anchor - rim).normalize_or(Vec3::X);
            let mid = rim.lerp(anchor, 0.5);
            iron.rod(rim, anchor, 0.028, 8);
            iron.cone(rim - dir * 0.02, rim + dir * 0.09, 0.052, 0.042, 8);
            iron.cone(anchor - dir * 0.09, anchor + dir * 0.02, 0.042, 0.052, 8);
            gilt.rod(mid - dir * 0.11, mid + dir * 0.11, 0.038, 8);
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
            bosses.push(Mat4::from_rotation_translation(stands, at));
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
    add_copies(scene, boss.mesh(), bosses, metals.gilt, "star-bosses");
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
    let drowned = [[1.0, 0.42, 0.06], [0.95, 0.10, 0.52], [0.62, 0.95, 0.10]];
    for (((mesh, [r, g, b]), [x, y, z]), nodes) in
        panes.into_iter().zip(hues).zip(drowned).zip(&mut glass)
    {
        let look = sunken(false, &[STRUCK_WGSL, PANE_WGSL])
            .with_uniform(0, [r, g, b, 1.0])
            .with_uniform(2, sky::MOON.normalize().extend(0.0).to_array())
            .with_uniform(3, [x, y, z, 0.0])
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
