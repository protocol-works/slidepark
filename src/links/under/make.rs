//! What a ride's tube is made of once it is away from the hall: each takes after where it goes or
//! comes from. At the two platforms they are all the hall's yellow; in between the gelcoat gives
//! way at a joint, which one can see coming, to something else that has been bolted on.

pub(super) mod iron;

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, add_copies};
use super::super::rail::Rail;
use super::super::tube::sections;
use super::style;
use crate::assets::{TexKind, register};
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

/// A way to build a tube.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Make {
    /// Gelcoat that has been at the bottom of the sea: bleached, with barnacles and weed on it and
    /// the light of the water coming through.
    Drowned,
    /// Riveted iron plate, whose closed lengths are dark but for the lamps that are in them.
    Iron,
    /// White glaze with a green edge, under panes of milk glass.
    Glazed,
    /// Boards on steel hoops, with the light outside coming in between them.
    Boards,
}

impl Make {
    /// The colour of its hoops and flanges, sRGB, which is how a ride asks for it.
    pub(super) const fn hoops(self) -> u32 {
        match self {
            Self::Drowned => 0x8f9b78,
            Self::Iron => 0x566258,
            Self::Glazed => 0x3f7a68,
            Self::Boards => 0x77746c,
        }
    }

    /// Its set of pictures, and how many metres one covers along and round the tube.
    const fn pictures(self) -> (&'static str, f32, f32) {
        match self {
            Self::Drowned => ("ride_drowned", 2.1, 2.3),
            Self::Iron => ("ride_iron", 2.1, 2.3),
            Self::Glazed => ("ride_glazed", 0.9, 1.0),
            Self::Boards => ("ride_boards", 2.4, 0.89),
        }
    }

    /// The colour of its light, linear, and how far in front of the wall the lamps are.
    const fn lamps(self) -> [f32; 4] {
        match self {
            Self::Drowned => [0.46, 1.02, 0.86, 1.0],
            Self::Iron => [1.62, 1.08, 0.60, 1.0],
            Self::Glazed => [1.05, 1.16, 1.06, 1.0],
            Self::Boards => [1.25, 1.12, 0.86, 1.0],
        }
    }

    /// How many metres into it the rider is when something happens there.
    const fn waits(self) -> f32 {
        match self {
            Self::Drowned => -3.5,
            Self::Iron => 0.0,
            Self::Glazed => 2.0,
            Self::Boards => 2.5,
        }
    }

    /// How deep its relief looks on the outside and in the open trough.
    const fn relief(self) -> f32 {
        match self {
            Self::Drowned => 1.2,
            Self::Iron => 0.9,
            Self::Glazed => 0.9,
            Self::Boards => 1.3,
        }
    }
}

