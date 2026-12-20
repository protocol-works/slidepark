//! The cracked pane in the vault and the sea that comes through it in a thin stream, down into
//! the long pool; and the drops the last of the water throws up out of the grate.

use relic::prelude::*;

use super::skin::NOISE_WGSL;
use super::whirl::GULPS;
use super::{DRAIN, HALL_Z, SPRING, VAULT, WATER_Y, pool_floor, sun_dir};
use crate::interact::kit::Parts;

/// A bay of the vault has three panes of this width.
const PANE: f32 = 0.585;
/// Which pane it is, counted from the far wall, and how far round the arc its middle is.
const WHICH: f32 = 16.5;
const ROUND: f32 = -0.5;
/// How many drops a gulp throws up.
const DROPS: u32 = 780;
/// How many are in the air where the stream lands.
const SPLASH: u32 = 210;

/// Radius of the vault's arc, and the height of its centre.
fn arc() -> (f32, f32) {
    let (half, rise) = VAULT;
    let radius = (half * half + rise * rise) / (2.0 * rise);
    (radius, SPRING + rise - radius)
}

/// The place `round` purlins from the ridge and `z`, `inside` metres below the glass.
fn on_glass(round: f32, z: f32, inside: f32) -> Vec3 {
    let (radius, centre) = arc();
    let a = (VAULT.0 / radius).asin() / 3.0 * round;
    Vec3::new(a.sin(), a.cos(), 0.0) * (radius + 0.035 - inside) + Vec3::new(0.0, centre, z)
}

/// Where the sea comes in.
fn head() -> Vec3 {
    on_glass(ROUND, HALL_Z.0 + WHICH * PANE, 0.02)
}

/// Where it meets the floor of the pool.
pub(super) fn foot() -> Vec3 {
    let at = head();
    at.with_y(pool_floor(at.z))
}

