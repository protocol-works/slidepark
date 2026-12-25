//! The beam that is all there is to ride on in the end, and the screen that it falls on, with the shadow of
//! whoever rides in it.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::glam::Mat3;
use relic::prelude::*;

use super::super::super::meshkit::{hash1, smooth};
use super::super::super::rail::Rail;
use super::super::film::{Film, PLACED_WGSL};
use super::Way;
use crate::interact::kit::Parts;
use crate::zones::deep_sky::looks::sparks::quads;
use crate::zones::deep_sky::looks::unseen;

/// Half of the picture on the screen, and how far its middle is over the way's.
pub const HALF: Vec2 = Vec2::new(14.8, 11.1);
pub const OVER: f32 = 0.55;
/// How far behind the last glass all of its light comes from.
const BEHIND: f32 = 3.4;
/// How much of the way the inner skin of the beam goes.
const INNER: f32 = 0.67;
/// How far the cloth hangs in front of the tube behind it, and how far away the rider is when it begins to
/// open, metres.
const FRONT: f32 = 0.3;
pub const OPENS: f32 = 15.0;

/// Somebody who sits and slides, seen from behind.
const SOMEBODY_WGSL: &str = r#"
fn limb(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, ra: f32, rb: f32) -> f32 {
    let ab = b - a;
    let k = clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0);
    return length(p - a - ab * k) - mix(ra, rb, k);
}
fn both(a: f32, b: f32) -> f32 {
    let h = clamp(0.5 + 0.5 * (b - a) / 0.05, 0.0, 1.0);
    return mix(b, a, h) - 0.05 * h * (1.0 - h);
}
// Somebody who sits and slides, seen from behind, metres from the middle of them.
fn somebody(p0: vec2<f32>, up: f32, t: f32) -> f32 {
    let p = vec2<f32>(abs(p0.x), p0.y);
    let side = sign(p0.x);
    var d = length((p - vec2<f32>(0.0, 0.42)) * vec2<f32>(1.0, 0.86)) - 0.105;
    d = both(d, limb(p, vec2<f32>(0.0, 0.30), vec2<f32>(0.0, 0.16), 0.050, 0.075));
    d = both(d, limb(p, vec2<f32>(0.0, 0.12), vec2<f32>(0.0, -0.30), 0.175, 0.165));
    d = both(d, limb(p, vec2<f32>(0.0, 0.13), vec2<f32>(0.15, 0.12), 0.06, 0.062));
    // Their legs lie before them: from behind one sees what they sit on, and the edge of the trough round it.
    d = both(d, limb(p, vec2<f32>(0.0, -0.36), vec2<f32>(0.13, -0.38), 0.135, 0.115));
    let trough = abs(length(p0 - vec2<f32>(0.0, 0.30)) - 0.83) - 0.022;
    d = min(d, max(trough, p0.y - 0.06));
    let sway = 0.10 * sin(t * 2.6 + side * 0.8);
    let elbow = mix(vec2<f32>(0.33, -0.08), vec2<f32>(0.38, 0.30), up);
    let hand = mix(vec2<f32>(0.40, -0.34), vec2<f32>(0.34 + sway, 0.64), up);
    d = both(d, limb(p, vec2<f32>(0.18, 0.11), elbow, 0.056, 0.046));
    d = both(d, limb(p, elbow, hand, 0.046, 0.036));
    return d;
}
"#;