/// The closed tube from inside. `uv` is metres along and turns round from the bottom, as for the
/// gelcoat, whose uniforms 4 to 7 (the section's middle and axes) it keeps.
///
/// Uniforms 12 = the colour of its light; 13 = (pictures per metre along, per turn, what it is made
/// of, where along the ride something starts to happen in it). Textures 0 to 2 = colour, height and
/// roughness.
///
/// Each has its own small event, told by how far the rider has come: something large goes over the
/// drowned one; someone swims along over the glass of the glazed one; someone walks along outside
/// the boards. What is iron has its closed lengths from `iron.rs`.
const MADE_WGSL: &str = r#"
const ROUND: f32 = 6.2831853;
// What a lamp in the crown at `lamp` metres along gives a place on the wall.
fn from_lamp(p: vec3<f32>, n: vec3<f32>, lamp: f32, long: f32, radius: f32) -> f32 {
    // The nearest point of it, which is `long` metres either way.
    let to = vec3<f32>(lamp + clamp(p.x - lamp, -long, long) - p.x, -p.y, radius * 0.93 - p.z);
    let d = dot(to, to) + 0.03;
    return max(dot(n, to) / sqrt(d) * 0.85 + 0.15, 0.0) * clamp(to.z / sqrt(d) + 0.25, 0.0, 1.0) / (0.35 + d);
}
// How far along the ride the rider is: right for what is near, which is all that can be seen.
fn rider() -> f32 {
    return model.custom[6].w + dot(scene.camera_pos.xyz - model.custom[4].xyz, model.custom[5].xyz);
}
fn lit(p: vec3<f32>, n: vec3<f32>, long: f32, radius: f32) -> f32 {
    let near = (floor(p.x / 6.0) + 0.5) * 6.0;
    let next = near + sign(p.x - near) * 6.0;
    return from_lamp(p, n, near, long, radius) + from_lamp(p, n, next, long, radius);
}
// The shadow of a whale, `q` metres ahead of her head and to one side: a blunt head, a body that
// runs out into a thin tail, long fins held out and back, sculling, and the two flukes.
fn whale(q: vec2<f32>, t: f32) -> f32 {
    let p = vec2<f32>(-q.x, abs(q.y));
    let long = clamp(p.x / 15.0, 0.0, 1.0);
    let body = 1.32 * pow(max(sin(3.1416 * pow(long, 0.56)), 0.0), 0.80) + 0.16;
    let scull = 0.35 * sin(t * 1.1 + sign(q.y) * 0.5);
    let fin = limb(p, vec2<f32>(4.5, 0.8), vec2<f32>(7.9 + scull, 3.3 - scull * 0.5), 0.46, 0.20);
    let beat = 0.25 * sin(t * 1.5);
    let fluke = limb(p, vec2<f32>(14.7 + beat, 0.15), vec2<f32>(15.8 + beat, 2.1), 0.42, 0.10);
    let off = min(min(select(p.y - body, 9.0, p.x < -0.2 || p.x > 15.2), fin), fluke);
    return smoothstep(0.17, -0.11, off);
}
// Somebody swimming on their front, seen from under.
fn limb(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, thick: f32, thin: f32) -> f32 {
    let v = b - a;
    let h = clamp(dot(p - a, v) / dot(v, v), 0.0, 1.0);
    return length(p - a - v * h) - mix(thick, thin, h);
}
fn grown(a: f32, b: f32, k: f32) -> f32 {
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}
fn swimmer(q: vec2<f32>, t: f32) -> f32 {
    let p = vec2<f32>(q.x, abs(q.y));
    let beat = 0.5 + 0.5 * sin(t * 2.3);
    let kick = 0.5 + 0.5 * sin(t * 2.3 - 1.9);
    // Shoulders to waist, hips, and a head on a neck.
    var d = limb(p, vec2<f32>(-0.27, 0.095), vec2<f32>(-0.66, 0.040), 0.098, 0.088);
    d = grown(d, limb(p, vec2<f32>(-0.66, 0.040), vec2<f32>(-0.86, 0.070), 0.088, 0.096), 0.06);
    d = grown(d, limb(p, vec2<f32>(0.0, 0.0), vec2<f32>(-0.24, 0.0), 0.050, 0.075), 0.07);
    d = grown(d, length((p - vec2<f32>(0.035, 0.0)) * vec2<f32>(0.80, 1.0)) - 0.090, 0.05);
    let elbow = mix(vec2<f32>(0.08, 0.20), vec2<f32>(-0.30, 0.46), beat);
    let hand = mix(vec2<f32>(0.40, 0.07), vec2<f32>(-0.12, 0.36), beat);
    d = grown(d, limb(p, vec2<f32>(-0.24, 0.17), elbow, 0.060, 0.042), 0.07);
    d = grown(d, limb(p, elbow, hand, 0.042, 0.026), 0.03);
    let palm = normalize(hand - elbow);
    d = grown(d, limb(p, hand, hand + palm * 0.10, 0.034, 0.020), 0.03);
    let knee = mix(vec2<f32>(-1.26, 0.11), vec2<f32>(-1.06, 0.36), kick);
    let foot = mix(vec2<f32>(-1.68, 0.08), vec2<f32>(-1.44, 0.32), kick);
    d = grown(d, limb(p, vec2<f32>(-0.88, 0.090), knee, 0.090, 0.058), 0.07);
    d = grown(d, limb(p, knee, foot, 0.056, 0.032), 0.04);
    let toes = foot + vec2<f32>(-0.17, mix(0.01, 0.07, kick));
    d = grown(d, limb(p, foot, toes, 0.034, 0.018), 0.03);
    return smoothstep(0.045, -0.035, d);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let radius = model.custom[4].w;
    let ax = model.custom[5].xyz;
    let ar = model.custom[6].xyz;
    let au = model.custom[7].xyz;
    let made = i32(model.custom[13].z + 0.5);
    let light = model.custom[12].rgb;
    let inward = -normalize(in.world_normal);
    let climb = normalize(cross(ax, inward));
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    let along = in.uv.x;
    let around = in.uv.y * ROUND * radius;
    let high = (0.5 - abs(in.uv.y)) * ROUND * radius;
    let aside = high * sign(in.uv.y);
    let begins = model.custom[13].w;
    let come = rider() - begins;
    // Round the tube the picture starts again at the bottom; each length of it is a different part.
    let length_of = model.custom[5].w;
    let own = hash22(vec2<f32>(floor(along / length_of), 3.0));
    var uv = vec2<f32>(along * model.custom[13].x + own.x, in.uv.y * model.custom[13].y + floor(own.y * 4.0) * 0.25);
    // Boards end where they like.
    if (made == 3) { uv.x += hash21(vec2<f32>(floor(uv.y * 4.0), 11.0)); }
    // Tiles are laid from the joint on and from the bottom up.
    let from_joint = fract(along / length_of) * length_of;
    if (made == 2) { uv = vec2<f32>(from_joint * model.custom[13].x + floor(own.x * 8.0) / 8.0, in.uv.y * model.custom[13].y + floor(own.y * 9.0) / 9.0); }
    var albedo = textureSample(tex0, tex_sampler, uv).rgb;
    let e = 0.0012;
    let h = textureSample(tex1, tex_sampler, uv).r;
    var slope = vec2<f32>(textureSample(tex1, tex_sampler, uv + vec2<f32>(e, 0.0)).r - h, textureSample(tex1, tex_sampler, uv + vec2<f32>(0.0, e)).r - h);
    var rough = textureSample(tex2, tex_sampler, uv).r;
    let low = smoothstep(0.26, 0.06, abs(in.uv.y) + (noise2(in.uv * vec2<f32>(3.0, 40.0)) - 0.5) * 0.06);
    let pixel = max(fwidth(along), fwidth(around));
    let close = smoothstep(0.012, 0.003, pixel);
    var shine = 0.0;
    var glow = vec3<f32>(0.0);
    var long = 0.0;
    var passed = 1.0;
    slope *= 3.2 * close;

    if (made == 2) {
        // A green border where one length meets the next and a blue line under the rider.
        let tile = vec2<f32>(0.125 / model.custom[13].x, ROUND * radius / (model.custom[13].y * 9.0));
        let course = floor(from_joint / tile.x);
        let green = step(abs(course - 1.0), 0.5);
        let line = step(abs(around), 2.0 * tile.y) * step(2.5, course) * step(from_joint, length_of - 1.5 * tile.x);
        let grey = dot(albedo, vec3<f32>(0.333));
        albedo = mix(albedo, vec3<f32>(0.016, 0.115, 0.066) * (0.4 + 1.2 * grey), green * step(0.30, grey));
        albedo = mix(albedo, vec3<f32>(0.016, 0.060, 0.150) * (0.4 + 1.2 * grey), line * step(0.30, grey));
        let middle = abs((fract(along / length_of) - 0.5) * length_of);
        let o = vec2<f32>(max(middle - length_of * 0.5 + 0.42, 0.0), max(high - 0.30, 0.0));
        let pane = smoothstep(0.075, 0.066, length(o)) * smoothstep(0.011, 0.016, abs(middle - 0.36));
        let frame = smoothstep(0.112, 0.104, length(o)) * (1.0 - pane);
        albedo = mix(albedo * (1.0 - pane), vec3<f32>(0.10, 0.12, 0.11), frame);
        slope *= 1.0 - max(frame, pane);
        // Over the glass there is water, and someone in it, going the same way and a little faster.
        let body = swimmer(vec2<f32>(along - begins - come * 1.03 - 1.3, aside) / 0.82, t);
        let under = net(vec2<f32>(along * 1.7 + t * 0.2, aside * 1.7), t * 0.9);
        glow = light * pane * (1.15 + 1.5 * under) * (1.0 - 0.90 * body) * (0.86 + 0.14 * noise2(vec2<f32>(along, aside) * 90.0));
        long = 2.4;
        shine = 0.75 * (1.0 - frame);
        rough = mix(rough, 0.5, frame);
    } else if (made == 3) {
        // Thirty-six boards round it: between them comes whatever light is outside.
        let wide = 1.0 / (6.0 * 4.0);
        let gap = abs(fract(uv.y * 4.0 + 0.5) - 0.5) / 4.0 * ROUND * radius / model.custom[13].y;
        let opened = 0.0016 + 0.0050 * pow(noise2(vec2<f32>(along * 0.8, floor(uv.y * 4.0 + 0.5) * 3.7)), 2.0);
        let o = (fract(along / 6.0) - 0.5) * 6.0;
        var outside = (0.30 + 1.2 * exp(-o * o * 0.45)) * smoothstep(-0.75, 0.35, dot(-inward, au)) * (0.55 + 0.45 * sin(along * 0.9 + in.uv.y * 9.0));
        let through = smoothstep(opened + pixel, opened * 0.4, gap) * (0.3 + 0.7 * close);
        // Somebody is walking along out there, on the right, just ahead.
        let walker = begins + come * 1.06 + 3.2;
        let stride = 0.20 + 0.16 * abs(sin(come * 1.9));
        let dark = smoothstep(stride + 0.10, stride - 0.06, abs(along - walker)) * step(0.0, in.uv.y) * smoothstep(-0.5, 1.5, come);
        outside *= 1.0 - 0.94 * dark;
        // They carry a lantern, on this side of them, down at their knee.
        let swings = walker + 0.46 + 0.13 * sin(come * 1.9 + 0.6);
        let off = vec2<f32>(along - swings, (in.uv.y * ROUND - 1.22) * radius);
        let lantern = smoothstep(-0.5, 1.5, come) * step(0.0, in.uv.y);
        let warm = vec3<f32>(1.9, 0.86, 0.26) * lantern * (1.9 * exp(-dot(off, off) * 2.2) + 3.0 * exp(-dot(off, off) * 38.0));
        glow = (light * outside + warm) * through * 4.2;
        // It falls on the edge of the board beside the gap too.
        glow += albedo * (light * outside + warm) * exp(-gap / 0.020) * 0.55 + albedo * warm * 0.06;
        albedo *= 0.92;
        shine = 0.05;
        long = 1.4;
    } else {
        // Light through the wall, and the net the water overhead draws with it.
        let o = max(abs((fract(along / 6.0) - 0.5) * 6.0) - 0.55, 0.0);
        let lamp = exp(-o * o * 1.1 - high * high * 1.2);
        let clear = smoothstep(0.10, 0.55, dot(albedo, vec3<f32>(0.333)));
        let q = vec2<f32>(along * 1.15 + t * 0.06, dot(in.world_pos, ar) * 1.2 + high * 0.8 + t * 0.05);
        let threads = net(q, t * 0.75);
        // Something very large goes over, from behind and not much faster than the rider. She is
        // far up, so all of her shadow finds room on the crown.
        let shadow = whale(vec2<f32>(along - begins - come * 1.45 + 1.6, aside) * 2.7, t);
        passed = 1.0 - 0.92 * shadow;
        glow = (albedo * 0.55 + vec3<f32>(0.10, 0.20, 0.15)) * light * clear * (0.14 + 1.25 * lamp + 1.3 * threads * smoothstep(1.9, 0.2, high)) * passed;
        albedo *= 0.85;
        shine = 0.10;
        long = 0.55;
    }

    let n = normalize(inward - ax * slope.x - climb * slope.y);
    let local = vec3<f32>(0.0, dot(inward, ar), dot(inward, au)) * -radius + vec3<f32>(along, 0.0, 0.0);
    let m = vec3<f32>(dot(n, ax), dot(n, ar), dot(n, au));
    let wet = low * 0.85;
    albedo *= mix(1.0, 0.55, wet * step(0.5, f32(made != 2)));
    let strength = select(select(0.62, 0.88, made == 2), 0.42, made == 3);
    var color = albedo * light * (lit(local, m, long, radius) * strength * passed + 0.065);
    // Behind the joints it is dark.
    let x = fract(along / length_of) * length_of;
    color *= 1.0 - 0.45 * exp(-min(x, length_of - x) / 0.06);
    // What the gloss shows: the wall the look lands on, and how bright that is.
    let r = reflect(-to_eye, n);
    let o = local.yz;
    let d = vec2<f32>(dot(r, ar), dot(r, au));
    let far = clamp(-2.0 * dot(o, d) / max(dot(d, d), 0.004), 0.0, 14.0);
    let hit = o + d * far;
    let there = along + dot(r, ax) * far;
    let there_high = acos(clamp(hit.y / radius, -1.0, 1.0)) * radius;
    let off = max(abs((fract(there / 6.0) - 0.5) * 6.0) - long, 0.0);
    let sharp = mix(90.0, 5.0, clamp(mix(rough, 0.12, wet), 0.0, 1.0));
    let lamp = exp(-(off * off + there_high * there_high) * sharp) * sqrt(sharp / 30.0) * passed;
    let facing = max(dot(n, to_eye), 0.0);
    let fresnel = 0.04 + 0.96 * pow(1.0 - facing, 5.0);
    let gloss = max(shine, wet * 0.9) * (1.0 - 0.7 * rough);
    color += light * (lamp * 2.2 + 0.10 * exp(-off * off * 0.4)) * fresnel * gloss * 2.4;
    return vec4<f32>(color + glow, 1.0);
}
"#;

