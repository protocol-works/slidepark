//! The water over the house: everything outside the glass, up to the surface thirty-eight metres
//! above it, worked out from where a line of sight leaves the house. The skin that shows it has
//! the shape of the house, pane for pane, and is drawn far away, so that she swims in front of it.
//! When the surface comes down to the roof the skin closes on the glass, and over the line it
//! draws there (`brink.rs`) is the evening again.

use std::f32::consts::PI;

use relic::core::Vertex;
use relic::prelude::*;

use super::brink::{BRINK_WGSL, LEVEL, LOW_SUN, WATER_WGSL};
use super::course::Tide;
use crate::sea::{COMMON_WGSL, MODULE_WGSL, SHOAL_WGSL, Sea};
use crate::zones::greenhouse::{
    AISLE_TOP_Y, COL_X, EAVE_Y, HALF_L, HALF_W, SPRING_Y, VAULT_R, sun_direction,
};

/// How far outside the panes the skin is.
const OFF: f32 = 0.012;
/// How many times as far away as the glass the open sea is drawn.
const AWAY: f32 = 25.0;

/// Uniforms: 0 = the sun, 1 = the deep and how murky it is, 2 = its haze and how many fish, 3 =
/// the day and the gain, 5 = how high the water stands, how many times as far away as the glass it
/// is drawn, and how far the evening has come, 6 = the evening sun.
const DEEP_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    // Drawn larger about the eye it looks the same and is only further away.
    let eye = scene.camera_pos.xyz;
    var out = shown(eye + (v.pos - eye) * model.custom[5].y, unpacked(v.normal_oct), v.uv);
    out.world_pos = v.pos;
    return out;
}
// The height of the surface; `far` metres away its finest ripples are too small to see.
fn swell(p: vec2<f32>, t: f32, far: f32) -> f32 {
    return 0.55 * sin(p.x * 0.31 + p.y * 0.17 + t * 0.62)
        + 0.35 * sin(p.x * -0.22 + p.y * 0.47 - t * 0.81)
        + 1.1 * (noise2(p * 0.42 + t * vec2<f32>(0.13, 0.07)) - 0.5)
        + 0.26 * (noise2(p * 1.15 - t * vec2<f32>(0.21, 0.16)) - 0.5) * (1.0 - smoothstep(26.0, 70.0, far))
        + 0.09 * (noise2(p * 3.1 + t * vec2<f32>(0.35, -0.27)) - 0.5) * (1.0 - smoothstep(9.0, 26.0, far));
}
// The open sea, seen along `d` from `pane`.
fn open_sea(pane: vec3<f32>, view: vec3<f32>, t: f32, jitter: f32) -> vec3<f32> {
    let sun = normalize(model.custom[0].xyz);
    let deep = model.custom[1].rgb;
    let haze = model.custom[2].rgb;
    let fish = model.custom[2].w;
    let level = model.custom[5].x;
    // Nothing is ever level or below: the sea is always over the visitor.
    let d = normalize(vec3<f32>(view.x, max(view.y, 0.035), view.z));
    let far = max(level - pane.y, 0.02) / d.y;
    let up = pane + d * far;
    // The surface from below: inside the window straight above, the sky; outside it, the deep
    // mirrored. The swell moves the edge about, which is what makes it shimmer.
    let p = up.xz;
    let e = 0.30;
    let s0 = swell(p, t, far);
    let slope = vec2<f32>(swell(p + vec2<f32>(e, 0.0), t, far) - s0, swell(p + vec2<f32>(0.0, e), t, far) - s0) / e;
    let fade = 1.0 / (1.0 + far * 0.012);
    let calm = 0.34 * fade;
    let n = normalize(vec3<f32>(-slope.x * calm, 1.0, -slope.y * calm));
    let cosi = clamp(dot(d, n), 0.0, 1.0);
    let sin2 = 1.33 * 1.33 * (1.0 - cosi * cosi);
    let through = 1.0 - smoothstep(0.58, 1.16, sin2);
    let r = normalize(1.33 * d + (sqrt(max(1.0 - sin2, 0.0)) - 1.33 * cosi) * n);
    let toward = max(dot(r, sun), 0.0);
    let day = model.custom[3].rgb;
    let sky = day * (0.95 + 0.35 * r.y) + vec3<f32>(1.0, 0.93, 0.76) * (pow(toward, 700.0) * 2.0 + pow(toward, 60.0) * 2.2 + pow(toward, 8.0) * 0.5);
    let below = deep * (0.9 + 0.9 * net(p * 0.16, t * 0.6));
    var color = mix(below, sky, through);

    // Shoals at three heights, the lowest the largest and clearest.
    let clear = model.custom[1].w * mix(2.4, 1.0, smoothstep(0.0, 0.45, d.y));
    var shade = 0.0;
    if (fish > 0.0 && level > 31.0) {
        let grain = 0.0011 / max(d.y, 0.05);
        let h1 = level * 0.50 / d.y;
        let h2 = level * 0.66 / d.y;
        let h3 = level * 0.84 / d.y;
        let a = shoal((pane + d * h1).xz, t, 0.46, vec2<f32>(0.62, 0.27), 1.0, h1 * grain) * exp(-h1 * clear * 1.3);
        let b = shoal((pane + d * h2).xz + 31.0, t, 0.62, vec2<f32>(-0.45, 0.5), 2.0, h2 * grain) * exp(-h2 * clear * 1.5);
        let c = shoal((pane + d * h3).xz - 57.0, t, 0.5, vec2<f32>(0.3, -0.6), 3.0, h3 * grain) * exp(-h3 * clear * 1.8);
        shade = max(max(a, b * 0.85), c * 0.7) * fish * smoothstep(31.0, 36.0, level);
    }

    // What the water itself takes and gives on the way up.
    let path = min(far, 160.0);
    let keep = exp(-vec3<f32>(2.1, 0.82, 0.62) * clear * path);
    // Shafts: the net of light on the surface, carried down along the sun.
    var shafts = 0.0;
    let steps = 14;
    let reach = min(path, 46.0);
    for (var i = 0; i < steps; i++) {
        let s = (f32(i) + jitter) / f32(steps);
        let q = pane + d * (reach * s);
        let climb = (level - q.y) / max(sun.y, 0.2);
        let hit = q.xz + sun.xz * climb;
        // Broad shafts with finer ones inside them.
        let broad = smoothstep(0.5, 0.86, noise2(hit * 0.11 + t * vec2<f32>(0.03, 0.02)));
        let fine = noise2(hit * 0.55 - t * vec2<f32>(0.06, 0.04));
        shafts += broad * (0.5 + 2.4 * fine * fine * fine) * exp(-clear * 2.0 * (reach * s + climb * 0.35));
    }
    shafts = shafts / f32(steps);
    let lobe = 0.75 + 2.2 * pow(max(dot(d, sun), 0.0), 6.0);
    // Light comes down: the water is bright overhead and dark towards the level.
    let veil = (vec3<f32>(1.0) - keep) * mix(deep * 0.55, haze, pow(smoothstep(0.0, 1.0, d.y), 1.25));
    color = color * keep * (1.0 - shade * 0.80) + veil * (1.0 - shade * 0.3)
        + haze * vec3<f32>(1.3, 1.1, 0.9) * shafts * lobe * 0.95 * (1.0 - shade * 0.4);
    return color * model.custom[3].w;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let d = normalize(in.world_pos - scene.camera_pos.xyz);
    // Where between two steps to look: even from pixel to pixel, and another place in each of the
    // frames that temporal anti-aliasing blends, whose rays differ by part of a pixel. A hash, not
    // a plain product: that repeats every few pixels and draws fringes.
    let nudge = hash21(d.xz * 9173.0 + d.y * 3301.0);
    let spot = fract(52.9829189 * fract(dot(in.clip_pos.xy, vec2<f32>(0.06711056, 0.00583715))));
    let jitter = fract(spot + nudge);
    let late = model.custom[5].z;
    var sea = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    if (late < 1.0) { sea = vec4<f32>(open_sea(in.world_pos, d, t, jitter), 1.0); }
    if (late > 0.0) {
        sea = mix(sea, brink(in.world_pos, in.world_normal, d, t, jitter), late);
        if (sea.a <= 0.0) { discard; }
    }
    return sea;
}
"#;