// A pane struck by something: long cracks out of one point, shorter ones across them, shards that
// each catch the light their own way, wet all round, with weed and silt along its lower edge and
// a starfish that has settled on the other side.
const CRACK_WGSL: &str = r#"
fn star(p: vec2<f32>, at: vec2<f32>, size: f32, turn: f32) -> f32 {
    let d = p - at;
    let a = atan2(d.y, d.x) + turn;
    let arm = 0.5 + 0.5 * cos(5.0 * a + 0.35 * sin(a * 2.0));
    return length(d) - size * (0.34 + 0.66 * arm * arm);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let q = in.uv;
    let t = scene.time.x;
    let r = length(q);
    let turn = atan2(q.y, q.x);
    let px = max(length(fwidth(q)), 0.0004);
    let sea = vec3<f32>(0.16, 0.46, 0.46);
    var rgb = vec3<f32>(0.0);
    var a = 0.0;
    // The shards between the cracks.
    const RAYS = 13.0;
    var lines = 0.0;
    var lit = 0.0;
    var below = -10.0;
    for (var i = 0; i < 13; i++) {
        let h = hash(vec2<f32>(f32(i), 3.0));
        let way = 6.2831853 * (f32(i) + 0.95 * h) / RAYS - 3.1415927;
        if (way < turn) { below = f32(i); }
        let dir = vec2<f32>(cos(way), sin(way));
        let along = dot(q, dir);
        let reach = hash(vec2<f32>(f32(i), 9.0));
        let long = 0.07 + 0.70 * reach * reach;
        if (along < 0.0 || along > long) { continue; }
        let bend = 0.030 * (noise(vec2<f32>(along * 9.0, f32(i) * 5.0)) - 0.5) * smoothstep(0.0, 0.12, along)
            + 0.008 * (noise(vec2<f32>(along * 46.0, f32(i) * 7.0)) - 0.5);
        let off = abs(dot(q, vec2<f32>(-dir.y, dir.x)) - bend);
        let wide = mix(0.0020, 0.0004, along / long);
        let seen = 1.0 - smoothstep(wide, wide + px * 1.1, off);
        lines = max(lines, seen * min(1.0, wide / px + 0.22));
        lit = max(lit, (1.0 - smoothstep(0.0, 0.012 + px, off)) * 0.12);
    }
    // Round them, from one long crack to the next.
    for (var k = 0; k < 4; k++) {
        let ring = 0.045 + 0.065 * f32(k) + 0.022 * hash(vec2<f32>(f32(k), below)) + 0.010 * sin(turn * 7.0 + f32(k));
        if (hash(vec2<f32>(below, f32(k) + 20.0)) > 0.35 + 0.13 * f32(k)) {
            let off = abs(r - ring);
            lines = max(lines, (1.0 - smoothstep(0.0012, 0.0012 + px * 1.1, off)) * min(1.0, 0.0014 / px + 0.4));
        }
    }
    let shard = hash(vec2<f32>(below, floor(r / 0.07)));
    let near = exp(-r * 3.2);
    rgb = mix(vec3<f32>(0.02, 0.07, 0.07), vec3<f32>(0.75, 1.15, 1.10), step(0.5, shard));
    a = near * abs(shard - 0.5) * 0.75;
    // Water over the inside of it, on its way to the hole.
    let runs = noise(vec2<f32>(turn * 6.0, r * 9.0 - t * 0.5)) * smoothstep(0.55, 0.05, r);
    rgb = mix(rgb, vec3<f32>(0.65, 1.0, 0.95), runs * 0.4);
    a = max(a, runs * 0.32);
    let bright = vec3<f32>(1.15, 1.55, 1.45);
    rgb = mix(rgb, bright, clamp(lines + lit, 0.0, 1.0));
    a = max(a, clamp(lines * 0.95 + lit, 0.0, 1.0));
    // The hole.
    let hole = 1.0 - smoothstep(0.010, 0.010 + px, r - 0.006 * noise(vec2<f32>(turn * 3.0, 1.0)));
    rgb = mix(rgb, vec3<f32>(1.5, 1.8, 1.7), hole);
    a = max(a, hole);
    // Silt and weed along the lower edge, and lime round the putty.
    let edge = min(min(q.x + 0.80, 0.70 - q.x), min(q.y + 0.272, 0.292 - q.y));
    let low = q.x + 0.80;
    let silt = smoothstep(0.50, 0.72, noise(q * 13.0) * 0.5 + 0.24 * noise(q * 41.0) + 0.62 * exp(-low / 0.13) + 0.34 * exp(-edge / 0.025));
    rgb = mix(rgb, vec3<f32>(0.035, 0.060, 0.030), silt * 0.9);
    a = max(a, silt * 0.82);
    for (var i = 0; i < 7; i++) {
        let root = -0.25 + 0.085 * f32(i) + 0.03 * hash(vec2<f32>(f32(i), 2.0));
        let long = 0.10 + 0.17 * hash(vec2<f32>(f32(i), 6.0));
        let up = low / long;
        if (up > 1.0) { continue; }
        let sway = 0.05 * up * up * sin(t * 0.5 + f32(i) * 1.7) + 0.010 * sin(low * 60.0 + f32(i));
        let frond = 1.0 - smoothstep(0.011, 0.011 + px, abs(q.y - root - sway) + 0.010 * up);
        rgb = mix(rgb, vec3<f32>(0.020, 0.075, 0.030), frond);
        a = max(a, frond * 0.93);
    }
    let s = star(q, vec2<f32>(-0.47, 0.10), 0.105, 0.4);
    let body = 1.0 - smoothstep(-0.002, 0.004 + px, s);
    let spots = 0.75 + 0.45 * noise(q * 170.0);
    rgb = mix(rgb, vec3<f32>(0.62, 0.27, 0.12) * spots * (0.75 + 0.35 * smoothstep(0.0, -0.03, s)), body);
    a = max(a, body);
    for (var i = 0; i < 9; i++) {
        let at = vec2<f32>(0.30 + 0.34 * hash(vec2<f32>(f32(i), 31.0)), 0.20 - 0.17 * hash(vec2<f32>(f32(i), 37.0)));
        let d = length(q - at) / (0.010 + 0.013 * hash(vec2<f32>(f32(i), 41.0)));
        let limpet = 1.0 - smoothstep(0.9, 1.0 + px * 60.0, d);
        rgb = mix(rgb, mix(vec3<f32>(0.62, 0.66, 0.56), vec3<f32>(0.10, 0.13, 0.10), smoothstep(0.5, 0.2, d)), limpet);
        a = max(a, limpet * 0.95);
    }
    return vec4<f32>(rgb, a);
}
"#;

