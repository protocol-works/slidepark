//! The closed iron lengths: riveted plate in the dark, with lamps that are somewhere. What the
//! light does not reach is black, and every rivet it does reach says where it comes from.
//!
//! There are three of them and each has one thing in it: a lamp that runs ahead under the crown
//! (`trolley.rs`), windows on black water (`ports.rs`), and water that keeps to the ceiling
//! (`crown.rs`).

pub(in crate::links::under) mod crown;
pub(in crate::links::under) mod ports;
pub(in crate::links::under) mod trolley;

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::returns::stretch::{
    RIPPLES_WGSL, Stretch, clear, head, put, unbolt, whereabouts,
};
use super::super::style;
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::links::rail::Rail;
use crate::links::tube::sections;
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

/// As many lamps as one piece of it can be lit by.
const LAMPS: usize = 6;
/// How far a lamp reaches, in metres along the slide.
const REACH: f32 = 4.6;
/// What comes in from the yellow tube.
const YELLOW: [f32; 3] = [0.40, 0.32, 0.060];

/// What all of it is lit by.
///
/// Uniforms: 1 = the colour of the lamps, `w` = how little there is where none of them is; 2 = how
/// many lamps there are in 8 to 13, how much of the plate's picture shows, and two numbers of the
/// length's own; 3 = where it begins and ends along the ride, and how much light comes in there;
/// 4 to 7 = the section's middle and axes, as for the gelcoat; 8 to 13 = lamps, `w` = how bright;
/// 14 = how far along the ride the rider is, which lamp is let into the plate here (less than 0:
/// none), and two more numbers of the length's own.
const LIGHT_WGSL: &str = r#"
const ROUND: f32 = 6.2831853;
fn iron(at: vec3<f32>, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, rough: f32, metal: f32, s: f32) -> vec3<f32> {
    let light = model.custom[1].rgb;
    let many = i32(model.custom[2].x + 0.5);
    let a2 = pow(max(rough, 0.05), 4.0);
    var sum = albedo * model.custom[1].w;
    for (var k = 0; k < many; k++) {
        let lamp = model.custom[8 + k];
        if (lamp.w <= 0.001) { continue; }
        let way = lamp.xyz - at;
        let far = dot(way, way);
        let l = way / sqrt(max(far, 1e-5));
        let nl = max(dot(n, l), 0.0);
        let h = normalize(l + v);
        let nh = max(dot(n, h), 0.0);
        let d = nh * nh * (a2 - 1.0) + 1.0;
        let f = pow(1.0 - max(dot(h, v), 0.0), 5.0);
        let bright = mix(vec3<f32>(0.045 + 0.95 * f), min(albedo * 3.0 + 0.10, vec3<f32>(1.0)), metal);
        let spark = min(a2 / (d * d) * 0.30, 34.0) * sqrt(nl);
        // Straight from the lamp, once round the bore, and the spark of it.
        sum += lamp.w * (albedo * (1.0 - 0.8 * metal) * (nl / (far + 0.10) + 0.10 * exp(-sqrt(far) * 0.60)) + bright * spark / (far + 0.5));
    }
    let edge = 0.04 + 0.8 * pow(1.0 - max(dot(n, v), 0.0), 4.0);
    let e = model.custom[3];
    let far = max(vec2<f32>(s - e.x, e.y - s), vec2<f32>(0.0));
    let day = exp(-far * 1.25);
    let shown = 0.30 * edge * (1.0 - rough) * exp(-far * 0.34);
    return sum * light + vec3<f32>(BEFORE) * (albedo * day.x + shown.x) * e.z + vec3<f32>(AFTER) * (albedo * day.y + shown.y) * e.w;
}
"#;