/// The skins of the beam, one in the other: every ray has the colour of the place on the screen that it
/// falls on. `uv` = that place on the picture. Uniform 0 = (seconds, how bright, which picture, how far whoever
/// looks at it is in it: there it is its walls that shine, where one looks along them, and from outside it is
/// thickest in the middle).
const SKIN_WGSL: &str = r#"
// Noise round the beam: it goes over into its own beginning where the angle does.
fn about(p: vec2<f32>, turn: f32) -> f32 {
    let k = smoothstep(3.14159265 * 0.6, 3.14159265, p.y);
    let own = noise2(vec2<f32>(p.x, p.y * turn));
    if (k <= 0.0) { return own; }
    return mix(own, noise2(vec2<f32>(p.x, (p.y - 6.2831853) * turn)), k);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    let along = dot(in.world_pos - LENS_AT, ON);
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let facing = abs(dot(normalize(in.world_normal), view));
    // Rays, each by itself, with the dark between them: they go by the angle about the middle.
    let q = 2.0 * in.uv - 1.0;
    let round = atan2(q.y, q.x);
    let n = about(vec2<f32>(how.x * 0.05 + 40.0, round), 9.0) * 0.65 + about(vec2<f32>(how.x * 0.08 + 90.0, round), 27.0) * 0.35;
    let streak = 0.15 + 1.6 * n * n * n * 2.2;
    let smoke = about(vec2<f32>(along * 0.22 - how.x * 0.35, round), 2.5) * 0.6 + about(vec2<f32>(along * 0.7 - how.x * 0.6 + 7.0, round), 6.0) * 0.4;
    let tint = picture(how.z, in.uv, 5.0);
    let c = (tint * 0.60 + vec3<f32>(0.42, 0.33, 0.24)) * streak * (0.55 + 0.75 * smoke);
    // On the screen itself there is only what is thrown on it, for whoever is in the beam.
    let right = normalize(cross(ON, vec3<f32>(0.0, 1.0, 0.0)));
    let falls = scene.camera_pos.xyz - LENS_AT;
    let hits = falls - view * (THROW - dot(falls, ON)) / min(dot(view, ON), -0.02);
    let on_it = vec2<f32>(dot(hits, right), dot(hits, cross(right, ON)) - SCREEN_OVER) / HALF;
    let beside = mix(1.0, smoothstep(0.96, 1.05, max(abs(on_it.x), abs(on_it.y))), how.w);
    let weight = beside * mix(6.0 * pow(facing, 1.5), pow(1.0 - facing, 2.0), how.w);
    // It is gone before it comes to the cloth: what is on that is white. The inner one is gone long before.
    let ends = THROW * select(1.0, INNER, max(abs(q.x), abs(q.y)) < 0.63);
    let fade = mix(1.0, smoothstep(3.0, 14.0, far), how.w) * exp(-max(along, 0.0) * 0.016) * smoothstep(-0.2, 0.6, along) * smoothstep(ends, ends - 10.0, along);
    return vec4<f32>(c * GAIN * weight * fade * how.y, 1.0);
}
"#;

/// What one lies on in it: its lowest rays, straight from the lens. `uv` = (across, metres along).
const FLOOR_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    let x = in.uv.x;
    // Which ray it is: they part from where all of the light comes from.
    let ray = x * 1.25 / (in.uv.y + BEHIND);
    let n = noise2(vec2<f32>(ray * 64.0 + 20.0, in.uv.y * 0.05 - how.x * 0.11)) * 0.6 + noise2(vec2<f32>(ray * 170.0 + 60.0, in.uv.y * 0.05 - how.x * 0.17)) * 0.4;
    let soft = pow(max(1.0 - x * x, 0.0), 1.5);
    let c = vec3<f32>(1.0, 0.82, 0.60) * (0.14 + 2.6 * n * n * n) * soft;
    let ends = smoothstep(0.0, 3.0, in.uv.y) * smoothstep(THROW, THROW - 8.0, in.uv.y);
    return vec4<f32>(c * how.y * 0.20 * exp(-far * 0.03) * ends, 1.0);
}
"#;

/// Dust in it. A vertex is where a grain is, and its size and place on the picture in the rest.
const DUST_WGSL: &str = r#"
struct Grain {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) tint: vec3<f32>,
};
@vertex
fn vs_main(v: VertIn) -> Grain {
    let t = model.custom[0].x;
    let h = unpacked(v.normal_oct);
    let p = v.pos + vec3<f32>(sin(t * 0.5 + h.x * 9.0), sin(t * 0.4 + h.y * 7.0) - 0.2, cos(t * 0.45 + h.z * 8.0)) * 0.22;
    let away = p - scene.camera_pos.xyz;
    let far = length(away);
    let right = normalize(cross(away, vec3<f32>(0.0, 1.0, 0.0)));
    let over = normalize(cross(right, away));
    let size = (0.010 + 0.016 * fract(h.x * 43.0)) * (1.0 + far * 0.03);
    var out: Grain;
    out.clip_pos = scene.view_proj * vec4<f32>(p + (right * v.uv.x + over * v.uv.y) * size, 1.0);
    out.at = v.uv;
    out.tint = vec3<f32>(1.0, 0.78, 0.50) * (0.5 + 0.5 * sin(t * (0.6 + h.y) + h.z * 20.0)) * smoothstep(0.8, 2.5, far) * exp(-far * 0.03) * model.custom[0].y;
    return out;
}
@fragment
fn fs_main(in: Grain) -> @location(0) vec4<f32> {
    let r = length(in.at);
    return vec4<f32>(in.tint * exp(-r * r * 5.0) * smoothstep(1.0, 0.7, r) * 1.5, 1.0);
}
"#;