/// The broken pane, as a film just under the glass.
fn pane() -> MeshData {
    let middle = HALL_Z.0 + WHICH * PANE;
    let mut film = Parts::new();
    film.sheet(1, 12, |u, v| {
        let (round, across) = (-0.965 + 0.93 * v, (u - 0.5) * (PANE - 0.02));
        let at = on_glass(round, middle + across, 0.012);
        // Metres from the hole: towards the ridge, and along the vault.
        let (radius, _) = arc();
        let step = (VAULT.0 / radius).asin() / 3.0 * radius;
        (at, [(round - ROUND) * step, across])
    });
    film.mesh()
}

// Falling water: a ribbon turned to the eye. It leaves the hole as one glassy rope, draws thinner as
// it gathers speed, and then comes apart into a dozen strings of drops, each drawn out by its own
// speed as an eye or a camera sees it. Where it lands it throws up drops of its own, which are the
// small cards of the same mesh: `pos.z` is their number, from one. Uniform 0 is its foot and the
// height it comes from.
const STREAM_WGSL: &str = r#"
struct RelicScene {
    view_proj: mat4x4<f32>, view: mat4x4<f32>, proj: mat4x4<f32>,
    camera_pos: vec4<f32>, fog_color: vec4<f32>, fog_params: vec4<f32>, time: vec4<f32>,
};
struct RelicModel { world: mat4x4<f32>, normal_mat: mat4x4<f32>, custom: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> scene: RelicScene;
@group(1) @binding(0) var<uniform> model: RelicModel;
struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec3<f32>,
    @location(1) wide: f32,
    @location(2) card: vec4<f32>,
};
fn axis(y: f32) -> vec2<f32> {
    let fall = model.custom[0].w - y;
    return vec2<f32>(sin(scene.time.x * 0.9 + y * 0.4), cos(scene.time.x * 0.7 + y * 0.5)) * 0.004 * fall;
}
// Half the width that the strings have spread to.
fn spread(fall: f32) -> f32 {
    return 0.004 + 0.074 * smoothstep(0.7, 5.6, fall);
}
@vertex
fn vs_main(@location(0) pos: vec3<f32>) -> VertOut {
    let foot = model.custom[0];
    var out: VertOut;
    if (pos.z > 0.5) {
        let h = vec4<f32>(hash(vec2<f32>(pos.z, 1.0)), hash(vec2<f32>(pos.z, 2.0)), hash(vec2<f32>(pos.z, 3.0)), hash(vec2<f32>(pos.z, 4.0)));
        // Every fifth is a breath of mist.
        let mist = step(fract(pos.z * 0.2), 0.1);
        let up = mix(0.7 + 1.7 * h.x * h.x, 0.5 + 0.3 * h.x, mist);
        let long = mix(up / 4.9, 0.8, mist);
        let turn = scene.time.x / long + h.w;
        let t = fract(turn) * long;
        // Another way every time.
        let around = 6.2831853 * hash(vec2<f32>(pos.z, floor(turn) % 97.0));
        let out_ = mix(0.10 + 0.55 * h.y, 0.22, mist);
        let drop = mix(4.9, 0.3, mist);
        let base = vec3<f32>(foot.x, foot.y, foot.z) + vec3<f32>(axis(foot.y), 0.0).xzy;
        let p = base + vec3<f32>(cos(around) * out_ * t, up * t - drop * t * t + 0.004, sin(around) * out_ * t);
        let now = vec3<f32>(cos(around) * out_, up - 2.0 * drop * t, sin(around) * out_);
        let fast = length(now);
        let way = now / max(fast, 0.01);
        let right = normalize(cross(way, scene.camera_pos.xyz - p) + vec3<f32>(1e-5, 0.0, 0.0));
        let size = mix(0.0030 + 0.0050 * h.z, 0.05 + 0.10 * t / long, mist);
        let at_ = scene.view_proj * vec4<f32>(p, 1.0);
        let least = at_.w * 0.0014;
        let shown = max(size, least);
        out.clip_pos = scene.view_proj * vec4<f32>(p + (right * pos.x + way * pos.y * mix(1.0 + 0.9 * fast, 1.2, mist)) * shown, 1.0);
        let fade = mix(0.9, 0.085 * smoothstep(1.0, 0.3, t / long) * smoothstep(0.0, 0.2, t / long), mist);
        out.card = vec4<f32>(pos.xy, fade * min(1.0, size * size / (least * least)), 1.0);
        return out;
    }
    let y = mix(foot.y, foot.w, pos.y);
    let mid = vec3<f32>(foot.x, y, foot.z) + vec3<f32>(axis(y), 0.0).xzy;
    let eye = scene.camera_pos.xyz - mid;
    let side = normalize(vec3<f32>(eye.z, 0.0, -eye.x) + vec3<f32>(1e-5, 0.0, 0.0));
    // Never thinner than it can be drawn.
    let wide = 1.25 * spread(foot.w - y) + max(0.012, 0.0016 * length(eye));
    out.clip_pos = scene.view_proj * vec4<f32>(mid + side * (pos.x * wide), 1.0);
    out.at = vec3<f32>(pos.x, y, length(eye));
    out.wide = wide;
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    if (in.card.w > 0.5) {
        let a = (1.0 - smoothstep(0.35, 1.0, length(in.card.xy))) * in.card.z;
        let light = smoothstep(0.9, 0.0, length(in.card.xy - vec2<f32>(0.25, 0.30)));
        return vec4<f32>(mix(vec3<f32>(0.42, 0.54, 0.50), vec3<f32>(0.95, 1.05, 0.98), light), a);
    }
    let t = scene.time.x;
    let fall = max(model.custom[0].w - in.at.y, 0.0);
    // What was at `fall` has been under way for this long: the pattern stretches as it speeds up.
    let born = t - sqrt(fall / 4.9 + 0.01);
    let x = in.at.x * in.wide;
    let blur = 0.0011 * in.at.z * 0.6 + 0.0008;
    // The rope, with a twist in it.
    let whole = 1.0 - smoothstep(0.9, 2.3, fall);
    let swell = noise(vec2<f32>(born * 13.0, 1.0));
    let half = mix(0.0100, 0.0052, smoothstep(0.0, 1.0, fall)) * (0.85 + 0.30 * swell);
    let off = x - 0.003 * sin(born * 21.0);
    let rope = (1.0 - smoothstep(half, half + blur, abs(off))) * whole * min(1.0, half / blur + 0.3);
    // Round like a rod of glass: bright down the middle and at one side.
    let k = clamp(off / half, -1.0, 1.0);
    let shine = exp(-pow((k - 0.45) / 0.22, 2.0)) + 0.45 * exp(-pow((k + 0.6) / 0.25, 2.0));
    var rgb = vec3<f32>(0.34, 0.52, 0.49) + vec3<f32>(1.25, 1.35, 1.25) * shine * 0.8;
    var a = rope * (0.45 + 0.5 * shine);
    // The strings.
    let wide = spread(fall);
    let apart = smoothstep(0.5, 3.2, fall);
    for (var i = 0; i < 12; i++) {
        let n = f32(i);
        let h = hash(vec2<f32>(n, 11.0));
        let lane = (n + 0.5) / 6.0 - 1.0;
        let drift = noise(vec2<f32>(born * (2.6 + 2.0 * h), n * 13.0)) * 2.0 - 1.0;
        let mine = wide * (0.62 * lane + 0.62 * drift);
        // It necks, and what is left between the necks are drops: the pieces get shorter and fewer on
        // the way down, each a little aside of the last.
        let beads = born * (80.0 + 110.0 * h);
        let full = noise(vec2<f32>(beads, n * 7.3));
        let torn = smoothstep(0.7, 3.4, fall);
        let there = mix(1.0, smoothstep(0.50 + 0.12 * torn, 0.72 + 0.12 * torn, full), smoothstep(0.5, 1.9, fall));
        let aside = wide * 0.34 * torn * (noise(vec2<f32>(beads * 0.6, n * 3.1 + 60.0)) * 2.0 - 1.0);
        let thick = (0.0016 + 0.0030 * h * full) * mix(0.8, 1.0, smoothstep(0.50, 0.80, full));
        let line = (1.0 - smoothstep(thick, thick + blur, abs(x - mine - aside))) * there * min(1.0, thick / blur + 0.10);
        let lit = vec3<f32>(0.52, 0.66, 0.62) + vec3<f32>(0.75, 0.80, 0.74) * full * h;
        let more = line * apart * mix(0.66, 0.50, smoothstep(2.0, 6.0, fall));
        rgb = mix(rgb, lit, more / max(a + more * (1.0 - a), 0.001));
        a = a + more * (1.0 - a);
    }
    // And what is too fine to be told apart.
    let clouds = 0.35 + 1.3 * noise(vec2<f32>(born * 9.0, 40.0)) * noise(vec2<f32>(born * 23.0, 44.0 + x * 40.0));
    let haze = 0.15 * apart * exp(-2.0 * x * x / (wide * wide)) * clouds;
    rgb = mix(vec3<f32>(0.66, 0.80, 0.76), rgb, a / max(a + haze, 0.001));
    a = a + haze * (1.0 - a);
    return vec4<f32>(rgb, clamp(a, 0.0, 0.95));
}
"#;

