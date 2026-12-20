//! The sea where the sky should be: what is behind the skylights and over the pools under the
//! hill. Sunlit water seen from below, all of it worked out in the shader: the bright window of
//! the surface and the swell bending it, shafts of light, shoals of fish going over, and dust
//! hanging in the water.
//!
//! [`overhead`] is a window pane or a dome that shows it. [`ripples`] is the net of light that
//! such water throws on walls and floors, laid over them as a thin additive skin.

#![allow(
    dead_code,
    reason = "a toolkit for the rooms under the hill; not every helper is used by every room"
)]

use relic::prelude::*;

/// Noise and the net of light, shared by both shaders.
pub(crate) const COMMON_WGSL: &str = r#"
fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn hash22(p: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(hash21(p + vec2<f32>(17.3, 5.1)), hash21(p + vec2<f32>(3.7, 41.9)));
}
fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
// The bright threads where the swell gathers the light: the borders of drifting, wobbling cells.
fn cells(p: vec2<f32>, t: f32) -> f32 {
    let i = floor(p);
    let f = fract(p);
    var near = 8.0;
    var next = 8.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let g = vec2<f32>(f32(x), f32(y));
            let h = hash22(i + g);
            let o = 0.5 + 0.42 * sin(t * (0.7 + 0.6 * h.x) + 6.2831 * h);
            let d = length(g + o - f);
            if (d < near) { next = near; near = d; } else if (d < next) { next = d; }
        }
    }
    return next - near;
}
fn net(p: vec2<f32>, t: f32) -> f32 {
    let warp = vec2<f32>(noise2(p * 0.8 + t * 0.13), noise2(p * 0.8 + vec2<f32>(9.2, 1.4) - t * 0.11)) - 0.5;
    let a = cells(p + warp * 1.9 + t * vec2<f32>(0.05, 0.02), t);
    let turned = vec2<f32>(p.x * 0.80 - p.y * 0.60, p.x * 0.60 + p.y * 0.80) * 1.27;
    let b = cells(turned - warp * 1.6 - t * vec2<f32>(0.03, 0.06), t * 1.17 + 3.0);
    // Two swells crossing: light gathers where both do, and spreads thin everywhere else.
    let la = exp(-a * 4.6);
    let lb = exp(-b * 4.6);
    let knot = min(la, lb);
    return 2.3 * knot * knot * knot + 0.55 * la * lb + 0.05 * (la + lb);
}
"#;