/// The screen. Texture 3 is what falls on it. `uv` = metres from its middle. Uniform 0 = (seconds, how bright, which picture, how far the
/// hands of the shadow are up), 1 = (how many times as large as life the shadow is, how soft its edge is, how
/// much of the shadow there is, how large the way out is), 2 = (where the way out is, how far
/// out of focus the picture is, how much of it is only light), 3 = (where whoever works the machine is, how many times as
/// large as life, how much they wave back).
const SCREEN_WGSL: &str = r#"
// A picture `off` its focus, and without the steps of its pixels where one is near.
fn focused(at: vec2<f32>, lod: f32, off: f32) -> vec3<f32> {
    if (off < 0.002) { return textureSampleLevel(tex3, tex_sampler, clamp(at, vec2<f32>(0.002), vec2<f32>(0.998)), lod).rgb; }
    let wide = max(off * 0.085, 0.0);
    var c = vec3<f32>(0.0);
    var all = 0.0;
    for (var k = 0; k < 16; k++) {
        let r = sqrt((f32(k) + 0.5) / 16.0);
        let a = f32(k) * 2.39996;
        let to = vec2<f32>(cos(a), sin(a)) * r;
        let weight = 1.0 - 0.6 * r * r;
        let there = clamp(at + to * vec2<f32>(wide * 0.75, wide), vec2<f32>(0.002), vec2<f32>(0.998));
        c += weight * textureSampleLevel(tex3, tex_sampler, there, max(lod, 5.6 * smoothstep(0.0, 0.5, off))).rgb;
        all += weight;
    }
    return c / all;
}
// Whoever works the machine: a cap and a collar, and nothing between them.
fn keeper(p0: vec2<f32>, t: f32, back: f32) -> f32 {
    let p = vec2<f32>(abs(p0.x), p0.y);
    var d = limb(p, vec2<f32>(0.0, 0.10), vec2<f32>(0.0, -0.60), 0.19, 0.22);
    d = both(d, limb(p, vec2<f32>(0.0, 0.13), vec2<f32>(0.17, 0.11), 0.07, 0.070));
    // One arm on the hip, and one that waves.
    let hand = vec2<f32>(0.42 + mix(0.05, 0.24, back) * sin(t * 3.4), mix(0.54, 0.70, back));
    d = both(d, limb(p0, vec2<f32>(0.20, 0.11), vec2<f32>(0.40, 0.30), 0.062, 0.050));
    d = both(d, limb(p0, vec2<f32>(0.40, 0.30), hand, 0.050, 0.042));
    d = both(d, limb(p0, vec2<f32>(-0.20, 0.10), vec2<f32>(-0.42, -0.14), 0.062, 0.050));
    d = both(d, limb(p0, vec2<f32>(-0.42, -0.14), vec2<f32>(-0.20, -0.32), 0.050, 0.042));
    let cap = p0 - vec2<f32>(0.0, 0.012 * sin(t * 1.7));
    d = min(d, limb(cap, vec2<f32>(-0.11, 0.50), vec2<f32>(0.10, 0.50), 0.045, 0.045));
    d = min(d, limb(cap, vec2<f32>(-0.20, 0.445), vec2<f32>(0.10, 0.455), 0.016, 0.026));
    return d;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let shade = model.custom[1];
    let out_at = model.custom[2].xy;
    let p = vec2<f32>(-in.uv.x, in.uv.y);
    if (length(p - out_at) < shade.w) { discard; }
    let pixel = fwidth(in.uv.x);
    let q = p / HALF;
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    // Within reach of whoever slides through it, it goes past too fast to be seen sharp.
    let past = 0.4 * smoothstep(4.2, 1.8, far) * smoothstep(0.02, 0.3, shade.w);
    // As coarse as its samples lie apart then, or one would see each of them.
    let fine = max(log2(max(pixel * 2048.0 / (2.0 * HALF.x), 1e-4)), log2(max(past * 110.0, 1.0)));
    let seen = focused(vec2<f32>(q.x, -q.y) * 0.5 + 0.5, clamp(fine, 0.0, 9.0), max(model.custom[2].z, past));
    let lamp = 1.12 - 0.32 * dot(q, q);
    // The grain of the film, larger than the threads of the cloth.
    let grain = noise2(p * 46.0 + floor(how.x * 12.0) * 7.3) - 0.5;
    var c = seen * lamp * (1.0 + 0.16 * grain * smoothstep(0.03, 0.008, pixel));
    c = mix(c, vec3<f32>(1.16, 1.02, 0.84) * (0.75 + 0.25 * dot(seen, vec3<f32>(0.33))) * lamp, model.custom[2].w);
    // A shadow has no colour, and it is softer the further whoever throws it is from the screen.
    let d = somebody((p - out_at) / shade.x, how.w, how.x) * shade.x;
    c *= 1.0 - 0.93 * shade.z * smoothstep(shade.y, -shade.y, d);
    // Somebody else leans into the light from behind.
    let other = model.custom[3];
    let e = keeper((p - other.xy) / other.z, how.x, other.w) * other.z;
    c *= 1.0 - 0.88 * smoothstep(0.10, -0.10, e);
    // White cloth with fine holes in it.
    let weave = 0.95 + 0.05 * sin(in.uv.x * 220.0) * sin(in.uv.y * 220.0) * smoothstep(0.010, 0.003, pixel);
    c = c * weave * how.y + vec3<f32>(0.010, 0.007, 0.005);
    let edge = max(abs(q.x), abs(q.y));
    // Black cloth round it, and a thin frame of brass.
    let masked = smoothstep(0.985, 0.992, edge);
    // A collar of brass round the way out.
    let ring = length(p - out_at) - shade.w;
    let turned = 0.5 + 0.5 * dot(normalize(p - out_at + 1e-4), vec2<f32>(0.5, 0.85));
    let collar = vec3<f32>(0.80, 0.50, 0.20) * (0.22 + 0.95 * pow(turned, 3.0)) * (0.55 + 0.45 * sin(clamp(ring / 0.15, 0.0, 1.0) * 3.14159));
    // What is painted on it goes past too fast close by to be as bright there as it is from afar.
    c /= 1.0 + 2.2 * dot(c, vec3<f32>(0.2126, 0.7152, 0.0722)) * smoothstep(6.0, 2.0, far) * smoothstep(0.02, 0.3, shade.w);
    c = mix(c, collar, smoothstep(0.15, 0.14, ring) * smoothstep(0.02, 0.3, shade.w));
    c += vec3<f32>(0.05, 0.03, 0.016) * (1.0 - exp(-far * 0.02));
    c = mix(c, vec3<f32>(0.004, 0.0035, 0.0035), masked);
    let over = max(abs(p.x) - HALF.x, abs(p.y) - HALF.y);
    c = mix(c, vec3<f32>(0.50, 0.30, 0.12) * (0.35 + 0.65 * smoothstep(1.20, 1.08, over)), smoothstep(1.02, 1.05, over));
    return vec4<f32>(c, 1.0);
}
"#;