/// The outline of the house just outside its glass, from one foot over the roof to the other, with
/// a corner wherever two panes meet.
fn outline() -> Vec<Vec2> {
    const ROUND: u16 = 30;
    let wall = HALF_W + 0.04 + OFF;
    let mut line = vec![
        Vec2::new(wall, -0.2),
        Vec2::new(wall, EAVE_Y + 0.08 + OFF),
        Vec2::new(COL_X + 0.1, AISLE_TOP_Y + 0.08 + OFF),
    ];
    for k in 0..=ROUND {
        let a = PI * f32::from(k) / f32::from(ROUND);
        line.push(Vec2::new(0.0, SPRING_Y) + Vec2::from_angle(a) * (VAULT_R + 0.07 + OFF));
    }
    for k in (0..3).rev() {
        line.push(Vec2::new(-line[k].x, line[k].y));
    }
    line
}

/// The skin: the roof and the long walls, and both gables, every facet with its own normal, out of
/// the house.
fn skin() -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let long = HALF_L + 0.04 + OFF;
    let mut quad = |corners: [Vec3; 4], normal: Vec3| {
        let base = mesh.vertices.len() as u16;
        for p in corners {
            (mesh.vertices).push(Vertex::new(
                p.to_array(),
                normal.to_array(),
                [p.x + p.z, p.y],
            ));
        }
        (mesh.indices).extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    };
    for pair in outline().windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let out = Vec2::new(b.y - a.y, a.x - b.x).normalize_or(Vec2::Y);
        quad(
            [
                a.extend(-long),
                a.extend(long),
                b.extend(long),
                b.extend(-long),
            ],
            out.extend(0.0),
        );
        if (a.x - b.x).abs() < 1e-3 {
            continue;
        }
        for z in [-long, long] {
            let foot = |p: Vec2| Vec3::new(p.x, -0.2, z);
            quad(
                [foot(a), foot(b), b.extend(z), a.extend(z)],
                Vec3::Z * z.signum(),
            );
        }
    }
    mesh
}