// What a gulp throws up: each drop a small round card on its own throw. Uniform 0 is the seconds
// since the sluice was opened; `pos` is the corner of the card and the number of the drop.
const SPRAY_WGSL: &str = r#"
struct RelicScene {
    view_proj: mat4x4<f32>, view: mat4x4<f32>, proj: mat4x4<f32>,
    camera_pos: vec4<f32>, fog_color: vec4<f32>, fog_params: vec4<f32>, time: vec4<f32>,
};
struct RelicModel { world: mat4x4<f32>, normal_mat: mat4x4<f32>, custom: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> scene: RelicScene;
@group(1) @binding(0) var<uniform> model: RelicModel;
struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) fade: f32,
};
@vertex
fn vs_main(@location(0) pos: vec3<f32>) -> VertOut {
    let id = pos.z;
    let h = vec4<f32>(hash(vec2<f32>(id, 1.0)), hash(vec2<f32>(id, 2.0)), hash(vec2<f32>(id, 3.0)), hash(vec2<f32>(id, 4.0)));
    // A list can only be asked for a place worked out here if it is a variable.
    var gulps = GULPS;
    let gulp = gulps[u32(id) % 3u];
    let t = model.custom[0].x - gulp.x - 0.50 * gulp.y * h.w;
    // It comes up between the bars in a dozen jets, each its own way; a tenth of it is only mist.
    let jet = floor(h.x * 13.0);
    let j = vec3<f32>(hash(vec2<f32>(jet, gulp.x)), hash(vec2<f32>(jet, gulp.x + 2.0)), hash(vec2<f32>(jet, gulp.x + 5.0)));
    let mist = step(fract(id * 0.1), 0.05);
    let around = 6.2831853 * (jet + 0.55 * h.y) / 13.0;
    let force = (1.3 + 2.7 * gulp.z) * (0.55 + 0.75 * j.x) * (0.86 + 0.20 * h.z) * mix(1.0, 0.62, mist);
    let wide = (0.08 + 0.62 * j.y * j.y + 0.16 * h.y) * mix(1.0, 0.5, mist);
    let speed = vec3<f32>(cos(around) * wide, force, sin(around) * wide);
    let from_ = DRAIN.xyz + vec3<f32>(cos(around), 0.0, sin(around)) * 0.16 * h.z;
    let p = from_ + speed * t - vec3<f32>(0.0, 4.9 * t * t, 0.0);
    let there = t > 0.0 && p.y > DRAIN.y + 0.015;
    let size = select(0.0, mix(0.0022 + 0.0075 * h.z * h.z * h.y, 0.05 + 0.07 * h.y, mist), there);
    // Drawn out along the way it flies.
    let now = speed - vec3<f32>(0.0, 9.8 * t, 0.0);
    let fast = length(now);
    let up = now / max(fast, 0.01);
    // Drawn no smaller than a pixel, but fainter by as much, and as long as it goes while one looks.
    let at_ = scene.view_proj * vec4<f32>(p, 1.0);
    let least = at_.w * 0.0013;
    let shown = select(0.0, max(size, least), there);
    let right = normalize(cross(up, scene.camera_pos.xyz - p));
    var out: VertOut;
    out.clip_pos = scene.view_proj * vec4<f32>(p + (right * pos.x + up * pos.y * mix(1.0 + (0.002 + 0.006 * h.w) * fast / max(shown, 1e-4), 1.4, mist)) * shown, 1.0);
    out.corner = pos.xy;
    out.fade = mix(0.62 - 0.35 * h.x, 0.12 * smoothstep(0.9, 0.2, t), mist) * min(1.0, size * size / (least * least));
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let d = length(in.corner);
    let a = (1.0 - smoothstep(0.35, 1.0, d)) * in.fade;
    let light = smoothstep(0.9, 0.0, length(in.corner - vec2<f32>(0.25, 0.30)));
    return vec4<f32>(mix(vec3<f32>(0.20, 0.30, 0.27), vec3<f32>(0.62, 0.70, 0.66), light * light), a);
}
"#;