/// Shoals of fish, which need [`COMMON_WGSL`].
pub(crate) const SHOAL_WGSL: &str = r#"
// Fish seen from below, as dark shapes: a shoal is a patch of the sea where the cells have a
// fish in them, all nosing much the same way and each wagging in its own time.
// `pixel` is the width of a pixel up there, in metres.
fn shoal(at: vec2<f32>, t: f32, size: f32, way: vec2<f32>, seed: f32, pixel: f32) -> f32 {
    let drift = at - way * t;
    let mass = noise2(drift * 0.10 + seed * 3.7) * 0.72 + noise2(drift * 0.33 + seed * 1.9) * 0.28;
    if (mass < 0.58) { return 0.0; }
    let along = normalize(way);
    let side = vec2<f32>(-along.y, along.x);
    // No two rows start at the same place, and none of them is straight.
    let bend = (vec2<f32>(noise2(drift * 0.6 + 9.0), noise2(drift * 0.6 - 17.0)) - 0.5) * 1.7;
    let q0 = vec2<f32>(dot(drift, along), dot(drift, side)) / size + bend;
    let blur = pixel / size;
    let row = floor(q0.y);
    var dark = 0.0;
    for (var y = -1; y <= 1; y++) {
        let shift = hash22(vec2<f32>(row + f32(y), seed * 5.0)).x * 9.0;
        let q = vec2<f32>(q0.x + shift, q0.y);
        for (var x = -1; x <= 1; x++) {
            let id = vec2<f32>(floor(q.x) + f32(x), row + f32(y));
            let h = hash22(id + seed * 13.0);
            // Fish at the edge of the shoal fade out, so that none of them is cut in two.
            let there = smoothstep(0.0, 0.07, mass - 0.58 - 0.2 * h.x);
            if (there > 0.0) {
                let g = hash22(id * 1.7 + seed + 40.0);
                let roam = 0.16 * vec2<f32>(sin(t * 0.7 + g.x * 6.28), cos(t * 0.9 + g.y * 6.28));
                var d = q - id - 0.5 - (g - 0.5) * 0.85 - roam;
                let turn = (h.y - 0.5) * 0.7 + 0.2 * sin(t * 0.4 + h.x * 6.28);
                d = vec2<f32>(d.x * cos(turn) + d.y * sin(turn), -d.x * sin(turn) + d.y * cos(turn));
                d /= 0.55 + 0.6 * g.y;
                d.y += sin(d.x * 6.0 - t * (8.0 + 3.0 * h.x) + h.y * 6.28) * 0.03 * (0.4 - d.x);
                // A spindle, thickest a third of the way back, and a forked tail.
                let k = clamp((0.42 - d.x) / 0.8, 0.0, 1.0);
                let girth = 0.175 * sqrt(k) * (1.0 - k * k) + 0.012;
                let body = abs(d.y) - girth;
                let tx = -0.28 - d.x;
                let fork = max(max(abs(d.y) - 0.015 - tx * 0.75, (tx - 0.09) * 1.1 - abs(d.y)), max(-tx, tx - 0.22));
                let ends = max(d.x - 0.42, -0.38 - d.x);
                dark = max(dark, there * (1.0 - smoothstep(-0.012 - blur, 0.02 + blur, min(max(body, ends), fork))));
            }
        }
    }
    return dark * smoothstep(0.58, 0.63, mass) / (1.0 + blur * 3.0);
}
"#;