/// A stretch of a ride, as fractions of its length, and what its tube is made of there.
pub(super) type Made = ((f32, f32), Make);

/// Builds the tube of `rail` as `made` says, at the joints next to where it says. `open` is the
/// stretch without a roof, as fractions of the ride.
pub(super) fn relay(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    (part, make): Made,
    open: Option<(f32, f32)>,
) -> BuildResult<()> {
    let length = rail.length();
    let (from, to) = (part.0 * length, part.1 * length);
    let (name, along, round) = make.pictures();
    let mut map = |what: &str, kind| -> BuildResult<TextureId> {
        let file = format!("links/{name}_{what}.jpg");
        Ok(register(scene, &ctx.assets.texture(&file, kind)?))
    };
    let colour = map("albedo", TexKind::Color)?;
    let height = map("height", TexKind::Data)?;
    let rough = map("roughness", TexKind::Data)?;
    let bumps = ctx
        .assets
        .normal_from_height(&format!("links/{name}_height.jpg"), make.relief())?;
    let bumps = register(scene, &bumps);
    let turn = TAU * style().radius;
    let repeats = (turn / round).round().max(1.0);

    // Which meshes are its wall: the lining says how far along it is, the rest by their place.
    let line: Vec<Vec3> = (0..=(rail.length() as u32))
        .map(|s| rail.position(s as f32))
        .collect();
    let on = |p: Vec3| {
        let near = line.iter().enumerate().min_by(|a, b| {
            (*a.1 - p)
                .length_squared()
                .total_cmp(&(*b.1 - p).length_squared())
        });
        near.map_or(0.0, |(i, _)| i as f32)
    };
    // A trough that is not gelcoat has none of its scratches and pits, which are the last thing
    // laid over it: its pictures have their own wear.
    let relaid = open.is_some_and(|(a, b)| (part.0..part.1).contains(&((a + b) * 0.5)));
    let mut linings = Vec::new();
    let mut shells = Vec::new();
    let mut scratches = Vec::new();
    for mesh in scene.meshes() {
        match scene.graph().node(mesh.node).map(|n| n.name.as_str()) {
            Some("tube-lining") => {
                let Some(told) = mesh.shader.as_ref().map(|s| s.uniforms) else {
                    continue;
                };
                if !(from..to).contains(&told[6][3]) {
                    continue;
                }
                if make != Make::Iron && told[3][0] < 0.5 && told[8][3] < 0.5 {
                    linings.push((mesh.node, told));
                }
            }
            Some("tube-section") => {
                let data = mesh.geometry.to_mesh_data();
                let n = data.vertices.len().max(1) as f32;
                let middle = data
                    .vertices
                    .iter()
                    .map(|v| Vec3::from(v.pos))
                    .sum::<Vec3>()
                    / n;
                if (from..to).contains(&on(middle)) {
                    shells.push(mesh.node);
                }
            }
            Some("tube-wear") if relaid => scratches.push(mesh.node),
            _ => {}
        }
    }
    for node in scratches {
        scene.remove_node(node);
    }
    let look = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{MADE_WGSL}"))
        .with_uniform(12, make.lamps())
        .with_uniform(
            13,
            [
                1.0 / along,
                repeats,
                f32::from(make as u8),
                from + make.waits(),
            ],
        )
        .with_texture(0, colour)
        .with_texture(1, height)
        .with_texture(2, rough);
    for (node, told) in linings {
        if let Some(mesh) = scene.mesh_mut(node) {
            let mut own = look.clone();
            own.uniforms[4..8].copy_from_slice(&told[4..8]);
            mesh.shader = Some(own);
        }
    }
    for node in shells {
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.material = mesh
                .material
                .with_albedo_map(colour)
                .with_roughness_map(rough)
                .with_normal_map(bumps)
                .with_normal_scale(1.0)
                .with_uv_scale(1.0 / along, repeats)
                .with_uv_offset(0.0, 0.0);
            mesh.material.color = [1.0; 3];
        }
    }
    if let (Make::Iron, Some(open)) = (make, open) {
        let (bands, heads) = straps(rail, (open.0 * length, open.1 * length));
        let iron = StandardMaterial::new([0.86, 0.80, 0.78], 0.0, 0.8)
            .with_albedo_map(colour)
            .with_roughness_map(rough)
            .with_uv_scale(0.5 / along, repeats)
            .with_uv_offset(0.31, 0.2)
            .with_double_sided(true);
        add_batch(scene, bands, iron, "tube-straps", false);
        let iron = StandardMaterial::new([0.085, 0.102, 0.086], 0.1, 0.5);
        let dome = relic::core::sphere_mesh(0.0165, 5, 10);
        add_copies(scene, dome, heads, iron, "tube-rivets");
    }
    Ok(())
}

