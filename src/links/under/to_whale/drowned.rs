//! The material of what stands in the water by the beach and has lamps of its own: lit from the
//! surface like everything down there (see `crate::sea::sunken`), shaded by the pier's deck, warm
//! near the pier's lamps, and grown over with weed the deeper it stands.

use relic::prelude::*;

use super::pier;
use crate::links::under::to_cistern::stretch::Stretch;
use crate::sea::{COMMON_WGSL, Sea};

/// Uniforms: 0 to 3 = the sea, as in `crate::sea`; 4 = (tint, repeats of the texture); 5 = (how
/// much weed, how much shine, its own light); 6 = (the origin of
/// the straight, the first lamp's place along it); 7 = (the way it runs, how many lamps);
/// 8 = (height of the deck, its near and its far edge, the lamps' height); 9 = (where the deck
/// starts and ends, the lamps' place across, the distance between them).
pub(super) const WATER_WGSL: &str = r#"
fn pier_at(p: vec3<f32>) -> vec3<f32> {
    let d = p - model.custom[6].xyz;
    let a = model.custom[7].xyz;
    return vec3<f32>(dot(d, a), d.y, dot(d, cross(a, vec3<f32>(0.0, 1.0, 0.0))));
}
// How much of the sun the deck lets through to `q`, and how softly.
fn under_deck(q: vec3<f32>, soft: f32) -> f32 {
    let sun = normalize(model.custom[0].xyz);
    let a = model.custom[7].xyz;
    let deck = model.custom[8];
    let up = deck.x - 0.03 - q.y;
    if (up <= 0.0) { return 1.0; }
    let way = vec3<f32>(dot(sun, a), sun.y, dot(sun, cross(a, vec3<f32>(0.0, 1.0, 0.0))));
    let hit = q + way * (up / max(way.y, 0.2));
    let blur = soft + up * 0.07;
    let ends = model.custom[9];
    let k = smoothstep(deck.y - blur, deck.y + blur, hit.z) * smoothstep(deck.z + blur, deck.z - blur, hit.z)
        * smoothstep(ends.x - blur, ends.x + blur, hit.x) * smoothstep(ends.y + blur, ends.y - blur, hit.x);
    return 1.0 - 0.86 * k;
}
// What the pier's lamps and the string of bulbs between them give at `q`, which faces `n`.
fn lamps_at(q: vec3<f32>, n: vec3<f32>) -> f32 {
    var sum = 0.0;
    let ends = model.custom[9];
    let high = model.custom[8].w;
    let count = i32(model.custom[7].w);
    for (var k = 0; k < count; k++) {
        let v = vec3<f32>(model.custom[6].w + ends.w * f32(k), high, ends.z) - q;
        let d2 = dot(v, v);
        sum += (0.22 + 0.78 * max(dot(n, v / sqrt(d2)), 0.0)) / (d2 + 0.12);
    }
    let line = vec3<f32>(clamp(q.x, ends.x, ends.y), high + 0.2, ends.z) - q;
    return sum + 0.16 * (0.4 + 0.6 * max(dot(n, normalize(line)), 0.0)) / (length(line) + 0.35);
}
fn through_water(color: vec3<f32>, d: vec3<f32>, far: f32) -> vec3<f32> {
    let deep = model.custom[1].rgb;
    let keep = exp(-vec3<f32>(2.1, 0.82, 0.62) * model.custom[1].w * far);
    let veil = mix(deep * 0.55, model.custom[2].rgb, pow(smoothstep(0.0, 1.0, max(d.y, 0.0)), 1.25));
    return (color * keep + (vec3<f32>(1.0) - keep) * veil) * model.custom[3].w;
}
const LAMP: vec3<f32> = vec3<f32>(1.0, 0.56, 0.22);
"#;