const OVERHEAD_WGSL: &str = r#"
// The height of the surface; `far` metres away its finest ripples are too small to see.
fn swell(p: vec2<f32>, t: f32, far: f32) -> f32 {
    return 0.55 * sin(p.x * 0.31 + p.y * 0.17 + t * 0.62)
        + 0.35 * sin(p.x * -0.22 + p.y * 0.47 - t * 0.81)
        + 1.1 * (noise2(p * 0.42 + t * vec2<f32>(0.13, 0.07)) - 0.5)
        + 0.5 * (noise2(p * 1.15 - t * vec2<f32>(0.21, 0.16)) - 0.5) * (1.0 - smoothstep(22.0, 60.0, far))
        + 0.2 * (noise2(p * 3.1 + t * vec2<f32>(0.35, -0.27)) - 0.5) * (1.0 - smoothstep(12.0, 32.0, far));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let eye = scene.camera_pos.xyz;
    let sun = normalize(model.custom[0].xyz);
    let depth = model.custom[0].w;
    let deep = model.custom[1].rgb;
    let haze = model.custom[2].rgb;
    let day = model.custom[3].rgb;
    let clear = model.custom[1].w;
    let gain = model.custom[3].w;
    let fish = model.custom[2].w;
    // The pane is old glass: it bends the view a little, differently across it.
    let wobble = vec2<f32>(noise2(in.world_pos.xz * 2.3 + in.world_pos.y), noise2(in.world_pos.zx * 2.1 + 7.0)) - 0.5;
    var d = normalize(in.world_pos - eye);
    d = normalize(d + vec3<f32>(wobble.x, 0.0, wobble.y) * model.custom[4].x);
    // Nothing is ever level or below: the sea is always over the visitor.
    d.y = max(d.y, 0.035);
    d = normalize(d);
    let pane = in.world_pos;
    let top = in.world_pos.y * 0.0 + model.custom[4].y + depth;
    let far = (top - pane.y) / d.y;
    let up = pane + d * far;

    // The surface from below: inside the window straight above, the sky; outside it, the deep
    // mirrored. The swell moves the edge about, which is what makes it shimmer.
    let p = up.xz;
    let e = 0.22;
    let s0 = swell(p, t, far);
    let slope = vec2<f32>(swell(p + vec2<f32>(e, 0.0), t, far) - s0, swell(p + vec2<f32>(0.0, e), t, far) - s0) / e;
    let fade = 1.0 / (1.0 + far * 0.012);
    let n = normalize(vec3<f32>(-slope.x * 0.34 * fade, 1.0, -slope.y * 0.34 * fade));
    let cosi = clamp(dot(d, n), 0.0, 1.0);
    let sin2 = 1.33 * 1.33 * (1.0 - cosi * cosi);
    let through = 1.0 - smoothstep(0.86, 1.02, sin2);
    let r = normalize(1.33 * d + (sqrt(max(1.0 - sin2, 0.0)) - 1.33 * cosi) * n);
    let toward = max(dot(r, sun), 0.0);
    let sky = day * (0.95 + 0.35 * r.y) + vec3<f32>(1.0, 0.93, 0.76) * (pow(toward, 900.0) * 90.0 + pow(toward, 60.0) * 3.0 + pow(toward, 8.0) * 0.5);
    let under = deep * (0.75 + 0.9 * net(p * 0.16, t * 0.6));
    var color = mix(under, sky, through);

    // Shoals at three heights, the lowest the largest and clearest.
    var shade = 0.0;
    if (fish > 0.0) {
        let grain = 0.0011 / max(d.y, 0.05);
        let h1 = depth * 0.34 / d.y;
        let h2 = depth * 0.56 / d.y;
        let h3 = depth * 0.80 / d.y;
        let a = shoal((pane + d * h1).xz, t, 0.46, vec2<f32>(0.62, 0.27), 1.0, h1 * grain) * exp(-h1 * clear * 1.3);
        let b = shoal((pane + d * h2).xz + 31.0, t, 0.62, vec2<f32>(-0.45, 0.5), 2.0, h2 * grain) * exp(-h2 * clear * 1.5);
        let c = shoal((pane + d * h3).xz - 57.0, t, 0.5, vec2<f32>(0.3, -0.6), 3.0, h3 * grain) * exp(-h3 * clear * 1.8);
        shade = max(max(a, b * 0.85), c * 0.7) * fish;
    }

    // What the water itself takes and gives on the way up.
    let path = min(far, 160.0);
    let keep = exp(-vec3<f32>(2.1, 0.82, 0.62) * clear * path);
    // Shafts: the net of light on the surface, carried down along the sun.
    var shafts = 0.0;
    let steps = 20;
    // Where between two steps to look: even from pixel to pixel, and another place in each of the
    // frames that temporal anti-aliasing blends, whose rays differ by part of a pixel. A hash, not
    // a plain product: that repeats every few pixels and draws fringes.
    let nudge = hash21(d.xz * 9173.0 + d.y * 3301.0);
    let spot = fract(52.9829189 * fract(dot(in.clip_pos.xy, vec2<f32>(0.06711056, 0.00583715))));
    let jitter = fract(spot + nudge);
    let reach = min(path, 46.0);
    for (var i = 0; i < steps; i++) {
        let s = (f32(i) + jitter) / f32(steps);
        let q = pane + d * (reach * s);
        let climb = (top - q.y) / max(sun.y, 0.2);
        let hit = q.xz + sun.xz * climb;
        // Broad shafts with finer ones inside them.
        let broad = smoothstep(0.5, 0.86, noise2(hit * 0.11 + t * vec2<f32>(0.03, 0.02)));
        let fine = noise2(hit * 0.55 - t * vec2<f32>(0.06, 0.04));
        shafts += broad * (0.5 + 2.4 * fine * fine * fine) * exp(-clear * 1.2 * (reach * s + climb * 0.35));
    }
    shafts = shafts / f32(steps);
    let lobe = 0.75 + 2.2 * pow(max(dot(d, sun), 0.0), 6.0);
    // Light comes down: the water is bright overhead and dark towards the level.
    let veil = (vec3<f32>(1.0) - keep) * mix(deep * 0.55, haze, pow(smoothstep(0.0, 1.0, d.y), 1.25));
    color = color * keep * (1.0 - shade * 0.88) + veil * (1.0 - shade * 0.3)
        + haze * vec3<f32>(1.3, 1.1, 0.9) * shafts * lobe * 0.95 * (1.0 - shade * 0.4);

    // Dust in the first metres of it, catching the light.
    var dust = 0.0;
    for (var k = 0; k < 3; k++) {
        let away = 1.6 + 2.1 * f32(k);
        let at = (pane + d * away) * (2.6 - 0.5 * f32(k)) + vec3<f32>(t * 0.05, -t * 0.03, t * 0.02) + f32(k) * 11.0;
        let g = at.xz + at.y * vec2<f32>(0.7, 0.4);
        let id = floor(g);
        let h = hash22(id + f32(k) * 5.0);
        let dd = length(fract(g) - 0.2 - 0.6 * h);
        dust += smoothstep(0.045, 0.0, dd) * step(0.72, h.x) * (0.4 + 0.6 * sin(t * 0.6 + h.y * 6.28));
    }
    color += haze * max(dust, 0.0) * 0.5;

    // Dirt on the outside of the glass, thick in the corners of a pane.
    let grime = model.custom[4].z;
    let spots = noise2(in.uv * 7.0 + in.world_pos.xz) * noise2(in.uv * 31.0 - in.world_pos.zx);
    color *= 1.0 - grime * (0.25 + 0.75 * smoothstep(0.1, 0.55, spots));
    return vec4<f32>(color * gain, 1.0);
}
"#;