pub struct Beam {
    /// The skins, what one lies on and the dust.
    light: Vec<NodeId>,
    screen: NodeId,
    /// Where the light comes from and where it falls, in metres along the ride.
    source: f32,
    falls: f32,
}

impl Beam {
    pub fn new(scene: &mut Scene, rail: &Rail, way: &Way, film: &Film, throws: TextureId) -> Self {
        let falls = way.screen;
        let source = way.lens - BEHIND;
        let (a, b) = (rail.position(way.lens), rail.position(falls));
        let on = (b - a).normalize_or(Vec3::X);
        let right = on.cross(Vec3::Y).normalize_or(Vec3::Z);
        let up = right.cross(on);
        let apex = a - on * BEHIND;
        let long = apex.distance(b);
        let middle = b + up * OVER;
        // The place `q` of the picture, from -1 to 1, as far along as `share` of the way there.
        let ray = |q: Vec2, share: f32| {
            apex.lerp(middle + right * (q.x * HALF.x) + up * (q.y * HALF.y), share)
        };
        let first = BEHIND / long;
        let consts = format!(
            "const LENS_AT = vec3<f32>({:.4}, {:.4}, {:.4});\nconst ON = vec3<f32>({:.6}, {:.6}, {:.6});\nconst HALF = vec2<f32>({:.3}, {:.3});\nconst THROW = {:.3};\nconst BEHIND = {BEHIND:.3};\nconst GAIN = 0.34;\nconst SCREEN_OVER = {OVER:.3};\nconst INNER = {INNER:.3};\n",
            a.x,
            a.y,
            a.z,
            on.x,
            on.y,
            on.z,
            HALF.x,
            HALF.y,
            falls - way.lens
        );
        let glow = |own: &str, placed: &str| {
            film.look(&[&consts, placed, own])
                .additive()
                .with_depth_write(false)
                .with_double_sided(true)
        };
        let mut skins = Parts::new();
        for (part, last) in [(0.55, INNER), (1.0, 1.0)] {
            skins.sheet(96, 24, |u, v| {
                let v = v * last;
                // Round like the glass where it begins, and as the picture is where it ends.
                let share = first + (0.985 - first) * v;
                let (s, c) = (u * TAU).sin_cos();
                let round = Vec2::new(c, s);
                let square = round / round.x.abs().max(round.y.abs());
                let q = round.lerp(square, 0.86 * v) * part;
                (ray(q, share), [0.5 + 0.5 * q.x, 0.5 - 0.5 * q.y])
            });
        }
        let mut floor = Parts::new();
        for piece in 0..3 {
            floor.sheet(10, 40, |u, v| {
                let off = (falls - way.lens) * (piece as f32 + v) / 3.0;
                let s = way.lens + off;
                let (_, right, up) = rail.level_frame(s);
                let x = 2.0 * u - 1.0;
                let at = rail.position(s) + right * (x * 1.25) - up * (0.80 - 0.26 * x * x);
                (at, [x, off])
            });
        }
        const GRAINS: usize = 1500;
        let dust = quads(GRAINS, |k, [x, y]| {
            let k = k as u32;
            let share = first + (1.0 - first) * hash1(k, 41);
            let q = Vec2::new(hash1(k, 42), hash1(k, 43)) * 1.9 - 0.95;
            let h = Vec3::new(hash1(k, 44), hash1(k, 45), hash1(k, 46)) - 0.5;
            Vertex::new(
                ray(q, share).to_array(),
                h.normalize_or(Vec3::Y).to_array(),
                [x, y],
            )
        });
        let light = vec![
            scene.add(unseen(
                Geometry::custom(skins.mesh()),
                glow(SKIN_WGSL, PLACED_WGSL),
                "beam",
            )),
            scene.add(unseen(
                Geometry::custom(floor.mesh()),
                glow(FLOOR_WGSL, PLACED_WGSL),
                "beam-floor",
            )),
            scene.add(unseen(
                Geometry::custom(dust),
                glow(DUST_WGSL, ""),
                "beam-dust",
            )),
        ];

        let mut cloth = Parts::new();
        let (wide, high) = (HALF.x + 1.2, HALF.y + 1.2);
        cloth.sheet(1, 1, |u, v| {
            let (x, y) = ((2.0 * u - 1.0) * wide, (2.0 * v - 1.0) * high);
            (Vec3::new(x, y, 0.0), [x, y])
        });
        let look = film
            .look(&[&consts, PLACED_WGSL, SOMEBODY_WGSL, SCREEN_WGSL])
            .with_double_sided(true)
            .with_texture(3, throws)
            .with_uniform(2, [0.0, -OVER, 0.0, 0.0]);
        let screen = scene.add(
            unseen(Geometry::custom(cloth.mesh()), look, "beam-screen")
                .with_position(middle - on * FRONT)
                .with_rotation(Quat::from_mat3(&Mat3::from_cols(-right, up, on))),
        );
        Self {
            light,
            screen,
            source,
            falls,
        }
    }