/// The plates. `uv` is metres along and turns round from the bottom; textures 0 to 2 are the
/// iron's colour, height and roughness, 15 = how often they repeat along and round, and what a
/// kind of length draws in `own` comes over all of it.
const PLATE_WGSL: &str = r#"
// A rivet's dome at `d` metres from its middle: the tilt of it, and whether there is one.
fn rivet(d: vec2<f32>) -> vec3<f32> {
    let q = d / 0.0185;
    let r = length(q);
    return vec3<f32>(q * smoothstep(1.0, 0.75, r) * 0.95, smoothstep(1.12, 0.95, r));
}
struct Plate { albedo: vec3<f32>, slope: vec2<f32>, rough: f32, metal: f32, glow: vec3<f32> };
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let radius = model.custom[4].w;
    let ax = model.custom[5].xyz;
    let length_of = model.custom[5].w;
    let inward = -normalize(in.world_normal);
    let climb = normalize(cross(ax, inward));
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    let pixel = max(fwidth(in.uv.x), fwidth(in.uv.y) * ROUND * radius);
    // Through the stream, and whatever else runs over it, it is seen bent.
    var bent = bend(in.uv, (0.5 - abs(in.uv.y)) * ROUND * radius, pixel);
    let under = smoothstep(0.34, 0.30, abs(in.uv.y) * ROUND * radius);
    if (under > 0.0) { bent += ripples(vec2<f32>(in.uv.x - t * 2.1, in.uv.y * ROUND * radius), t, pixel) * 0.045 * under; }
    let along = in.uv.x + bent.x;
    let around = in.uv.y * ROUND * radius + bent.y;
    let high = 0.5 * ROUND * radius - abs(around);
    let close = smoothstep(0.014, 0.003, pixel);
    let part = floor(along / length_of);
    let own_part = hash22(vec2<f32>(part, 3.0));
    let uv = vec2<f32>(along * model.custom[15].x + own_part.x, around / (ROUND * radius) * model.custom[15].y + floor(own_part.y * 4.0) * 0.25);
    let seen = textureSample(tex0, tex_sampler, uv).rgb;
    let e = 0.0012;
    let h = textureSample(tex1, tex_sampler, uv).r;
    var slope = vec2<f32>(textureSample(tex1, tex_sampler, uv + vec2<f32>(e, 0.0)).r - h, textureSample(tex1, tex_sampler, uv + vec2<f32>(0.0, e)).r - h) * 2.2 * close;

    // Plates half a section long and a fifth of the way round, lapped and riveted.
    let plate = length_of * 0.5;
    let x = (fract(along / plate + 0.5) - 0.5) * plate;
    let quarter = ROUND * radius / 5.0;
    let y = (fract(around / quarter) - 0.5) * quarter;
    let id = vec2<f32>(floor(along / plate + 0.5), floor(around / quarter));
    let tone = hash21(id + 7.0);
    // Old paint, one coat a little greyer than the next, and where it has gone, the rust.
    let grain = dot(seen, vec3<f32>(0.35, 0.45, 0.2)) / 0.085;
    var paint = model.custom[0].rgb * (0.80 + 0.40 * tone) * (0.72 + 0.28 * clamp(grain, 0.3, 2.0));
    let creeps = noise2(vec2<f32>(around * 2.3 + 4.0, along * 2.0)) * 2.1;
    let runs = noise2(vec2<f32>(along * 17.0 + creeps, around * 1.1 + 3.0)) * noise2(vec2<f32>(around * 7.0, along * 2.0));
    let at_joint = max(exp(-max(abs(x) - 0.088, 0.0) / 0.10), exp(-max(abs(y) - 0.072, 0.0) / 0.10));
    let bare = smoothstep(0.006, 0.050, seen.r - seen.g);
    let eaten = clamp(bare * smoothstep(0.42, 0.62, noise2(uv * 3.1 + 5.0) * 0.6 + 0.4 * at_joint) * model.custom[2].y + smoothstep(0.20, 0.42, runs) * at_joint * 0.8, 0.0, 1.0);
    var it = Plate(mix(paint, vec3<f32>(0.115, 0.042, 0.016) * (0.55 + 0.6 * grain), eaten), slope * (0.35 + 0.65 * eaten), mix(0.36 + 0.10 * tone, 0.82, eaten), 0.0, vec3<f32>(0.0));

    let pitch = 0.105;
    let gap = vec2<f32>(fract(around / pitch) - 0.5, fract(along / pitch) - 0.5) * pitch;
    var dome = rivet(vec2<f32>(abs(x) - 0.052, gap.x));
    dome.x *= sign(x);
    let second = rivet(vec2<f32>(gap.y, abs(y) - 0.040));
    if (second.z > dome.z) { dome = vec3<f32>(second.x, second.y * sign(y), second.z); }
    // A strap lies over every joint: a bright edge, a dark line beside it.
    let band = vec2<f32>(abs(x) - 0.088, abs(y) - 0.072);
    it.slope.x -= sign(x) * exp(-pow(band.x / 0.004, 2.0)) * 1.3 * close;
    it.slope.y -= sign(y) * exp(-pow(band.y / 0.004, 2.0)) * 1.3 * close * (1.0 - smoothstep(0.002, -0.002, band.x));
    let beside = max(exp(-max(band.x, 0.0) / 0.012) * step(0.0, band.x) * step(0.0, band.y), exp(-max(band.y, 0.0) / 0.012) * step(0.0, band.y) * step(0.0, band.x));
    it.albedo *= 1.0 - 0.6 * beside;
    // Handled and walked on: the heads are worn to the metal on top.
    it.slope = mix(it.slope, -dome.xy * 1.3, dome.z);
    let worn = dome.z * smoothstep(0.75, 0.2, length(dome.xy)) * (0.4 + 0.6 * hash21(floor(vec2<f32>(around, along) / pitch)));
    it.albedo = mix(it.albedo, vec3<f32>(0.23, 0.215, 0.19), worn * 0.75);
    it.metal = worn * 0.8;
    it.rough = mix(it.rough, 0.27, dome.z);

    // The bottom of it is under the stream, and wet for a hand or two beside that.
    let low = smoothstep(1.15, 0.50, abs(in.uv.y) * ROUND + (noise2(in.uv * vec2<f32>(3.0, 40.0)) - 0.5) * 0.35);
    it.albedo *= 1.0 - 0.45 * low;
    it.rough = mix(it.rough, 0.16, low);

    // The lamp that is let into the crown: thick glass in a brass ring.
    let slot = i32(model.custom[14].y);
    if (slot >= 0) {
        let o = vec2<f32>((fract(along / length_of) - 0.5) * length_of, high);
        let r = length(o);
        let ring = smoothstep(0.188, 0.180, r) * smoothstep(0.122, 0.130, r);
        it.albedo = mix(it.albedo, vec3<f32>(0.36, 0.23, 0.075), ring);
        it.metal = mix(it.metal, 0.85, ring);
        it.rough = mix(it.rough, 0.28, ring);
        it.slope = mix(it.slope, vec2<f32>(o.x, o.y * -sign(in.uv.y)) / max(r, 0.01) * (r - 0.155) * 26.0, ring);
        let glass = smoothstep(0.128, 0.121, r);
        let on = model.custom[8 + slot].w;
        it.glow = model.custom[1].rgb * glass * (0.03 + on * (1.9 + 3.2 * smoothstep(0.085, 0.0, r) + 0.5 * sin(r * 300.0)));
        it.albedo *= 1.0 - glass;
        it.slope = mix(it.slope, vec2<f32>(0.0), glass);
    }
    it = own(it, v, in.uv, pixel);

    let n = normalize(inward - ax * it.slope.x - climb * it.slope.y);
    var color = iron(in.world_pos, n, v, it.albedo, it.rough, it.metal, in.uv.x);
    // Behind the flanges it is dark.
    let from_joint = fract(in.uv.x / length_of) * length_of;
    color *= 1.0 - 0.5 * exp(-min(from_joint, length_of - from_joint) / 0.05);
    return vec4<f32>(color + it.glow, 1.0);
}
"#;

