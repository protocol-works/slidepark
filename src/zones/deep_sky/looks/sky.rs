//! The night: stars, a low moon, the great cloud under everything, and the light of both worlds.

use relic::core::{Vertex, sphere_mesh};
use relic::prelude::*;

use super::super::plan::CLOUD;
use super::super::state::Sky;
use super::hers::{COLOUR, HERS_WGSL, Shine};
use super::unseen;
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::zone::{BuildCtx, BuildResult};

/// The way to the moon.
pub const MOON: Vec3 = Vec3::new(0.640, 0.390, -0.662);

/// How much of what is `far` metres away the vapour hides from whoever goes through the top of the cloud:
/// the fog of the scene, as long as one sees no further in it than a few metres.
pub const VEIL_WGSL: &str = r#"
fn veil(far: f32) -> f32 {
    let deep = scene.fog_params.y;
    return smoothstep(30.0, 12.0, deep) * step(0.01, deep) * clamp((far - scene.fog_params.x) / max(deep, 0.01), 0.0, 1.0);
}
fn veiled(color: vec3<f32>, far: f32) -> vec3<f32> { return mix(color, scene.fog_color.rgb, veil(far)); }
"#;

/// The air of the night in any direction, without its stars: the same for the dome and for the cloud, which
/// ends in it. `woken` = how far the night has woken with the whale. Returns its colour, and how much of
/// the Milky Way there is.
const AIR_WGSL: &str = r#"
fn wool(p: vec3<f32>) -> f32 {
    return noise2(p.xy * 2.1 + p.z * vec2<f32>(1.7, 0.9)) * 0.5 + noise2(p.zy * 4.7 + p.x * vec2<f32>(2.9, 1.3)) * 0.3 + noise2(p.xz * 10.3 + p.y * 5.1) * 0.2;
}
fn air_of(dir: vec3<f32>, moon: vec3<f32>, woken: f32) -> vec4<f32> {
    let up = max(dir.y + 0.02, 0.0);
    var c = mix(vec3<f32>(0.0040, 0.0080, 0.0300), vec3<f32>(0.0340, 0.0470, 0.1050), exp(-up * 3.4));
    // What is left of the evening, all round the edge of the cloud.
    let west = dot(normalize(dir.xz + 1e-4), normalize(vec2<f32>(-0.66, 0.75))) * 0.5 + 0.5;
    c += vec3<f32>(0.070, 0.026, 0.040) * exp(-up * 7.5) * (0.25 + 0.9 * west * west);
    // The Milky Way stands up out of the cloud behind her and goes over her back.
    let across = dot(dir, normalize(vec3<f32>(0.80, -0.36, -0.10)));
    let lane = wool(dir * 1.7 + 3.0);
    let milky = exp(-pow((across + (lane - 0.5) * 0.30) / 0.27, 2.0));
    let dark = smoothstep(0.40, 0.60, wool(dir * 2.9 + 8.0)) * exp(-pow(across / 0.12, 2.0));
    let glow = smoothstep(0.28, 0.76, lane) * milky * (1.0 - 0.80 * dark);
    c += mix(vec3<f32>(0.042, 0.046, 0.098), vec3<f32>(0.125, 0.076, 0.115), smoothstep(0.44, 0.80, lane)) * glow * (1.0 + 2.2 * woken);
    // With her light the air over the cloud gets a colour.
    c += vec3<f32>(0.026, 0.019, 0.058) * exp(-up * 2.4) * woken;
    // Round the moon it is full of it, with a subtle silver-blue lunar corona ring.
    let toward = max(dot(dir, moon), 0.0);
    let corona = exp(-pow((acos(min(toward, 1.0)) - 0.078) / 0.026, 2.0)) * 0.055;
    c += vec3<f32>(0.30, 0.33, 0.50) * (pow(toward, 90.0) * 0.32 + pow(toward, 9.0) * 0.12) + vec3<f32>(0.42, 0.48, 0.70) * corona;
    return vec4<f32>(c, milky);
}
// How much of her light the thin vapour round her holds, looking along `dir`; `a` and `b` as in `HERS_WGSL`.
fn her_haze(dir: vec3<f32>, a: vec4<f32>, b: vec4<f32>) -> f32 {
    if (a.w <= 0.0) { return 0.0; }
    let u = b.xyz - a.xyz;
    let r = scene.camera_pos.xyz - a.xyz;
    let on = dot(u, dir);
    let k = clamp((dot(u, r) - on * dot(dir, r)) / max(dot(u, u) - on * on, 0.01), 0.0, 1.0);
    let q = a.xyz + u * k - scene.camera_pos.xyz;
    let off = length(q - dir * max(dot(q, dir), 0.0));
    return a.w * exp(-off / 15.0);
}
"#;