const DROWNED_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let sun = normalize(model.custom[0].xyz);
    let look = model.custom[5];
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let d = -to_eye / max(far, 0.01);
    let uv = in.uv * model.custom[4].w;
    var albedo = textureSample(tex0, tex_sampler, uv).rgb * model.custom[4].rgb;
    var n = normalize(in.world_normal);
    if (dot(n, d) > 0.0) { n = -n; }
    let q = pier_at(in.world_pos);
    let a = model.custom[7].xyz;
    let facing = vec3<f32>(dot(n, a), n.y, dot(n, cross(a, vec3<f32>(0.0, 1.0, 0.0))));

    // Weed and lime: in patches, thick at the foot and thin where feet and weather were.
    let p = in.world_pos;
    let patchy = noise2(vec2<f32>(p.x + p.z, p.y) * 1.3) * 0.6 + noise2(vec2<f32>(p.x - p.z, p.y * 0.7) * 5.1) * 0.4;
    let low = clamp((model.custom[8].x - 0.3 - q.y) / 4.5, 0.0, 1.0);
    let grown = look.x * smoothstep(0.66 - 0.45 * low, 0.86 - 0.4 * low, patchy);
    let lime = look.x * smoothstep(0.74, 0.8, noise2(vec2<f32>(p.x + p.z, p.y) * 17.0)) * low;
    albedo = mix(albedo, vec3<f32>(0.05, 0.11, 0.045) * (0.6 + 0.9 * patchy), grown * 0.85);
    albedo = mix(albedo, vec3<f32>(0.52, 0.52, 0.44), lime * 0.6);

    let lit = under_deck(q, 0.1);
    let down = max(dot(n, sun), 0.0) * lit;
    let s = p.xz - sun.xz / max(sun.y, 0.2) * p.y;
    let bright = 0.5 + 1.0 * net(s / 0.5, t * 0.8);
    let soft = mix(model.custom[1].rgb * 1.6, model.custom[2].rgb, 0.5 + 0.5 * n.y) * 0.62 * mix(0.55, 1.0, lit);
    var color = albedo * (soft + model.custom[3].rgb * vec3<f32>(1.0, 0.97, 0.86) * down * bright);
    color += albedo * LAMP * lamps_at(q, facing) * 1.5;
    let r = reflect(d, n);
    color += model.custom[3].rgb * look.y * pow(max(dot(r, sun), 0.0), 50.0) * lit;
    color += LAMP * look.z * (0.55 + 0.45 * pow(abs(dot(n, d)), 0.6));
    return vec4<f32>(through_water(color, d, far), 1.0);
}
"#;

/// The glow of a lamp in the water round it. Uniform 5 = (_, _, strength, _).
const HALO_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let r = length(in.uv * 2.0 - 1.0);
    let far = length(in.world_pos - scene.camera_pos.xyz);
    let k = pow(max(1.0 - r, 0.0), 2.6) * 0.5 + 0.35 * exp(-r * r * 60.0);
    let keep = exp(-vec3<f32>(1.1, 0.82, 0.8) * model.custom[1].w * far) * smoothstep(1.0, 4.0, far);
    return vec4<f32>(LAMP * keep * k * model.custom[5].z * model.custom[3].w, 1.0);
}
"#;

/// The shadows of the pier and of what swims by, and the pools of the lamps, laid over the sand.
/// Uniforms: 10 = (where it starts, how far the rider has to come for it to set out); 11 = (how
/// far it swims, on how much of the ride). See `passing.rs`.
const SAND_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let q = pier_at(in.world_pos);
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let sun = normalize(model.custom[0].xyz);
    let a = model.custom[7].xyz;
    let way = vec3<f32>(dot(sun, a), sun.y, dot(sun, cross(a, vec3<f32>(0.0, 1.0, 0.0))));

    let start = model.custom[10];
    let by = model.custom[11];
    let k = clamp((pier_at(scene.camera_pos.xyz).x - start.w) / by.w, 0.0, 1.0);
    let body = start.xyz + by.xyz * k;
    let hit = q + way * ((body.y - q.y) / max(way.y, 0.2)) - body;
    let ahead = normalize(by.xz);
    let l = vec2<f32>(dot(hit.xz, ahead), dot(hit.xz, vec2<f32>(-ahead.y, ahead.x)));
    // Her body from jaw to tail, the flippers swept back from her shoulders, and the flukes.
    let s = clamp((8.0 - l.x) / 16.0, 0.0, 1.0);
    let wide = 0.25 + 1.5 * pow(sin(3.14159 * pow(s, 0.70)), 0.75);
    let across = abs(l.y);
    let trunk = (1.0 - smoothstep(0.55, 1.4, across / wide)) * smoothstep(8.6, 6.8, abs(l.x));
    let out = clamp((across - 1.2) / 3.4, 0.0, 1.0);
    let arms = (1.0 - smoothstep(0.35, 1.0, abs(l.x - 3.0 + 2.9 * out) / (0.85 - 0.4 * out))) * smoothstep(4.9, 4.0, across);
    let tail = (1.0 - smoothstep(0.3, 1.0, abs(l.x + 7.1 + 0.42 * across) / 0.75)) * smoothstep(3.0, 2.1, across);
    let her = max(trunk, max(arms, tail) * 0.8);
    let dark = max(0.74 * her, 0.8 * (1.0 - under_deck(q, 0.25)));

    let up = vec3<f32>(0.0, 1.0, 0.0);
    let warm = LAMP * lamps_at(q, up) * 0.34 * exp(-vec3<f32>(2.1, 0.82, 0.62) * model.custom[1].w * far) * model.custom[3].w;
    let alpha = clamp(dark * 0.8 * exp(-far * 0.03), 0.02, 0.9);
    return vec4<f32>(model.custom[1].rgb * 0.18 + warm / alpha, alpha);
}
"#;