const RIPPLES_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let sun = normalize(model.custom[0].xyz);
    let tint = model.custom[1].rgb;
    let strength = model.custom[1].w;
    let cell = model.custom[0].w;
    // Where the ray that lands here came through the surface.
    let q = in.world_pos.xz - sun.xz / max(sun.y, 0.2) * in.world_pos.y;
    let soft = net(q / cell, t * 0.8);
    let facing = clamp(dot(normalize(in.world_normal), sun) * 0.8 + 0.3, 0.0, 1.0);
    // It comes and goes as the swell passes over.
    let passing = 0.55 + 0.6 * noise2(q * 0.21 + t * vec2<f32>(0.09, 0.05));
    let edge = model.custom[2];
    let fade = smoothstep(edge.x, edge.y, in.world_pos.y);
    let near = 1.0 / (1.0 + pow(length(in.world_pos - scene.camera_pos.xyz) / 24.0, 2.0));
    return vec4<f32>(tint * (soft * facing * passing * strength * fade * near), 1.0);
}
"#;

const SUNKEN_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let sun = normalize(model.custom[0].xyz);
    let deep = model.custom[1].rgb;
    let haze = model.custom[2].rgb;
    let day = model.custom[3].rgb;
    let clear = model.custom[1].w;
    let gain = model.custom[3].w;
    let tint = model.custom[4].rgb;
    let uv = in.uv * model.custom[4].w;
    let relief = model.custom[5].x;
    let thin = model.custom[5].y;
    let shine = model.custom[5].z;
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let d = -to_eye / max(far, 0.01);
    let albedo = textureSample(tex0, tex_sampler, uv).rgb * tint;
    let e = 0.004;
    let h0 = textureSample(tex1, tex_sampler, uv).r;
    let hx = textureSample(tex1, tex_sampler, uv + vec2<f32>(e, 0.0)).r;
    let hy = textureSample(tex1, tex_sampler, uv + vec2<f32>(0.0, e)).r;
    var n = normalize(in.world_normal);
    if (dot(n, d) > 0.0) { n = -n; }
    n = normalize(n - vec3<f32>(hx - h0, 0.0, hy - h0) * relief);
    let down = max(dot(n, sun), 0.0);
    // What falls on the far side of a canopy glows through it.
    let behind = thin * max(-dot(n, sun), 0.0);
    let q = in.world_pos.xz - sun.xz / max(sun.y, 0.2) * in.world_pos.y;
    let bright = 0.5 + 1.0 * net(q / 0.5, t * 0.8);
    let soft = mix(deep * 1.6, haze, 0.5 + 0.5 * n.y) * 0.62;
    var color = albedo * (soft + day * vec3<f32>(1.0, 0.97, 0.86) * (down + behind) * bright);
    let r = reflect(d, n);
    color += day * shine * pow(max(dot(r, sun), 0.0), 60.0);
    let keep = exp(-vec3<f32>(2.1, 0.82, 0.62) * clear * far);
    let veil = mix(deep * 0.55, haze, pow(smoothstep(0.0, 1.0, max(d.y, 0.0)), 1.25));
    return vec4<f32>((color * keep + (vec3<f32>(1.0) - keep) * veil) * gain, 1.0);
}
"#;

