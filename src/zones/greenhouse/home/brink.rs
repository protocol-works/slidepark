//! The edge of the water, once it is against the glass: the light of a low sun in the last metres
//! of a sea, a line of sight followed through the pane into it and up to the underside of its
//! surface, and the line where that surface meets the glass.

use relic::prelude::*;

/// The uniforms of everything that is seen through this water: the level of it, and where the
/// evening sun is.
pub const LEVEL: usize = 5;
pub const LOW_SUN: usize = 6;

/// How many pixels wide and high the picture of the sky is.
const SKY: (u32, u32) = (1024, 256);

/// The upper half of the sky the evening has, as a texture a shader can look up: the engine shows
/// its own only as a background. The square root of `c / (1 + c)`, so that the sun fits in.
pub fn sky(scene: &mut Scene) -> Option<TextureId> {
    let map = scene.environment()?.map.clone();
    let (wide, high) = SKY;
    let mut texels = Vec::with_capacity((wide * high * 4) as usize);
    for y in 0..high {
        for x in 0..wide {
            let u = (x as f32 + 0.5) / wide as f32;
            let v = (y as f32 + 0.5) / high as f32 * 0.5;
            let rgb = map.sample_uv(u, v).map(|c| (c / (1.0 + c)).max(0.0).sqrt());
            texels.extend(rgb.map(|c| (c * 255.0 + 0.5) as u8));
            texels.push(255);
        }
    }
    let picture = Texture2D::try_from_rgba8(wide, high, texels)?.with_srgb(false);
    Some(scene.add_texture(picture))
}

/// What the water of the evening does to light. Needs [`crate::sea::COMMON_WGSL`] and a texture
/// `SKY` made by [`sky`].
pub const WATER_WGSL: &str = r#"
// What a metre of it takes out of a line of sight, and out of the light that comes down.
const TAKES: vec3<f32> = vec3<f32>(0.250, 0.092, 0.118);
const FALLS: vec3<f32> = vec3<f32>(0.360, 0.185, 0.205);
// The light just under its surface: the gold of the sky through green water.
const SHALLOW: vec3<f32> = vec3<f32>(0.135, 0.158, 0.098);
const BEND: f32 = 1.333;