/// A length with nothing more on its plates, and one over which no more water runs.
const PLAIN_WGSL: &str = r#"
fn own(it: Plate, v: vec3<f32>, uv: vec2<f32>, pixel: f32) -> Plate { return it; }
"#;
const STILL_WGSL: &str = r#"
fn bend(uv: vec2<f32>, high: f32, pixel: f32) -> vec2<f32> { return vec2<f32>(0.0); }
"#;

/// What stands on the plates: flanges and their bolts, rails, rims. `uv` = how far along the ride
/// it is, and what it is of: iron, or brass.
const FITTING_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    var n = normalize(in.world_normal);
    if (dot(n, v) < 0.0) { n = -n; }
    let q = in.world_pos;
    let blot = noise2(q.xy * 23.0 + q.z * 9.0) * 0.6 + noise2(q.zy * 71.0 + q.x * 31.0) * 0.4;
    let brass = step(0.5, in.uv.y);
    let rust = smoothstep(0.52, 0.72, blot) * (1.0 - brass);
    var albedo = mix(model.custom[0].rgb * (0.65 + 0.4 * blot), vec3<f32>(0.115, 0.042, 0.016) * (0.35 + 0.9 * noise2(q.xy * 160.0 + q.z * 120.0)), rust);
    albedo = mix(albedo, vec3<f32>(0.36, 0.23, 0.075) * (0.35 + 0.85 * blot), brass);
    let rough = mix(mix(0.33, 0.8, rust), 0.26 + 0.2 * blot, brass);
    return vec4<f32>(iron(in.world_pos, n, v, albedo, rough, 0.8 * brass + 0.25 * (1.0 - brass) * (1.0 - rust), in.uv.x), 1.0);
}
"#;