/// Texture 0 = the moon, uniform 0 = the way to it, uniform 1.y = how deep one is
/// in the great cloud, 1.z = how far the night has woken with the whale, 2 and 3 = her light.
const NIGHT_WGSL: &str = r#"
fn stars(dir: vec3<f32>, many: f32, size: f32) -> f32 {
    // Over the sides of a cube, so that they are as large everywhere.
    let a = abs(dir);
    var q = dir.xy / a.z;
    var side = 1.0;
    if (a.x > max(a.y, a.z)) { q = dir.zy / a.x; side = 2.0; } else if (a.y > a.z) { q = dir.xz / a.y; side = 3.0; }
    let p = q * many + side * 71.0;
    let i = floor(p);
    let h = hash22(i + 0.5);
    let r = length(fract(p) - 0.2 - 0.6 * h);
    let bright = hash21(i + 9.7);
    return smoothstep(size * (0.45 + 0.55 * bright), 0.0, r) * pow(bright, 9.0);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let dir = normalize(in.world_pos - scene.camera_pos.xyz);
    let moon = normalize(model.custom[0].xyz);
    let air = air_of(dir, moon, model.custom[1].z);
    let milky = air.a;
    var c = air.rgb + HERS * 0.085 * her_haze(dir, model.custom[2], model.custom[3]);
    let many = stars(dir, 46.0, 0.060) * 3.4 + stars(dir.zxy, 96.0, 0.095) * 1.5 + stars(dir.yzx, 170.0, 0.17) * (0.35 + 1.6 * milky);
    let warm = noise2(dir.xy * 31.0 + dir.z * 17.0);
    c += mix(vec3<f32>(0.70, 0.82, 1.0), vec3<f32>(1.0, 0.84, 0.66), smoothstep(0.55, 0.85, warm)) * many * smoothstep(-0.02, 0.10, dir.y);
    // The moon, a day or two before it is full, in the thin top of the cloud.
    let toward = dot(dir, moon);
    let right = normalize(cross(moon, vec3<f32>(0.0, 1.0, 0.0)));
    let over = cross(right, moon);
    let on = vec2<f32>(dot(dir, right), dot(dir, over)) / 0.034;
    let r2 = dot(on, on);
    let face = textureSampleLevel(tex0, tex_sampler, 0.5 + vec2<f32>(on.x, -on.y) * 0.47, 0.0).rgb;
    if (toward > 0.0) {
        let shade = smoothstep(-0.55, 0.35, on.x * 0.75 + on.y * 0.35 + sqrt(max(1.0 - r2, 0.0)) * 0.9);
        let disc = smoothstep(1.0, 0.95, r2);
        c = mix(c, (0.35 + face * face * 1.5) * vec3<f32>(1.55, 1.48, 1.30) * (0.04 + 0.96 * shade), disc);
        c += vec3<f32>(0.30, 0.33, 0.50) * pow(toward, 900.0) * 0.55 * (1.0 - disc);
    }
    // Whoever is in the cloud sees nothing else.
    c = mix(c, vec3<f32>(0.046, 0.058, 0.118) * (0.75 + 0.5 * wool(dir * 1.3 + scene.time.x * 0.02)), model.custom[1].y);
    return vec4<f32>(veiled(c, 1000.0), 1.0);
}
"#;