fn low_sun() -> vec3<f32> { return normalize(model.custom[6].xyz); }
// The same sun, seen from under water.
fn bent_sun() -> vec3<f32> {
    let s = low_sun();
    let flat = s.xz / BEND;
    return vec3<f32>(flat.x, sqrt(max(1.0 - dot(flat, flat), 0.0)), flat.y);
}
fn evening(d: vec3<f32>, blur: f32) -> vec3<f32> {
    let u = atan2(d.z, d.x) / 6.2831853 + 0.5;
    let v = 1.0 - asin(clamp(d.y, 0.0, 1.0)) / 1.5707963;
    let c = textureSampleLevel(SKY, tex_sampler, vec2<f32>(u, clamp(v, 0.006, 0.994)), blur).rgb;
    let x = min(c * c, vec3<f32>(0.975));
    return x / (vec3<f32>(1.0) - x);
}
// How far off the water is clear: while it stands high over the house, farther.
fn clears() -> f32 { return mix(1.0, 0.30, smoothstep(7.0, 20.0, model.custom[5].x)); }
fn kept(s: f32) -> vec3<f32> { return exp(-TAKES * clears() * s); }
fn fallen(h: f32) -> vec3<f32> { return exp(-FALLS * clears() * max(h, 0.0)); }
// What the water between the eye and `s` metres along `d` sends back, from a depth of `h`.
fn given(h: f32, d: vec3<f32>, s: f32) -> vec3<f32> {
    let takes = TAKES * clears();
    let a = takes - FALLS * clears() * d.y;
    let far = min(s, 400.0);
    let x = a * far;
    let flat = vec3<f32>(far) * (vec3<f32>(1.0) - x * 0.5);
    let path = select((vec3<f32>(1.0) - exp(-x)) / a, flat, abs(x) < vec3<f32>(0.002));
    // Towards the sun it glows.
    let toward = max(dot(d, bent_sun()), 0.0);
    let lobe = 0.60 + 1.1 * toward * toward + 2.6 * pow(toward, 9.0);
    return SHALLOW * vec3<f32>(1.0 + 0.55 * toward, 1.0, 1.0 - 0.3 * toward) * lobe * fallen(h) * takes * path;
}
// The slope of the surface at `p`; what is smaller than `pixel` metres is left out.
fn slope(p: vec2<f32>, t: f32, pixel: f32) -> vec2<f32> {
    let long = vec2<f32>(0.020 * cos(p.x * 0.9 + p.y * 0.5 + t * 1.1), 0.024 * cos(p.y * 1.1 - p.x * 0.4 - t * 1.3));
    var s = long;
    s += lean(p * 0.62 + t * vec2<f32>(0.10, 0.06)) * 0.17 * (1.0 - smoothstep(0.5, 1.8, pixel));
    s += lean(p * 1.7 - t * vec2<f32>(0.19, 0.13) + 13.0) * 0.16 * (1.0 - smoothstep(0.18, 0.65, pixel));
    s += lean(p * 4.6 + t * vec2<f32>(0.33, -0.29) + 41.0) * 0.12 * (1.0 - smoothstep(0.07, 0.24, pixel));
    s += lean(p * 11.0 - t * vec2<f32>(0.52, -0.61) + 77.0) * 0.085 * (1.0 - smoothstep(0.03, 0.11, pixel));
    return s;
}
// Which way and how steeply noise goes up.
fn lean(p: vec2<f32>) -> vec2<f32> {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let du = 6.0 * f * (1.0 - f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return du * vec2<f32>(mix(b - a, d - c, u.y), mix(c - a, d - b, u.x));
}
"#;

/// The skin of water on the glass. Needs [`WATER_WGSL`].
pub const BRINK_WGSL: &str = r#"
// How the surface stands against the glass at `p`, over or under its level.
fn stands(p: vec3<f32>, t: f32) -> f32 {
    let along = p.z * 0.83 + p.x * 0.56;
    let other = p.z * 0.45 - p.x * 0.89;
    return 0.016 * sin(along * 1.05 - t * 1.15) + 0.011 * sin(other * 1.9 + t * 1.5)
        + 0.020 * (noise2(p.xz * 0.9 + t * vec2<f32>(0.35, 0.22)) - 0.5)
        + 0.012 * (noise2(p.xz * 3.2 - t * vec2<f32>(0.6, 0.5)) - 0.5);
}
// How near the next glazing bar is, in metres, and the next of the ribs that carry them.
fn bars(p: vec3<f32>, n: vec3<f32>) -> vec2<f32> {
    let along = select(p.z + 15.0, p.x + 8.0, abs(n.z) > 0.7);
    let bar = abs(along / 0.6 - round(along / 0.6)) * 0.6;
    let rib = abs(along / 3.0 - round(along / 3.0)) * 3.0;
    return vec2<f32>(bar, rib);
}
// Up from `at`, just under the glass and `h` metres deep, to the surface, and what is seen in it:
// the evening where it lets the sight through, and the deep where it is a mirror.
fn ceiling(at: vec3<f32>, d: vec3<f32>, h: f32, t: f32, pixel: f32, tip: vec3<f32>) -> vec3<f32> {
    let up = max(d.y, 0.012);
    let s = max(h, 0.0) / up;
    let q = at + d * s;
    let wide = pixel * (1.0 + s * 0.12) / sqrt(max(up, 0.06));
    let w = slope(q.xz, t, wide);
    let n = normalize(vec3<f32>(-w.x, 1.0, -w.y) + tip);
    let c = clamp(dot(d, n), 0.0, 1.0);
    let sin2 = BEND * BEND * (1.0 - c * c);
    // A crest lets a little through beyond the edge of the window, and that is its glitter.
    let out = 1.0 - smoothstep(0.72, 1.10, sin2) * (0.66 + 0.34 * smoothstep(1.08, 1.70, sin2));
    let r = normalize(BEND * d + (sqrt(max(1.0 - sin2, 0.0)) - BEND * c) * n);
    // The swell gathers the light of the sky in threads and spreads it thin between them.
    let veins = 0.48 + 1.15 * net(q.xz / 1.35, t * 0.9) * (1.0 - smoothstep(0.1, 0.5, wide)) + 0.12 * smoothstep(0.1, 0.5, wide);
    let open = evening(normalize(vec3<f32>(r.x, max(r.y, 0.02), r.z)), 1.0);
    let sky = open / (1.0 + 0.30 * open) * vec3<f32>(0.86, 0.88, 0.62) * veins;
    // Mirrored, the sight goes down again into the drowned garden.
    var m = reflect(d, n);
    m.y = min(m.y, -0.02);
    m = normalize(m);
    let down = (model.custom[5].x + 0.3) / -m.y;
    let floor = q + m * down;
    let lit = 0.6;
    let bed = vec3<f32>(0.20, 0.19, 0.085) * lit * fallen(model.custom[5].x) * kept(down);
    let mirror = given(0.0, m, down) * 0.62 + bed;
    return mix(mirror, sky, out) * kept(s) + given(h, d, s);
}
// Shafts: the net of light the swell throws, carried down along the sun.
fn beams(at: vec3<f32>, d: vec3<f32>, h: f32, reach: f32, t: f32, jitter: f32) -> vec3<f32> {
    let sun = bent_sun();
    let side = sun.xz / sun.y;
    let far = min(reach, 11.0);
    var sum = vec3<f32>(0.0);
    for (var i = 0; i < 7; i++) {
        let s = far * (f32(i) + jitter) / 7.0;
        let deep = h - d.y * s;
        let hit = at.xz + d.xz * s + side * deep;
        let broad = smoothstep(0.54, 0.82, noise2(hit * 0.42 + t * vec2<f32>(0.06, 0.04)));
        let fine = noise2(hit * 1.9 - t * vec2<f32>(0.13, 0.10));
        sum += broad * (0.10 + 2.0 * fine * fine * fine) * fallen(deep * 1.3) * kept(s);
    }
    let toward = max(dot(d, sun), 0.0);
    return vec3<f32>(1.0, 0.78, 0.40) * sum * (far / 7.0) * 0.15 * (0.5 + 2.2 * toward * toward);
}
// The water against the pane at `p`, whose outside is `n`, seen along `d` from the house. `.a`
// is nought over the line.
fn brink(p: vec3<f32>, n: vec3<f32>, d: vec3<f32>, t: f32, jitter: f32) -> vec4<f32> {
    let pixel = length(p - scene.camera_pos.xyz) * 0.0016;
    let near = bars(p, n);
    // It climbs whatever stands in it.
    let climb = 0.020 * exp(-near.x / 0.022) + 0.034 * exp(-near.y / 0.05);
    let h = model.custom[5].x + stands(p, t) + climb - p.y;
    // Upright glass shows a height as it is, and level glass spreads it.
    let edge = max(pixel * sqrt(max(1.0 - n.y * n.y, 0.02)), 0.002);
    let there = smoothstep(-edge * 0.5, edge * 0.5, h);
    if (there <= 0.0) { return vec4<f32>(0.0); }
    // Old glass: every pane is set a little differently, and none of them is flat.
    let pane = vec2<f32>(floor((p.z + 15.0) / 0.6), floor((p.x + 8.0) / 0.64) + 40.0 * floor(p.y / 0.6));
    let tilt = (hash22(pane + 3.0) - 0.5) * 0.022;
    let wave = lean(vec2<f32>(p.z * 2.3 + p.x * 1.1, p.y * 1.7 + p.x * 0.6)) * 0.016;
    let a = normalize(cross(n, vec3<f32>(0.31, 0.22, 0.93)));
    let b = cross(n, a);
    let face = normalize(n + a * (tilt.x + wave.x) + b * (tilt.y + wave.y));
    let c = max(dot(d, face), 0.03);
    let w = normalize(d / BEND + (sqrt(1.0 - (1.0 - c * c) / (BEND * BEND)) - c / BEND) * face);

    let reach = select(60.0, h / max(w.y, 0.012), w.y > 0.0);
    var color: vec3<f32>;
    if (w.y > 0.0) {
        color = ceiling(p, w, h, t, pixel, vec3<f32>(0.0));
    } else {
        color = given(h, w, 400.0);
    }
    color += beams(p, w, h, reach, t, jitter);
    // The top of it is full of small air, and the light of the sky goes about in it.
    let sunny = max(dot(w, bent_sun()), 0.0);
    let round = p.z + p.x;
    let air = noise2(vec2<f32>(round * 1.3 - t * 0.25, h * 3.0 + t * 0.3)) * (0.5 + noise2(vec2<f32>(round * 7.0 + t * 0.2, h * 11.0 + t * 0.9)));
    color += vec3<f32>(0.95, 0.80, 0.44) * (0.16 + 0.75 * sunny * sunny) * (0.35 + 1.3 * air) * exp(-h / 0.13);

    // Where it draws itself up the glass it is a lens: the sight is bent through all the sky and
    // the deep within the breadth of a finger.
    let rim = max(0.045, edge * 4.6);
    if (h < rim) {
        let f = h / rim;
        let lens = ceiling(p, w, 0.004, t, pixel, n * (1.0 - f) * (1.0 - f) * 1.9);
        let gold = vec3<f32>(1.55, 1.12, 0.64) * (0.7 + 1.1 * sunny);
        let play = noise2(vec2<f32>(round * 2.7 - t * 0.5, t * 0.7));
        let bright = smoothstep(0.56, 0.36, f);
        let dark = smoothstep(0.42, 0.66, f) * smoothstep(1.0, 0.78, f);
        color = mix(color, lens * 0.55 + gold * (0.28 + 0.95 * play * play), bright);
        color *= 1.0 - 0.62 * dark;
    }
    return vec4<f32>(color, there);
}
"#;