/// The sea over a room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sea {
    /// Unit direction towards the sun above the water.
    pub sun: Vec3,
    /// Metres of water from the panes to the surface.
    pub depth: f32,
    /// World height of the panes (or of the rim of the dome).
    pub floor: f32,
    /// Colour of the water where nothing lights it, sRGB.
    pub deep: u32,
    /// Colour of the light scattered in it, sRGB.
    pub haze: u32,
    /// Colour of the daylight above, sRGB.
    pub day: u32,
    /// How fast the water swallows what is in it, per metre: `0.02` is a clear day.
    pub murk: f32,
    /// How bright all of it is.
    pub gain: f32,
    /// How many fish, `0.0..=1.0`.
    pub fish: f32,
    /// How much the panes bend the view, and how dirty they are, `0.0..=1.0`.
    pub glass: (f32, f32),
}

impl Default for Sea {
    /// Fourteen metres of clear green water in the afternoon.
    fn default() -> Self {
        Self {
            sun: Vec3::new(0.32, 0.9, -0.28),
            depth: 14.0,
            floor: 5.0,
            deep: 0x0d3b46,
            haze: 0x4fa6a0,
            day: 0xd8ecec,
            murk: 0.028,
            gain: 1.0,
            fish: 1.0,
            glass: (0.06, 0.35),
        }
    }
}

/// The material of a pane or a dome behind which is `sea`.
pub fn overhead(sea: &Sea) -> ShaderMaterial {
    let sun = sea.sun.normalize_or(Vec3::Y);
    ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{SHOAL_WGSL}{OVERHEAD_WGSL}"))
        .with_uniform(0, [sun.x, sun.y, sun.z, sea.depth])
        .with_uniform_color_hex(1, sea.deep, sea.murk)
        .with_uniform_color_hex(2, sea.haze, sea.fish)
        .with_uniform_color_hex(3, sea.day, sea.gain)
        .with_uniform(4, [sea.glass.0, sea.floor, sea.glass.1, 0.0])
        .with_double_sided(true)
}

/// The moving net of light under `sea`, to lay over a floor or a wall: a copy of its surface a
/// few millimetres proud of it. `cell` is the size of its mesh in metres (0.5 is natural) and it
/// fades in between the world heights `fade.0` and `fade.1`.
pub fn ripples(sea: &Sea, tint: u32, strength: f32, cell: f32, fade: (f32, f32)) -> ShaderMaterial {
    let sun = sea.sun.normalize_or(Vec3::Y);
    ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{RIPPLES_WGSL}"))
        .with_uniform(0, [sun.x, sun.y, sun.z, cell.max(0.05)])
        .with_uniform_color_hex(1, tint, strength)
        .with_uniform(2, [fade.0, fade.1, 0.0, 0.0])
        .additive()
}