/// The top of the cloud: folds that meet in creases and round out between them. Uniform 0 = (its
/// middle, how high it is), 1 = the way to the moon, 2 = (where somebody is in it, how deep, how
/// much of the view it fills), 3 = (a
/// light over it: where, how strong), 4 = (its colour, how fast it falls off), 5 and 6 = lines it is heaped up over, 7 and 8 =
/// how high and how wide, 9 and 10 = the light of the whale, 10.w = how far the night has woken with it.
const CLOUD_WGSL: &str = r#"
// Rounded where they meet: a crease as sharp as a knife is snow, or plaster.
fn fold(p: vec2<f32>) -> f32 {
    let x = noise2(p) * 2.0 - 1.0;
    return sqrt(x * x + 0.030) - 0.12;
}
fn slanted(p: vec2<f32>) -> vec2<f32> { return vec2<f32>(p.x * 0.80 - p.y * 0.60, p.x * 0.60 + p.y * 0.80); }
// Billows of three sizes, larger further out; but level where it ends, or its rim is a row of hills.
fn swells(p: vec2<f32>) -> f32 {
    let far = length(p - model.custom[0].xz);
    return smoothstep(50.0, 260.0, far) * smoothstep(545.0, 380.0, far);
}
fn billows(p: vec2<f32>, fine: f32) -> f32 {
    let t = scene.time.x * 0.012;
    let out = swells(p);
    let warp = p + 3.4 * vec2<f32>(noise2(p / 11.0 + t), noise2(p / 11.0 + 9.0 - t));
    let q = slanted(warp);
    var h = (1.0 + 1.6 * out) * 2.3 * fold(warp / 21.0 + t) + 1.30 * fold(q / 8.1 - t * 1.7) + 9.0 * out * fold(p / 83.0 + 4.0);
    h += (0.46 * fold(slanted(q) / 3.1 + t * 3.0) + 0.17 * noise2(q / 1.05 + 5.0 - t * 6.0) * fine + 0.07 * noise2(slanted(warp) / 0.42 + t * 9.0) * fine * fine) * fine;
    return h;
}
// Heaped up over what lies along a line.
fn heaped(p: vec2<f32>, k: i32) -> f32 {
    let heap = model.custom[k + 2];
    if (heap.x == 0.0) { return 0.0; }
    let line = model.custom[k];
    let way = line.zw - line.xy;
    let on = line.xy + way * clamp(dot(p - line.xy, way) / dot(way, way), 0.0, 1.0);
    let off = p - on;
    // In heads, not as a wall.
    let heads = 0.55 + 0.35 * noise2(p / 3.4 + 2.0) + 0.45 * noise2(slanted(p) / 7.0 + 8.0);
    return heap.x * heads * exp(-dot(off, off) / (heap.y * heap.y));
}
fn top(p: vec2<f32>, fine: f32) -> f32 {
    let dent = model.custom[2];
    let off = p - dent.xy;
    return grooved(p, model.custom[0].y - 2.6 + billows(p, fine) - dent.z * exp(-dot(off, off) / 5.0) + heaped(p, 5) + heaped(p, 6));
}
fn top_near(p: vec2<f32>) -> f32 { return top(p, smoothstep(60.0, 12.0, length(p - model.custom[0].xz))); }
fn cloud_at(at: vec3<f32>) -> vec3<f32> {
    let p = at.xz;
    let away = at - scene.camera_pos.xyz;
    let far = length(away);
    let view = -away / max(far, 0.01);
    let fine = clamp(1.25 - far / 95.0, 0.0, 1.0);
    let e = 0.14 + far * 0.007;
    let h = top(p, fine);
    var n = normalize(vec3<f32>(h - top(p + vec2<f32>(e, 0.0), fine), e, h - top(p + vec2<f32>(0.0, e), fine)));
    let moon = normalize(model.custom[1].xyz);
    // Light goes a way into it: its hollows are deep blue, its crests are full of the moon, and where
    // it is thin towards the moon it glows.
    // Where somebody presses it in it is a hollow, and no darker for that.
    let trod = p - model.custom[2].xy;
    let cut = max(model.custom[0].y - 0.4 - h, 0.0) * clamp(grooves(p).x * 4.0, 0.0, 1.0);
    let pressed = cut + model.custom[2].z * exp(-dot(trod, trod) / 5.0) - min(heaped(p, 5), 0.0) - min(heaped(p, 6), 0.0);
    let out = swells(p);
    let deep = smoothstep(mix(0.45, 1.9, out), mix(2.7, 9.5, out), h + pressed - model.custom[0].y + 2.6);
    let wrap = clamp(dot(n, moon) * 0.72 + 0.28, 0.0, 1.0);
    let toward = max(dot(-view, moon), 0.0);
    let wool = noise2(slanted(p) / 2.3 + scene.time.x * 0.05) * 0.6 + noise2(p / 0.9 - scene.time.x * 0.07) * 0.4;
    let hung = shaded(at, moon) * her_shade(at, moon, model.custom[9], model.custom[10]);
    // Dark blue in the creases, as bright as snow by a full moon on the crests that look at it.
    var c = mix(vec3<f32>(0.0103, 0.0130, 0.0420), vec3<f32>(0.0420, 0.0530, 0.1080), deep) * (0.60 + 0.40 * n.y) * (0.62 + 0.38 * hung);
    c += vec3<f32>(0.580, 0.630, 0.810) * wrap * wrap * (0.05 + 0.95 * deep) * (0.80 + 0.36 * wool * fine) * hung;
    let thin = pow(1.0 - max(dot(n, view), 0.0), 2.3);
    c += vec3<f32>(0.360, 0.395, 0.520) * thin * (0.06 + 0.94 * pow(toward, 3.6)) * deep * hung;
    // Hers goes right into it: the creases are the deeper violet, and what is thin before her glows.
    let hers = her_light(at, n, 0.42, model.custom[9], model.custom[10]);
    c += HERS * hers * (mix(vec3<f32>(0.62, 0.34, 0.80), vec3<f32>(1.0), deep) * 1.45 + 0.40 * thin);
    let lamp = model.custom[3];
    let off = lamp.xyz - at;
    c += model.custom[4].rgb * lamp.w * (0.35 + 0.65 * max(dot(n, normalize(off)), 0.0)) / (1.0 + dot(off, off) * model.custom[4].w);
    let edge = air_of(-view, moon, model.custom[10].w).rgb + HERS * 0.085 * her_haze(-view, model.custom[9], model.custom[10]);
    c = mix(c, vec3<f32>(0.046, 0.058, 0.118), model.custom[2].w * smoothstep(0.3, 5.0, far));
    // Its outlines are vapour: what one sees along is lost in the air behind it.
    let grazes = pow(1.0 - clamp(view.y * 1.6 + 0.12 * wool, 0.0, 1.0), 3.0) * thin;
    c = mix(c, edge, clamp(grazes * smoothstep(6.0, 60.0, far) * 0.40 + 0.22 * smoothstep(60.0, 220.0, far) + smoothstep(210.0, 500.0, far), 0.0, 1.0));
    return veiled(c, far);
}
"#;