/// How a surface looks down there.
#[derive(Clone, Copy, Debug)]
pub(super) struct Look {
    /// Its colour, which tints the texture, sRGB.
    pub(super) tint: u32,
    /// Repeats of the texture per unit of UV.
    pub(super) repeat: f32,
    pub(super) weed: f32,
    pub(super) shine: f32,
    /// Light of its own.
    pub(super) glow: f32,
}

/// The sea and the pier, which all of these materials know about.
#[derive(Clone, Copy, Debug)]
pub(super) struct Water {
    pub(super) sea: Sea,
    pub(super) stretch: Stretch,
}

impl Water {
    fn set(&self, shader: ShaderMaterial) -> ShaderMaterial {
        let Self { sea, stretch } = self;
        let sun = sea.sun.normalize_or(Vec3::Y);
        shader
            .with_uniform(0, [sun.x, sun.y, sun.z, sea.depth])
            .with_uniform_color_hex(1, sea.deep, sea.murk)
            .with_uniform_color_hex(2, sea.haze, 0.0)
            .with_uniform_color_hex(3, sea.day, sea.gain)
            .with_uniform(6, stretch.origin.extend(pier::LAMPS.0).to_array())
            .with_uniform(7, stretch.along.extend(pier::LAMPS.2 as f32).to_array())
            .with_uniform(8, [pier::DECK, pier::SIDES.0, pier::SIDES.1, pier::LIGHT.0])
            .with_uniform(
                9,
                [pier::ENDS.0, pier::ENDS.1, pier::LIGHT.1, pier::LAMPS.1],
            )
    }

    /// A surface of the pier or near it.
    pub(super) fn drowned(&self, map: TextureId, look: Look) -> ShaderMaterial {
        let shader =
            ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{WATER_WGSL}{DROWNED_WGSL}"));
        self.set(shader)
            .with_uniform_color_hex(4, look.tint, look.repeat)
            .with_uniform(5, [look.weed, look.shine, look.glow, 0.0])
            .with_texture(0, map)
            .with_double_sided(true)
    }

    /// A whole `module` of its own that uses [`WATER_WGSL`]: uniforms 4, 5 and from 10 on are free.
    pub(super) fn round(&self, module: String) -> ShaderMaterial {
        self.set(ShaderMaterial::new(module))
    }

    pub(super) fn halo(&self, strength: f32) -> ShaderMaterial {
        let shader = ShaderMaterial::from_fragment(format!("{WATER_WGSL}{HALO_WGSL}"));
        self.set(shader)
            .with_uniform(5, [0.0, 0.0, strength, 0.0])
            .additive()
            .with_double_sided(true)
    }

    /// What lies over the sand. `from` and `by` are the last two uniforms.
    pub(super) fn on_the_sand(&self, from: [f32; 4], by: [f32; 4]) -> ShaderMaterial {
        let shader = ShaderMaterial::from_fragment(format!("{WATER_WGSL}{SAND_WGSL}"));
        self.set(shader)
            .with_uniform(10, from)
            .with_uniform(11, by)
            .transparent()
    }
}