/// The bindings and the vertices of a whole shader module, as the engine's own prelude declares
/// them, for what moves its own vertices.
pub(crate) const MODULE_WGSL: &str = r#"
struct RelicScene {
    view_proj: mat4x4<f32>,
    view: mat4x4<f32>,
    proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    fog_color: vec4<f32>,
    fog_params: vec4<f32>,
    time: vec4<f32>,
};
struct RelicModel {
    world: mat4x4<f32>,
    normal_mat: mat4x4<f32>,
    custom: array<vec4<f32>, 16>,
};
@group(0) @binding(0) var<uniform> scene: RelicScene;
@group(1) @binding(0) var<uniform> model: RelicModel;
@group(1) @binding(1) var tex_sampler: sampler;
@group(1) @binding(2) var tex0: texture_2d<f32>;
@group(1) @binding(3) var tex1: texture_2d<f32>;
@group(1) @binding(4) var tex2: texture_2d<f32>;
@group(1) @binding(5) var tex3: texture_2d<f32>;
struct VertIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal_oct: vec2<f32>,
    @location(2) uv: vec2<f32>,
};
struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};
fn unpacked(e: vec2<f32>) -> vec3<f32> {
    var n = vec3<f32>(e.x, e.y, 1.0 - abs(e.x) - abs(e.y));
    let t = max(-n.z, 0.0);
    n.x += select(t, -t, n.x >= 0.0);
    n.y += select(t, -t, n.y >= 0.0);
    return normalize(n);
}
fn shown(at: vec3<f32>, n: vec3<f32>, uv: vec2<f32>) -> VertOut {
    var out: VertOut;
    out.clip_pos = scene.view_proj * vec4<f32>(at, 1.0);
    out.world_pos = at;
    out.world_normal = normalize(n);
    out.uv = uv;
    return out;
}
"#;

/// How the surface of something at the bottom of the sea looks. See [`sunken`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sunken {
    /// Its colour, which tints the texture, sRGB.
    pub tint: u32,
    /// Repeats of the texture per unit of UV.
    pub repeat: f32,
    /// How deep the height map cuts, for surfaces that lie level.
    pub relief: f32,
    /// How much light comes through it from behind: canvas.
    pub thin: f32,
    /// How glossy it is.
    pub shine: f32,
}

/// The material of something standing at the bottom of `sea`: lit from the surface, crossed by
/// its net of light, and lost in the water with distance. It needs no lights in the scene.
/// `maps` are an albedo and a height map.
pub fn sunken(sea: &Sea, maps: (TextureId, TextureId), look: Sunken) -> ShaderMaterial {
    let shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{SUNKEN_WGSL}"));
    under(shader, sea, maps, look)
}

/// [`sunken`] for something that swims: `stroke` declares `fn moved(p: vec3<f32>, t: f32) ->
/// vec3<f32>`, where the point `p` of the mesh is at the time `t`, in the mesh's own space.
pub fn swimming(
    sea: &Sea,
    maps: (TextureId, TextureId),
    look: Sunken,
    stroke: &str,
) -> ShaderMaterial {
    let module = format!("{MODULE_WGSL}{COMMON_WGSL}{stroke}{SWIM_WGSL}{SUNKEN_WGSL}");
    under(ShaderMaterial::new(module), sea, maps, look)
}

/// Turns the normal with the surface by looking where two points beside it go.
const SWIM_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = scene.time.x;
    let n = unpacked(v.normal_oct);
    let across = normalize(cross(n, select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), abs(n.z) > 0.8)));
    let along = cross(n, across);
    let p = moved(v.pos, t);
    let a = moved(v.pos + across * 0.02, t) - p;
    let b = moved(v.pos + along * 0.02, t) - p;
    let turned = cross(a, b);
    let at = (model.world * vec4<f32>(p, 1.0)).xyz;
    return shown(at, (model.normal_mat * vec4<f32>(turned, 0.0)).xyz, v.uv);
}
"#;

fn under(
    shader: ShaderMaterial,
    sea: &Sea,
    maps: (TextureId, TextureId),
    look: Sunken,
) -> ShaderMaterial {
    let sun = sea.sun.normalize_or(Vec3::Y);
    shader
        .with_uniform(0, [sun.x, sun.y, sun.z, sea.depth])
        .with_uniform_color_hex(1, sea.deep, sea.murk)
        .with_uniform_color_hex(2, sea.haze, 0.0)
        .with_uniform_color_hex(3, sea.day, sea.gain)
        .with_uniform_color_hex(4, look.tint, look.repeat)
        .with_uniform(5, [look.relief, look.thin, look.shine, 0.0])
        .with_texture(0, maps.0)
        .with_texture(1, maps.1)
        .with_double_sided(true)
}