/// The slide out of the room cuts a hole into it at the first line of `fs_main`.
const SHEET_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let at = model.custom[0].xz + v.pos.xz;
    return shown(vec3<f32>(at.x, top_near(at), at.y), vec3<f32>(0.0, 1.0, 0.0), v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos.xz;
    return vec4<f32>(cloud_at(vec3<f32>(p.x, in.world_pos.y, p.y)), 1.0);
}
"#;

/// A sleeve round what goes down through the cloud, in the colour of the cloud at its foot: it closes
/// over it on the last few metres, for vapour has no edge that cuts.
const SLEEVE_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut { return shown(v.pos, unpacked(v.normal_oct), v.uv); }
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let h = top_near(in.world_pos.xz);
    let hidden = pow(smoothstep(4.0, 0.0, in.world_pos.y - h), 1.4);
    if (hidden < 0.004) { discard; }
    return vec4<f32>(cloud_at(vec3<f32>(in.world_pos.x, h, in.world_pos.z)), hidden);
}
"#;

/// How much of the moon gets past what hangs over the cloud: `hung` are its places, and how wide it is.
fn shade_wgsl(hung: &[(Vec3, f32)]) -> String {
    let places: String = (hung.iter())
        .map(|(at, wide)| {
            format!(
                "vec4<f32>({:.2}, {:.2}, {:.2}, {wide:.2}), ",
                at.x, at.y, at.z
            )
        })
        .collect();
    let many = hung.len();
    let all = if many == 0 {
        String::new()
    } else {
        format!(
            "    var hung = array<vec4<f32>, {many}>({places});
    for (var k = 0; k < {many}; k++) {{
        let one = hung[k];
        let up = one.y - p.y;
        let off = p.xz + moon.xz / moon.y * up - one.xz;
        // The higher it hangs, the softer its shadow.
        let r = length(off) / one.w;
        let soft = clamp(0.22 + up * 0.014, 0.0, 0.8);
        light *= 1.0 - (0.86 - 0.4 * soft) * smoothstep(1.0 + soft, 1.0 - soft, r);
    }}
"
        )
    };
    format!(
        "fn shaded(p: vec3<f32>, moon: vec3<f32>) -> f32 {{
    var light = 1.0;
{all}    return light;
}}
"
    )
}