/// The stream in it: black, until a lamp stands in it. `uv` is metres across and along.
const STREAM_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    let bank = 0.325 + 0.05 * (noise2(vec2<f32>(in.uv.y * 1.9, 5.1)) - 0.5) + 0.02 * (noise2(vec2<f32>(in.uv.y * 9.0, 2.3)) - 0.5);
    let stream = smoothstep(bank, bank - 0.010, abs(in.uv.x));
    let film = smoothstep(0.74, 0.40, abs(in.uv.x) + 0.12 * noise2(vec2<f32>(in.uv.y * 3.0, in.uv.x * 4.0)));
    let pixel = max(fwidth(in.uv.x), fwidth(in.uv.y) * 0.5);
    let tilt = ripples(vec2<f32>(in.uv.y - t * 2.1, in.uv.x), t, pixel).yx * stream;
    // It climbs its banks a little, and the light catches there.
    let lip = smoothstep(0.035, 0.0, bank - abs(in.uv.x)) * sign(in.uv.x) * 0.45 * stream * smoothstep(0.020, 0.004, pixel);
    let up = normalize(in.world_normal);
    let on = normalize(model.custom[5].xyz - up * dot(model.custom[5].xyz, up));
    let n = normalize(up - cross(on, up) * (tilt.x + lip) - on * tilt.y);
    let edge = 0.03 + 0.97 * pow(1.0 - max(dot(n, v), 0.0), 5.0);
    let color = iron(in.world_pos, n, v, vec3<f32>(0.004, 0.006, 0.005), 0.17, 0.0, in.uv.y) * 2.2;
    let cover = clamp(0.40 * stream + 0.15 * film + edge * max(stream, film * 0.4), 0.0, 1.0);
    let bright = max(color.r, max(color.g, color.b));
    let alpha = clamp(max(cover, min(bright, 1.0)) * max(stream, film), 0.0, 1.0);
    return vec4<f32>(color * max(stream, film * 0.5) / max(alpha, 0.02), alpha);
}
"#;

/// One lamp of a length: how far along the ride it is, where, and how bright.
#[derive(Clone, Copy, Debug)]
struct Lamp {
    s: f32,
    at: Vec3,
    bright: f32,
}

/// What one kind of length is like.
struct Make<'a> {
    /// Its paint, linear; how much of the rust in the picture shows on it; the colour of its
    /// lamps, and how bright it is where none of them is.
    paint: [f32; 3],
    rust: f32,
    light: [f32; 4],
    /// The light that comes in at its two ends, from the slide before it and after it.
    ends: [[f32; 3]; 2],
    /// Its lamps, and whether they are let into the crown.
    lamps: Vec<Lamp>,
    let_in: bool,
    /// What it draws on its plates, and what that is told in the last numbers of 2 and of 14.
    own: &'a str,
    told: [f32; 4],
    /// What stands on the plates of the section whose middle is so far along the ride.
    fittings: &'a dyn Fn(&mut Standing<'_>),
}

/// What stands on the plates of one section, while it is put together.
struct Standing<'a> {
    iron: Parts,
    brass: Parts,
    rail: &'a Rail,
    /// From where to where along the ride the section goes.
    from: f32,
    to: f32,
}

/// The place `s` metres along `rail`, `phi` round from the bottom and `r` from the middle, and the
/// ways along and out there.
fn spot(rail: &Rail, s: f32, phi: f32, r: f32) -> (Vec3, Vec3, Vec3) {
    let (along, right, up) = rail.frame(s);
    let out = right * phi.sin() - up * phi.cos();
    (rail.position(s) + out * r, along, out)
}

/// One of its pieces, as the light on it has to be told when that changes: the node, and which
/// lamps are in its uniforms.
struct Piece {
    node: NodeId,
    lamps: [u8; LAMPS],
    many: usize,
}

/// A length that has been laid, for what changes in it.
pub(super) struct Laid {
    pieces: Vec<Piece>,
    lamps: Vec<Lamp>,
}