/// The skin that shows `sea` outside the glass, and the evening whose picture `sky` is.
pub fn around(sea: &Sea, sky: TextureId) -> Mesh {
    let sun = sea.sun.normalize_or(Vec3::Y);
    let low = sun_direction();
    let water = WATER_WGSL.replace("SKY", "tex0");
    let water = ShaderMaterial::new(format!(
        "{MODULE_WGSL}{COMMON_WGSL}{SHOAL_WGSL}{water}{BRINK_WGSL}{DEEP_WGSL}"
    ))
    .with_uniform(0, [sun.x, sun.y, sun.z, 0.0])
    .with_uniform_color_hex(1, sea.deep, sea.murk * 0.42)
    .with_uniform_color_hex(2, sea.haze, sea.fish)
    .with_uniform_color_hex(3, sea.day, sea.gain)
    .with_uniform(LEVEL, [sea.depth, AWAY, 0.0, 0.0])
    .with_uniform(LOW_SUN, [low.x, low.y, low.z, 0.0])
    .with_texture(0, sky)
    .with_double_sided(true)
    .transparent()
    .with_depth_write(false);
    Mesh::from_shader(Geometry::custom(skin()), water)
}

/// Sets the skin's water to `tide` and dims it by `gain`.
pub fn set_tide(shader: &mut ShaderMaterial, tide: &Tide, gain: f32) {
    let away = if tide.closed { 1.0 } else { AWAY };
    shader.uniforms[LEVEL] = [tide.level, away, tide.late, tide.since];
    shader.uniforms[3][3] = gain;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nobody in the house may see past it, and it is on the panes and not on the iron.
    #[test]
    fn the_skin_is_all_round_the_house() {
        let mesh = skin();
        assert!(mesh.indices.len() / 3 < 400);
        for v in &mesh.vertices {
            let p = Vec3::from(v.pos);
            let wall = p.x.abs() > HALF_W || p.z.abs() > HALF_L;
            let over = Vec2::new(p.x, p.y - SPRING_Y).length() > VAULT_R + 0.07;
            assert!(wall || over || p.y > EAVE_Y, "{p} is inside");
            assert!(p.y < SPRING_Y + VAULT_R + 0.1);
            let out = Vec3::from(v.normal).dot(p - Vec3::new(0.0, 2.0, 0.0));
            assert!(out > 0.0, "{p} looks in");
        }
    }
}