/// What keeps the cloud clear of a trough that goes down through it and comes up again: it lies under
/// each of `ways` as far as those go. `grooves` = how much of the groove there is, how low its floor is.
fn groove_wgsl(ways: &[Vec<Vec3>]) -> String {
    let links: Vec<(Vec3, Vec3)> = (ways.iter())
        .flat_map(|way| way.windows(2).map(|two| (two[0], two[1])))
        .collect();
    if links.is_empty() {
        return "fn grooves(p: vec2<f32>) -> vec2<f32> { return vec2<f32>(0.0); }
fn grooved(p: vec2<f32>, h: f32) -> f32 { return h; }
"
        .to_owned();
    }
    let middle = links.iter().map(|(a, _)| *a).sum::<Vec3>() / links.len() as f32;
    let wide = (links.iter())
        .map(|(a, b)| (*a - middle).length().max((*b - middle).length()))
        .fold(0.0, f32::max);
    let many = links.len();
    let list = |pick: fn(&(Vec3, Vec3)) -> Vec3| -> String {
        (links.iter().map(pick))
            .map(|at| format!("vec4<f32>({:.2}, {:.2}, {:.2}, 0.0), ", at.x, at.y, at.z))
            .collect()
    };
    let (from, to) = (list(|link| link.0), list(|link| link.1));
    format!(
        "var<private> FROM: array<vec4<f32>, {many}> = array<vec4<f32>, {many}>({from});
var<private> TO: array<vec4<f32>, {many}> = array<vec4<f32>, {many}>({to});
fn grooves(p: vec2<f32>) -> vec2<f32> {{
    if (distance(p, vec2<f32>({:.2}, {:.2})) > {:.2}) {{ return vec2<f32>(0.0); }}
    var near = 99.0;
    var low = 0.0;
    for (var k = 0; k < {many}; k++) {{
        let a = FROM[k].xyz;
        let way = TO[k].xyz - a;
        let u = clamp(dot(p - a.xz, way.xz) / dot(way.xz, way.xz), 0.0, 1.0);
        let d = distance(p, a.xz + way.xz * u);
        if (d < near) {{ near = d; low = a.y + way.y * u; }}
    }}
    return vec2<f32>(smoothstep(5.2, 1.5, near + 0.9 * (noise2(p / 1.3) - 0.5)), low);
}}
fn grooved(p: vec2<f32>, h: f32) -> f32 {{
    let groove = grooves(p);
    return mix(h, min(h, groove.y - 1.5), groove.x);
}}
",
        middle.x,
        middle.z,
        wide + 6.0
    )
}

/// How far the top of the cloud reaches.
const REACH: f32 = 560.0;