impl Laid {
    /// Tells every piece of it where the rider is, and where each lamp and how bright, which
    /// `lamp` says of the one of that number.
    fn tell(&self, scene: &mut Scene, rider: f32, lamp: impl Fn(usize, &Lamp) -> (Vec3, f32)) {
        for piece in &self.pieces {
            let Some(shader) = scene
                .mesh_mut(piece.node)
                .and_then(|mesh| mesh.shader.as_mut())
            else {
                continue;
            };
            shader.uniforms[14][0] = rider;
            for (slot, k) in piece.lamps[..piece.many].iter().enumerate() {
                let k = usize::from(*k);
                let (at, bright) = lamp(k, &self.lamps[k]);
                shader.uniforms[8 + slot] = [at.x, at.y, at.z, bright];
            }
        }
    }

    /// Adds something that is lit like the rest, `s` metres along the ride.
    fn add(&mut self, node: NodeId, s: f32) {
        let (lamps, many) = within_reach(&self.lamps, s, s);
        self.pieces.push(Piece { node, lamps, many });
    }
}

/// The lamps that reach anything between `from` and `to` metres along the ride, the nearest first.
fn within_reach(lamps: &[Lamp], from: f32, to: f32) -> ([u8; LAMPS], usize) {
    let off = |k: &u8| (lamps[usize::from(*k)].s - (from + to) * 0.5).abs();
    let mut near: Vec<u8> = (0..lamps.len() as u8)
        .filter(|k| off(k) < REACH + (to - from) * 0.5)
        .collect();
    near.sort_by(|a, b| off(a).total_cmp(&off(b)));
    let mut slots = [0; LAMPS];
    let many = near.len().min(LAMPS);
    slots[..many].copy_from_slice(&near[..many]);
    (slots, many)
}

/// What every shader of it starts with: how it is lit, with the light that comes in at its two ends.
fn common(ends: [[f32; 3]; 2]) -> String {
    let told = |[r, g, b]: [f32; 3]| format!("{r:?}, {g:?}, {b:?}");
    let light = LIGHT_WGSL
        .replace("BEFORE", &told(ends[0]))
        .replace("AFTER", &told(ends[1]));
    format!("{COMMON_WGSL}{RIPPLES_WGSL}{light}")
}