    /// How many times as large as life the shadow of a rider at `s` is.
    pub fn grown(&self, s: f32) -> f32 {
        let long = self.falls - self.source;
        long / (s + 0.3 - self.source).clamp(0.6, long)
    }

    /// The rider is `s` metres along the ride, with their hands so far `up`, and whoever works the machine waves
    /// `back`.
    pub fn show(&self, scene: &mut Scene, (s, time): (f32, f32), up: f32, back: f32, lit: f32) {
        let grown = self.grown(s);
        let inside = smooth(self.source, self.source + 3.0, s);
        for node in &self.light {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0] = [time, 1.0 + 0.3 * lit, 0.0, inside];
            }
        }
        if let Some(shader) = scene.shader_mut(self.screen) {
            // Out of focus until one is under way, so that there is nothing but light and one's own shadow.
            // From outside one sees what it is, only softly.
            let off = smooth(self.falls - 21.0, self.falls - 37.0, s) * (0.22 + 0.78 * inside);
            // It opens just before one is there: until then it is the shadow that one sees.
            let hole = 0.846 * smooth(self.falls - OPENS, self.falls - 7.0, s);
            shader.uniforms[0] = [time, 1.45 + 0.12 * lit, 0.0, up];
            shader.uniforms[1] = [grown, 0.012 + 0.03 * (grown - 1.0), inside, hole];
            shader.uniforms[2] = [0.0, -OVER, off, 0.5 * off * inside];
            // They come up from below once the picture is sharp, wave, and go again.
            let leans = smooth(self.falls - 27.0, self.falls - 22.0, s)
                * smooth(self.falls - 7.0, self.falls - 11.0, s);
            shader.uniforms[3] = [-8.3, -18.0 + 13.0 * leans, 8.1, back];
        }
    }
}