/// A round sheet, close-meshed in the middle.
fn sheet() -> MeshData {
    const RINGS: u16 = 150;
    const ROUND: u16 = 180;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for ring in 0..=RINGS {
        let k = f32::from(ring) / f32::from(RINGS);
        let r = REACH * (0.10 * k + 0.90 * k * k * k);
        for turn in 0..=ROUND {
            let a = f32::from(turn) / f32::from(ROUND) * std::f32::consts::TAU;
            let at = [a.cos() * r, 0.0, a.sin() * r];
            (mesh.vertices).push(Vertex::new(at, [0.0, 1.0, 0.0], [k, 0.0]));
        }
    }
    let across = ROUND + 1;
    for ring in 0..RINGS {
        for turn in 0..ROUND {
            let a = ring * across + turn;
            let (b, c, d) = (a + 1, a + across, a + across + 1);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    mesh
}

/// The dome over either world.
pub fn dome() -> Geometry {
    Geometry::custom(sphere_mesh(620.0, 16, 32))
}

/// What one sees by, in one of the two worlds.
struct Light {
    way: Vec3,
    colour: u32,
    strength: f32,
    /// From above, from below, and how much.
    round: (u32, u32, f32),
    /// Its colour, where it begins and where everything is it.
    fog: (u32, f32, f32),
}

const AIR: Light = Light {
    way: MOON,
    colour: 0xc3d2ff,
    strength: 2.0,
    // From below it is the cloud that shines back.
    round: (0x7088d8, 0x7a84a0, 0.35),
    fog: (0x263150, 30.0, 420.0),
};
const SEA: Light = Light {
    way: super::water::SUN,
    colour: 0xd2fff0,
    strength: 3.4,
    round: (0x63c9c4, 0x0f4a5c, 1.05),
    fog: (0x15495c, 1.0, 88.0),
};

/// The vapour in the top of the cloud: its colour by night, how far one sees in it, its colour in the sea.
const VAPOUR: (u32, f32, u32) = (0x5f6678, 8.5, 0x2a6f78);

/// The night, and which world's light there is.
pub struct Heavens {
    dome: NodeId,
    cloud: NodeId,
    /// Sleeves of vapour round what goes down through it.
    sleeves: Option<NodeId>,
    wet: Option<bool>,
    /// Whether the great cloud is there at all: not for whoever is inside something in it.
    floor: bool,
    /// How far one sees in the sea.
    murk: f32,
}

impl Heavens {
    /// `middle` is the middle of the great cloud, as high as its top.
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>, middle: Vec3) -> BuildResult<Self> {
        Self::under(scene, ctx, middle, &[], &[])
    }

    /// The same with things over the cloud whose shadows lie on it: where, and how wide; and with ways
    /// that lead through it.
    pub fn under(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        middle: Vec3,
        hung: &[(Vec3, f32)],
        ways: &[Vec<Vec3>],
    ) -> BuildResult<Self> {
        let moon = register(
            scene,
            &ctx.assets.texture("pier/moon_albedo.jpg", TexKind::Color)?,
        );
        let sky = ShaderMaterial::from_fragment(format!(
            "{COMMON_WGSL}{VEIL_WGSL}{HERS_WGSL}{AIR_WGSL}{NIGHT_WGSL}"
        ))
        .with_uniform(0, MOON.extend(0.0).to_array())
        .with_texture(0, moon)
        .with_double_sided(true)
        .with_depth_write(false);
        let dome = scene.add(unseen(dome(), sky, "night"));
        let shade = shade_wgsl(hung) + &groove_wgsl(ways);
        let top = ShaderMaterial::new(format!(
            "{MODULE_WGSL}{COMMON_WGSL}{VEIL_WGSL}{HERS_WGSL}{AIR_WGSL}{shade}{CLOUD_WGSL}{SHEET_WGSL}"
        ))
        .with_uniform(0, middle.extend(0.0).to_array())
        .with_uniform(1, MOON.extend(0.0).to_array())
        .with_double_sided(true);
        let cloud = scene.add(unseen(Geometry::custom(sheet()), top, "great-cloud"));
        let mut all = Self {
            dome,
            cloud,
            sleeves: None,
            wet: None,
            floor: true,
            murk: SEA.fog.2,
        };
        all.light(scene, false);
        Ok(all)
    }

    /// Lets rods of `wide` that go down through the cloud at `rods` be lost in it.
    pub fn swallow(&mut self, scene: &mut Scene, rods: &[Vec3], wide: f32) {
        let Some(look) = scene.shader_mut(self.cloud).cloned() else {
            return;
        };
        let mut look = look.transparent().with_depth_write(false);
        look.wgsl = look.wgsl.replace(SHEET_WGSL, SLEEVE_WGSL).into();
        look.double_sided = false;
        let mut parts = Parts::new();
        for at in rods {
            // From under its deepest hollow to over its highest crest.
            let [low, high] = [CLOUD - 6.0, CLOUD + 6.5].map(|y| at.with_y(y));
            parts.rod(low, high, wide, 10);
        }
        let sleeves = unseen(Geometry::custom(parts.mesh()), look, "sleeves");
        self.sleeves = Some(scene.add(sleeves));
    }

    /// Lays it on `mesh` as well, whose shader ends in `on` in place of its own.
    pub fn lay(&self, scene: &mut Scene, mesh: MeshData, on: &str) -> Option<NodeId> {
        let mut look = scene.shader_mut(self.cloud).cloned()?;
        let wgsl = look.wgsl.replace(SHEET_WGSL, on);
        // Under it the sheet itself is in a hollow; what lies here is a crest.
        look.wgsl = wgsl.replace("h + pressed -", "h + pressed + 1.3 -").into();
        look.double_sided = false;
        Some(scene.add(unseen(Geometry::custom(mesh), look, "cloud-laid")))
    }

    /// The light of one world or the other, and only what belongs to it.
    pub fn light(&mut self, scene: &mut Scene, wet: bool) {
        // Every time: a ride shows what is in its scene again before each picture.
        scene.set_visible(self.dome, !wet);
        scene.set_visible(self.cloud, !wet && self.floor);
        if self.wet == Some(wet) {
            return;
        }
        self.wet = Some(wet);
        let light = if wet { SEA } else { AIR };
        scene.directional_light = DirectionalLight::new(light.way.normalize(), light.strength)
            .with_color_hex(light.colour)
            .with_cast_shadow(true)
            .with_shadow_bias(0.0025)
            .with_csm(3, 90.0);
        let (above, below, much) = light.round;
        scene.hemisphere_light = Some(HemisphereLight::new(above, below, much));
        let (colour, near, far) = light.fog;
        let far = if wet { self.murk } else { far };
        scene.fog = Some(Fog::new(colour, near, far));
    }

    /// Closes the vapour round whoever goes through the top of the cloud, `thick` from nothing to all of
    /// it: they see a few metres, in the one world as in the other.
    pub fn close(&self, scene: &mut Scene, wet: bool, thick: f32) {
        let light = if wet { SEA } else { AIR };
        let (colour, near, far) = light.fog;
        let far = if wet { self.murk } else { far };
        let mix = |a: f32, b: f32| a + (b - a) * thick;
        let mut fog = Fog::new(colour, mix(near, 0.8), 1.0 / mix(1.0 / far, 1.0 / VAPOUR.1));
        let vapour = Fog::new(if wet { VAPOUR.2 } else { VAPOUR.0 }, 0.0, 1.0);
        for (own, other) in fog.color.iter_mut().zip(vapour.color) {
            *own = mix(*own, other);
        }
        scene.fog = Some(fog);
    }

    /// The same with water that is murkier: nothing is seen further off than `murk` metres.
    pub fn murky(mut self, scene: &mut Scene, murk: f32) -> Self {
        (self.murk, self.wet) = (murk, None);
        self.light(scene, false);
        self
    }

    /// Whether the great cloud is to be seen.
    pub fn floor(&mut self, there: bool) {
        self.floor = there;
    }

    /// Heaps the cloud up over what runs from `a` to `b`, `high` metres high and `wide` to either side;
    /// or keeps it down there, if that is less than nothing.
    pub fn heap(&self, scene: &mut Scene, heaps: [(Vec3, Vec3, f32, f32); 2]) {
        if let Some(shader) = scene.shader_mut(self.cloud) {
            for (k, (a, b, high, wide)) in heaps.into_iter().enumerate() {
                shader.uniforms[5 + k] = [a.x, a.z, b.x, b.z];
                shader.uniforms[7 + k] = [high, wide, 0.0, 0.0];
            }
        }
    }

    /// Leaves only `share` of the light of the night, for whoever is somewhere it does not get to; of
    /// what comes from all round never less than half, or one would see nothing at all.
    pub fn dim(&self, scene: &mut Scene, share: f32) {
        scene.directional_light.intensity = AIR.strength * share;
        let (above, below, much) = AIR.round;
        scene.hemisphere_light = Some(HemisphereLight::new(above, below, much * share.max(0.5)));
    }

    /// The night with the light of the whale in it: `woken` is how far she has got, `0.0..=1.0`.
    pub fn wake(&self, scene: &mut Scene, sky: &Sky, shine: &Shine, woken: f32) {
        let [from, to] = shine.rows();
        if let Some(shader) = scene.shader_mut(self.dome) {
            shader.uniforms[1][2] = woken;
            (shader.uniforms[2], shader.uniforms[3]) = (from, to);
        }
        if let Some(shader) = scene.shader_mut(self.cloud) {
            shader.uniforms[9] = from;
            shader.uniforms[10] = [to[0], to[1], to[2], woken];
        }
        if sky.wet {
            return;
        }
        // What comes from all round gets lighter, and the cloud throws hers back from below.
        let (above, below, much) = AIR.round;
        let mut round = HemisphereLight::new(above, below, much * (1.0 + 1.5 * woken));
        let share = 0.55 * shine.glow / (1.0 + 1.5 * woken);
        for (own, hers) in round.ground_color.iter_mut().zip(COLOUR.to_array()) {
            *own += hers * share;
        }
        scene.hemisphere_light = Some(round);
        // She goes by before the moon.
        scene.directional_light.intensity = AIR.strength * shine.leaves(sky.eye, MOON);
        let mut fog = Fog::new(AIR.fog.0, AIR.fog.1, AIR.fog.2);
        for (own, hers) in fog.color.iter_mut().zip(COLOUR.to_array()) {
            *own += hers * 0.05 * shine.glow;
        }
        scene.fog = Some(fog);
    }

    /// Presses the cloud in by `deep` metres round `at`.
    pub fn dent(&self, scene: &mut Scene, at: Vec3, deep: f32) {
        if let Some(shader) = scene.shader_mut(self.cloud) {
            shader.uniforms[2] = [at.x, at.z, deep, shader.uniforms[2][3]];
        }
    }

    /// A light over the cloud: where, its colour, how strong and how fast it falls off.
    pub fn lamp(&self, scene: &mut Scene, at: Vec3, colour: Vec3, (much, falls): (f32, f32)) {
        if let Some(shader) = scene.shader_mut(self.cloud) {
            shader.uniforms[3] = at.extend(much).to_array();
            shader.uniforms[4] = colour.extend(falls).to_array();
        }
    }

    pub fn show(&mut self, scene: &mut Scene, sky: &Sky) {
        self.light(scene, sky.wet);
        self.dent(scene, sky.feet, (CLOUD + 0.5 - sky.feet.y).clamp(0.0, 3.0));
        // Whoever falls through it is in vapour until it throws them back.
        let within = ((CLOUD - 1.4 - sky.feet.y) / 1.6).clamp(0.0, 1.0);
        if let Some(shader) = scene.shader_mut(self.dome) {
            shader.uniforms[1][1] = within;
        }
        if let Some(shader) = scene.shader_mut(self.cloud) {
            shader.uniforms[2][3] = within;
        }
        // They are in the light the cloud is in.
        let cloud = scene.shader_mut(self.cloud).map(|shader| shader.uniforms);
        if let Some(node) = self.sleeves {
            scene.set_visible(node, !sky.wet && self.floor);
            if let (Some(own), Some(rows)) = (scene.shader_mut(node), cloud) {
                own.uniforms = rows;
            }
        }
    }
}