/// Makes the closed sections of `rail` within `part` of its length such a length of iron.
fn lay(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    part: (f32, f32),
    make: Make<'_>,
) -> BuildResult<Laid> {
    let mut map = |what: &str, kind| -> BuildResult<TextureId> {
        let file = format!("links/ride_iron_{what}.jpg");
        Ok(register(scene, &ctx.assets.texture(&file, kind)?))
    };
    let pictures = [
        map("albedo", TexKind::Color)?,
        map("height", TexKind::Data)?,
        map("roughness", TexKind::Data)?,
    ];
    let stretch = Stretch::of(rail, part);
    let (begins, ends) = (stretch.from, stretch.from + stretch.length);
    // The plastic's own hoops and strips, which take the light of lamps that are not here.
    let fittings = ["tube-ribs", "tube-trim", "tube-heads"];
    clear(scene, rail, &stretch, &fittings, |_| false);
    unbolt(scene, rail, &stretch, |_| false);

    let common = common(make.ends);
    let [p, q, r] = make.paint;
    let base = |text: &str| {
        ShaderMaterial::from_fragment(format!("{common}{text}"))
            .with_uniform(0, [p, q, r, 0.0])
            .with_uniform(1, make.light)
            .with_uniform(3, [begins, ends, 1.0, 1.0])
            .with_uniform(15, [1.0 / 2.1, 2.0, 0.0, 0.0])
            .with_double_sided(true)
    };
    let mut laid = Laid {
        pieces: Vec::new(),
        lamps: make.lamps,
    };
    let lamps = laid.lamps.clone();
    let lit = |material: &mut ShaderMaterial, from: f32, to: f32| {
        let (slots, many) = within_reach(&lamps, from, to);
        material.uniforms[2] = [many as f32, make.rust, make.told[0], make.told[1]];
        for (slot, k) in slots[..many].iter().enumerate() {
            let lamp = lamps[usize::from(*k)];
            material.uniforms[8 + slot] = [lamp.at.x, lamp.at.y, lamp.at.z, lamp.bright];
        }
        let middle = (from + to) * 0.5;
        let in_it = slots[..many]
            .iter()
            .position(|k| make.let_in && (lamps[usize::from(*k)].s - middle).abs() < 0.2);
        let slot = in_it.map_or(-1.0, |slot| slot as f32);
        material.uniforms[14] = [0.0, slot, make.told[2], make.told[3]];
        (slots, many)
    };

    // The wall and the stream, piece by piece.
    let plates = base(&format!("{PLATE_WGSL}{}", make.own))
        .with_texture(0, pictures[0])
        .with_texture(1, pictures[1])
        .with_texture(2, pictures[2]);
    let stream = base(STREAM_WGSL).with_depth_write(false).transparent();
    let found: Vec<(NodeId, [[f32; 4]; 4], bool)> = (scene.meshes().iter())
        .filter_map(|mesh| {
            let name = scene.graph().node(mesh.node)?.name.as_str();
            let told = mesh.shader.as_ref()?.uniforms;
            match name {
                "tube-lining" => Some((mesh.node, [told[4], told[5], told[6], told[7]], true)),
                "tube-water" => Some((mesh.node, [[0.0; 4]; 4], false)),
                _ => None,
            }
        })
        .collect();
    let (_, step) = sections(rail, &style());
    for (node, axes, wall) in found {
        // From where to where it goes is in its texture coordinates.
        let Some(data) = scene.mesh_mut(node).map(|m| m.geometry.to_mesh_data()) else {
            continue;
        };
        let along = data.vertices.iter().map(|v| v.uv[usize::from(!wall)]);
        let from = along.clone().fold(f32::MAX, f32::min);
        let to = along.fold(f32::MIN, f32::max);
        let middle = (from + to) * 0.5;
        if !(begins..ends).contains(&middle) {
            continue;
        }
        let mut own = if wall { plates.clone() } else { stream.clone() };
        if wall {
            own.uniforms[4..8].copy_from_slice(&axes);
        } else {
            let a = rail.tangent(middle);
            own.uniforms[5] = [a.x, a.y, a.z, step];
        }
        let (lamps, many) = lit(&mut own, from, to);
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.shader = Some(own);
        }
        laid.pieces.push(Piece { node, lamps, many });
    }

    // What stands on it, section by section: the flange at its start first.
    let metal = base(FITTING_WGSL);
    let count = (stretch.length / step).round() as u32;
    for k in 0..count {
        let from = begins + step * k as f32;
        let mut standing = Standing {
            iron: Parts::new(),
            brass: Parts::new(),
            rail,
            from,
            to: from + step,
        };
        if k > 0 {
            flange(&mut standing);
        }
        (make.fittings)(&mut standing);
        let Standing { iron, brass, .. } = standing;
        let mut all = Parts::new();
        for (parts, of) in [(iron, 0.0), (brass, 1.0)] {
            let mut mesh = parts.mesh();
            for v in &mut mesh.vertices {
                let s = whereabouts(rail, Vec3::from(v.pos)).0;
                v.uv = [s, of];
            }
            all.add(&mesh, Mat4::IDENTITY);
        }
        let mesh = all.mesh();
        if mesh.indices.is_empty() {
            continue;
        }
        let mut own = metal.clone();
        let (lamps, many) = lit(&mut own, from, from + step);
        let node = put(scene, mesh, own, "iron-fittings");
        laid.pieces.push(Piece { node, lamps, many });
    }
    Ok(laid)
}

/// Two angle irons back to back with bolts through them, where a section starts.
fn flange(to: &mut Standing<'_>) {
    const BOLTS: u32 = 26;
    let radius = style().radius;
    let (middle, along, _) = spot(to.rail, to.from, 0.0, 0.0);
    for side in [-1.0_f32, 1.0] {
        let at = middle + along * (side * 0.011);
        to.iron.ring(at, along, radius - 0.020, 0.0095);
    }
    let line: Vec<Vec3> = (0..=56)
        .map(|k| spot(to.rail, to.from, TAU * k as f32 / 56.0, radius - 0.003).0)
        .collect();
    to.iron.strap(&line, along, 0.105, 0.008);
    for k in 0..BOLTS {
        let phi = TAU * (k as f32 + 0.5) / BOLTS as f32;
        // Not under the stream.
        if phi.cos() > 0.9 {
            continue;
        }
        for side in [-1.0_f32, 1.0] {
            let (at, _, out) = spot(to.rail, to.from + side * 0.036, phi, radius - 0.009);
            let turn = Quat::from_rotation_arc(Vec3::Y, -out);
            to.iron.turned(
                &[(0.011, 0.0), (0.011, 0.008), (0.007, 0.011), (0.0, 0.011)],
                6,
                at,
                turn,
            );
        }
    }
}