/// The nodes the animation looks after.
#[derive(Clone, Copy)]
pub(super) struct Leak {
    stream: NodeId,
    spray: NodeId,
}

fn spawn(scene: &mut Scene, name: &str, mesh: MeshData, shader: ShaderMaterial) -> NodeId {
    scene.add(
        Mesh::from_shader(Geometry::custom(mesh), shader)
            .with_name(name)
            .with_cast_shadow(false),
    )
}

/// A small card for every drop, with the drop's number where its depth would be.
fn cards(parts: &mut Parts, drops: std::ops::RangeInclusive<u32>) {
    for k in drops {
        parts.sheet(1, 1, |u, v| {
            (Vec3::new(u * 2.0 - 1.0, v * 2.0 - 1.0, k as f32), [u, v])
        });
    }
}

/// Adds the pane and the stream, which are there today, and the spray of the last gulps.
pub(super) fn build(scene: &mut Scene) -> Leak {
    let sun = sun_dir();
    let crack = ShaderMaterial::from_fragment([NOISE_WGSL, CRACK_WGSL].concat())
        .with_uniform(0, [sun.x, sun.y, sun.z, 0.0])
        .with_double_sided(true)
        .transparent();
    spawn(scene, "leak", pane(), crack);

    let (from, to) = (head(), foot());
    let mut ribbon = Parts::new();
    ribbon.sheet(1, 24, |u, v| (Vec3::new(u * 2.0 - 1.0, v, 0.0), [u, v]));
    cards(&mut ribbon, 1..=SPLASH);
    let thread = ShaderMaterial::new([NOISE_WGSL, STREAM_WGSL].concat())
        .with_uniform(0, [to.x, WATER_Y, to.z, from.y])
        .with_double_sided(true)
        .transparent();
    let stream = spawn(scene, "leak", ribbon.mesh(), thread);
    // The shader puts every vertex in its place; the node only says where to look for it.
    if let Some(node) = scene.transform_mut(stream) {
        node.position = to;
        node.scale = Vec3::new(0.5, from.y - to.y, 1.0 / SPLASH as f32);
    }

    let mut drops = Parts::new();
    cards(&mut drops, 0..=DROPS - 1);
    let gulps: Vec<[f32; 4]> = GULPS.iter().map(|g| [g.0, g.1, g.2, 0.0]).collect();
    let facts = [
        super::skin::places("GULPS", &gulps),
        format!(
            "const DRAIN = vec4<f32>({:.4}, {:.4}, {:.4}, 0.0);\n",
            DRAIN.x, DRAIN.y, DRAIN.z
        ),
        SPRAY_WGSL.to_owned(),
    ]
    .concat();
    let thrown = ShaderMaterial::new([NOISE_WGSL, &facts].concat())
        .with_double_sided(true)
        .transparent();
    let spray = spawn(scene, "spray", drops.mesh(), thrown);
    if let Some(node) = scene.transform_mut(spray) {
        node.position = DRAIN + Vec3::new(0.0, 0.6, -0.6);
        node.scale = Vec3::new(1.0, 1.0, 1.2 / DROPS as f32);
    }
    show(scene, spray, false);
    Leak { stream, spray }
}

fn show(scene: &mut Scene, node: NodeId, on: bool) {
    if scene.graph().world_visible(node) != on {
        scene.graph_mut().set_visible(node, on);
    }
}

impl Leak {
    /// Lets the stream reach down to `surface`, and the spray fly `t` seconds after the sluice
    /// was opened.
    pub(super) fn pose(&self, scene: &mut Scene, surface: f32, t: f32) {
        let foot = foot();
        if let Some(shader) = scene.shader_mut(self.stream) {
            shader.uniforms[0][1] = surface.max(foot.y);
        }
        let (first, last) = (GULPS[0].0, GULPS[GULPS.len() - 1]);
        let flies = t > first && t < last.0 + last.1 + 1.2;
        show(scene, self.spray, flies);
        if flies && let Some(shader) = scene.shader_mut(self.spray) {
            shader.uniforms[0][0] = t;
        }
    }
}