/// What holds an iron trough together, which its picture does not have: straps over the joints of
/// the plates, between the hoops and along both sides, with a row of rivets down either edge.
/// Returns the straps without a material, and where the rivets are.
fn straps(rail: &Rail, (from, to): (f32, f32)) -> (Batch, Vec<Mat4>) {
    /// Half the width of a strap across and along the trough, and how thick it is.
    const WIDE: (f32, f32, f32) = (0.088, 0.072, 0.008);
    /// How far apart the rivets are, and how far in from the edge.
    const PITCH: (f32, f32) = (0.105, 0.034);
    /// How far round from the bottom the straps along it are, and where those across it start and
    /// end: clear of the stream and of the lip.
    const AT: (f32, f32, f32) = (1.02, 0.27, 1.53);
    let (count, step) = sections(rail, &style());
    let radius = style().radius;
    let on = |s: f32, phi: f32, high: f32| {
        let (_, right, up) = rail.frame(s);
        let out = -up * phi.cos() + right * phi.sin();
        (rail.position(s) + out * (radius - high), -out)
    };
    let (mut bands, mut heads) = (Batch::new(), Vec::new());
    let mut rivet = |s: f32, phi: f32| {
        let (at, _) = on(s, phi, WIDE.2 - 0.003);
        heads.push(Mat4::from_translation(at));
    };
    // One plate of a band: its two edges and its face, between two places on either side of it.
    let mut plate = |a: [(f32, f32); 2], b: [(f32, f32); 2]| {
        let face = [a[0], a[1], b[1], b[0]].map(|(s, phi)| on(s, phi, WIDE.2));
        let uv = [a[0], a[1], b[1], b[0]].map(|(s, phi)| [s, phi / TAU]);
        bands.quad_n(face.map(|f| f.0), uv, face.map(|f| f.1), face[0].1);
        for (p, q) in [(a[0], b[0]), (a[1], b[1])] {
            let low = [on(p.0, p.1, -0.004), on(q.0, q.1, -0.004)];
            let high = [on(p.0, p.1, WIDE.2), on(q.0, q.1, WIDE.2)];
            let middle = (face[0].0 + face[1].0 + face[2].0 + face[3].0) * 0.25;
            let side = ((high[0].0 + high[1].0) * 0.5 - middle).reject_from_normalized(high[0].1);
            let n = side.normalize_or(Vec3::Y);
            bands.quad_n(
                [low[0].0, low[1].0, high[1].0, high[0].0],
                [p, q, q, p].map(|(s, phi)| [s, phi / TAU]),
                [n; 4],
                n,
            );
        }
    };
    const ARC: u32 = 12;
    for k in 0..count {
        let s = (k as f32 + 0.5) * step;
        if !(from + WIDE.0..to - WIDE.0).contains(&s) {
            continue;
        }
        for side in [-1.0_f32, 1.0] {
            let phi = |j: u32| side * (AT.1 + (AT.2 - AT.1) * j as f32 / ARC as f32);
            for j in 0..ARC {
                let (a, b) = (phi(j), phi(j + 1));
                plate(
                    [(s - WIDE.0, a), (s + WIDE.0, a)],
                    [(s - WIDE.0, b), (s + WIDE.0, b)],
                );
            }
            let rows = ((AT.2 - AT.1) * radius / PITCH.0) as u32;
            for j in 0..rows {
                let phi = side * (AT.1 + (j as f32 + 0.5) * PITCH.0 / radius);
                rivet(s - WIDE.0 + PITCH.1, phi);
                rivet(s + WIDE.0 - PITCH.1, phi);
            }
        }
    }
    let half = WIDE.1 / radius;
    let runs = ((to - from) / 0.5) as u32;
    let long = (to - from) / runs.max(1) as f32;
    for side in [-1.0_f32, 1.0] {
        let edge = [side * AT.0 - half, side * AT.0 + half];
        for j in 0..runs {
            let s = from + long * j as f32;
            plate(edge.map(|phi| (s, phi)), edge.map(|phi| (s + long, phi)));
        }
        for j in 0..((to - from) / PITCH.0) as u32 {
            let s = from + (j as f32 + 0.5) * PITCH.0;
            // Where one lies across there are rivets already.
            let off = (s / step).fract() * step - step * 0.5;
            if off.abs() > WIDE.0 {
                rivet(s, edge[0] + PITCH.1 / radius * 0.8);
                rivet(s, edge[1] - PITCH.1 / radius * 0.8);
            }
        }
    }
    (bands, heads)
}
