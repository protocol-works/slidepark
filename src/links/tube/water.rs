//! The water in the bottom of the tube: a thin sheet streaming down the flume, drawn out into
//! long streaks by its own speed, mirroring the sky or the glowing wall above it, breaking
//! white behind every joint and along its banks, with a wet margin a little way up both walls.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::rail::Rail;
use super::parts::{frame, outward};

/// Half the arc of the bottom the stream covers, and the arc the wet margin reaches, in radians.
const STREAM: f32 = 0.4;
const FILM: f32 = 0.95;

/// `uv` is metres across the tube from the bottom line and metres along it.
///
/// Uniforms: 0 = direction to the sun; 1 = sunlight colour; 2 = wall colour, `a` = how open
/// the tube is to the sky; 3 = (section length, stream half width, margin reach, how steeply
/// this stretch falls); 4 = the light the foam stands in.
///
/// Nothing here is read from a texture: the ripples are sums of noise at unrelated scales and
/// speeds, so the pattern never repeats.
const WATER_WGSL: &str = r#"
fn hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn step2(edge: f32, v: f32) -> f32 {
    return select(0.0, 1.0, v >= edge);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}

// The height of the sheet at a point, in arbitrary units. Three things are summed: the diamond
// lattice of standing waves a fast shallow flow always carries, which stays where it is; ripples
// sliding downstream; and fine lines drawn out along the flow. `fine` fades the last out where
// they would be smaller than a pixel.
fn sheet(x: f32, s: f32, t: f32, fine: f32) -> f32 {
    let wander = noise(vec2<f32>(x * 1.3 + 9.2, s * 0.31 - t * 0.6)) - 0.5;
    let xs = x + wander * 0.1;
    let patchy = noise(vec2<f32>(x * 2.1 + 4.0, s * 0.8 - t * 0.3));
    // Noise read along both diagonals gives rhombic cells with no period to beat against
    // the pixel grid, which a true lattice of sines does at a distance.
    let da = s * 9.0 + xs * 24.0;
    let db = s * 9.0 - xs * 24.0;
    let cell = noise(vec2<f32>(da, db)) + 0.5 * noise(vec2<f32>(da * 2.3 + 5.0, db * 2.3 + 1.0));
    let standing = (1.0 - abs(cell / 0.75 - 1.0)) * smoothstep(0.3, 0.75, patchy);
    var h = standing * 0.16 * fine;
    h += noise(vec2<f32>(xs * 7.0, s * 1.3 - t * 2.6)) * 0.34;
    h += noise(vec2<f32>(xs * 19.0 + 7.3, s * 3.1 - t * 4.9 + wander)) * 0.2;
    h += noise(vec2<f32>(xs * 70.0, s * 2.2 - t * 5.5)) * 0.15 * fine;
    h += noise(vec2<f32>(xs * 150.0 + 3.0, s * 5.0 - t * 9.0)) * 0.08 * fine * fine;
    return h;
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let x = in.uv.x;
    let s = in.uv.y;
    let step = model.custom[3].x;
    let half = model.custom[3].y;
    let steep = model.custom[3].w;
    // Where the light changes along the way: from `custom[5]` on there is another room overhead.
    let on = clamp(dot(in.world_pos, model.custom[5].xyz) + model.custom[5].w, 0.0, 1.0);
    let open = max(model.custom[2].a, smoothstep(0.0, 1.0, dot(in.world_pos, model.custom[9].xyz) + model.custom[9].w));
    let t = scene.time.x;
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    // How much of the stream one pixel covers decides how fine a ripple may be drawn.
    let pixel = max(fwidth(x), fwidth(s) * 0.3);
    let fine = clamp(1.1 - pixel * 180.0, 0.0, 1.0);

    // The stream's banks wander, and it is deepest down the middle.
    let bank = half * (0.9 + 0.2 * noise(vec2<f32>(s * 0.37, 1.7)) + 0.08 * noise(vec2<f32>(s * 1.9, 5.1)))
        + (noise(vec2<f32>(s * 9.0, 2.3)) - 0.5) * 0.02;
    let stream = smoothstep(bank, bank - 0.012, abs(x));
    let depth = clamp(1.0 - abs(x) / bank, 0.0, 1.0);

    let h = sheet(x, s, t, fine);
    var tilt = vec2<f32>(sheet(x + 0.004, s, t, fine) - h, (sheet(x, s + 0.012, t, fine) - h) * 0.33)
        * (14.0 + 7.0 * steep);
    // A wake stands behind every joint: sharp chevrons that fade downstream.
    let past = fract(s / step) * step;
    let wake = exp(-past * 1.5) * smoothstep(0.0, 0.05, past);
    let phase = past * 34.0 - abs(x) * 26.0 + h * 4.0;
    tilt += vec2<f32>(-sign(x) * 0.16, 0.2) * sin(phase) * wake * fine;
    // Above the stream the wall is only wet: it has a sheen but no waves.
    tilt *= stream;

    let up = normalize(in.world_normal);
    let along = normalize(cross(up, cross(view, up)));
    let across = cross(up, along);
    let n = normalize(up + across * tilt.x + along * tilt.y);
    let ndv = clamp(dot(n, view), 0.0, 1.0);
    let fresnel = 0.03 + 0.97 * pow(1.0 - ndv, 4.0);
    let r = reflect(-view, n);

    // What the water mirrors. In a closed tube: the wall overhead, glowing on its sunward side,
    // and at a glancing angle the bright length of tube ahead. In a flume: the evening sky.
    let sun = normalize(mix(model.custom[0].xyz, model.custom[10].xyz, on));
    let warm = mix(model.custom[1].rgb, model.custom[6].rgb, on);
    let wall = mix(model.custom[2].rgb, model.custom[7].rgb, on);
    let lit = mix(model.custom[4].rgb, model.custom[8].rgb, on);
    let toward = max(dot(r, sun), 0.0);
    let side = clamp(dot(normalize(vec3<f32>(r.x, max(r.y, 0.0), r.z) + vec3<f32>(0.0, 1e-3, 0.0)), sun) * 0.5 + 0.5, 0.0, 1.0);
    let glancing = pow(clamp(1.0 - r.y, 0.0, 1.0), 4.0);
    let tube = (wall * 0.6 + vec3<f32>(0.12)) * lit * (0.25 + 1.3 * side * side) + lit * (wall * 0.4 + warm * 0.35) * glancing;
    let cloud = noise(r.xz / (0.4 + max(r.y, 0.0)) * 1.3 + vec2<f32>(0.3, 0.7));
    let horizon = clamp(1.0 - r.y * 1.45, 0.0, 1.0);
    var sky = mix(vec3<f32>(0.34, 0.33, 0.48), vec3<f32>(1.0, 0.66, 0.40), pow(horizon, 1.35));
    // At the bottom of the sea there is only the light coming down through it.
    sky = mix(sky, mix(vec3<f32>(0.16, 0.42, 0.40), vec3<f32>(0.02, 0.10, 0.13), horizon), model.custom[4].w * (1.0 - on));
    sky = sky * (0.82 + 0.3 * smoothstep(0.4, 0.75, cloud));
    sky = mix(sky, warm * 1.05, pow(toward, 2.2) * 0.35);
    // Soft stretched golden glints along the ripples instead of sharp sub-pixel white dots.
    let facet = noise(vec2<f32>(x * 85.0, s * 22.0 - t * 14.0)) * noise(vec2<f32>(x * 29.0 + 2.0, s * 9.0 - t * 6.0));
    let spark = mix(0.12, smoothstep(0.28, 0.62, facet) * 0.65, fine);
    let glint = warm * (min(pow(toward, 90.0) * 5.0, 0.85) * spark + pow(toward, 18.0) * 0.12) * open;
    // Near its banks a flume's water mirrors its own walls instead.
    let banks = smoothstep(0.45, 1.0, abs(x) / bank + (r.y - 0.5) * -0.3) * 0.7;
    let env = mix(tube, mix(sky, wall * lit * (0.25 + 0.5 * side), banks), open) + glint;

    // Flecks of foam and fallen leaves ride the stream. Each lives in a cell of a grid that
    // slides downstream; the fastest water is in the middle.
    let ride = s - t * 2.0;
    let churn = clamp(wake * 0.9 + smoothstep(0.6, 1.0, abs(x) / bank) * 0.25 + steep * 0.5 + 0.06, 0.0, 1.0);
    // Foam has no shape of its own: it is wherever three unrelated noises all run high, which
    // leaves ragged specks strung out in loose rafts.
    let raft = noise(vec2<f32>(x * 3.1 + 1.0, ride * 0.9));
    let speck = noise(vec2<f32>(x * 65.0, ride * 18.0)) * noise(vec2<f32>(x * 24.0 + 3.0, ride * 7.5 + 1.7));
    let bar = 0.67 - churn * 0.18 - smoothstep(0.55, 0.85, raft) * 0.12;
    let fleck = smoothstep(bar, bar + 0.14, speck) * clamp(1.2 - pixel * 160.0, 0.0, 1.0);
    let lc = vec2<f32>(x * 4.0 + 0.5, (s - t * 1.5) * 1.1);
    let lid = floor(lc);
    let turn = hash(lid + vec2<f32>(5.0, 1.0)) * 6.283;
    let lq = (fract(lc) - vec2<f32>(0.3) - 0.4 * vec2<f32>(hash(lid), hash(lid + vec2<f32>(2.0, 8.0)))) * vec2<f32>(0.25, 0.9);
    let lr = vec2<f32>(lq.x * cos(turn) + lq.y * sin(turn), -lq.x * sin(turn) + lq.y * cos(turn));
    // A pointed oval about seven centimetres long, with a midrib.
    let oval = length(lr * vec2<f32>(1.0, 2.1)) + abs(lr.x) * 0.35;
    let leaf = smoothstep(0.036, 0.033, oval) * step2(0.62, hash(lid + vec2<f32>(3.0, 3.0))) * stream;
    let hue = hash(lid + vec2<f32>(9.0, 4.0));
    let leaf_color = mix(vec3<f32>(0.3, 0.13, 0.03), vec3<f32>(0.42, 0.3, 0.05), hue)
        * (0.75 + 0.5 * smoothstep(0.003, 0.0, abs(lr.y))) * lit;

    // The water is clear and a finger deep: the bed shows through it, darkened and wet, and
    // what shows of the water itself is its reflections.
    let body = vec3<f32>(0.03, 0.04, 0.025) * lit;
    let body_alpha = (0.12 + 0.24 * depth) * (1.0 - fresnel);
    var color = body * body_alpha + env * fresnel;
    var alpha = body_alpha + fresnel;
    let foam = clamp(fleck + smoothstep(0.55, 0.9, h) * churn * 0.5, 0.0, 1.0) * stream * 0.52;
    color = mix(color, lit * vec3<f32>(0.78, 0.74, 0.68), foam);
    alpha = mix(alpha, 1.0, foam);
    color = mix(color, leaf_color, leaf);
    alpha = mix(alpha, 1.0, leaf);

    // The wet margin: the wall darkened in tongues, each bank with its own, and a sheen on it. It
    // ends before the mesh does, which would cut it off along a ruler, and dries out upwards.
    let shore = s + select(0.0, 43.7, x > 0.0);
    let tongue = 0.44 + 0.32 * noise(vec2<f32>(shore * 0.9, 3.3)) + 0.13 * noise(vec2<f32>(shore * 6.0, 8.1)) + 0.04 * noise(vec2<f32>(shore * 31.0, 1.0));
    let reach = model.custom[3].z * tongue + (noise(vec2<f32>(x * 38.0, shore * 30.0)) - 0.5) * 0.02;
    let wet = smoothstep(reach, reach - 0.045, abs(x)) * mix(0.72, 1.0, smoothstep(reach, reach * 0.45, abs(x)));
    let film = min(env - glint, vec3<f32>(0.55)) * fresnel * 0.3;
    let film_alpha = wet * (0.3 + fresnel * 0.3);
    let out_alpha = mix(film_alpha, alpha, stream);
    let out_color = mix(film, color, stream) / max(out_alpha, 1e-3);
    return vec4<f32>(out_color, clamp(out_alpha, 0.0, 1.0));
}
"#;

/// The surface between `from` and `to`: flat across the stream, then up the wall as a film.
fn surface(rail: &Rail, from: f32, to: f32, radius: f32) -> MeshData {
    const ACROSS: u32 = 14;
    let rings = (((to - from) / 0.3).ceil() as u32).clamp(1, 400);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..=rings {
        let s = from + (to - from) * (i as f32 / rings as f32);
        let (center, right, up) = frame(rail, s);
        for k in 0..=ACROSS {
            let phi = (k as f32 / ACROSS as f32 * 2.0 - 1.0) * FILM;
            let out = outward(right, up, phi);
            // Level across the stream, a few millimetres off the wall above it.
            let lift = 0.005 + (phi.cos() - STREAM.cos()).max(0.0) * radius * 0.8;
            let p = center + out * (radius - lift);
            let n = if phi.abs() < STREAM { up } else { -out };
            mesh.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), [phi * radius, s]));
        }
    }
    let stride = (ACROSS + 1) as u16;
    for i in 0..rings as u16 {
        for k in 0..ACROSS as u16 {
            let (a, b) = (i * stride + k, i * stride + k + 1);
            let (c, d) = (a + stride, b + stride);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    mesh
}

/// What the shader needs to know about the tube.
pub(super) struct WaterLook {
    pub radius: f32,
    pub section_len: f32,
    pub sun_dir: Vec3,
    /// Sunlight, linear.
    pub warm: [f32; 3],
    /// Whether what the open stretches mirror is the sea instead of the evening sky.
    pub sunken: bool,
}

/// Adds the water along `rail`. `runs` lists stretches `(from, to, wall colour, open)` that
/// look alike; each becomes a mesh or two.
pub(super) fn add_water(
    scene: &mut Scene,
    rail: &Rail,
    look: &WaterLook,
    runs: &[(f32, f32, [f32; 3], bool)],
) {
    let sun = look.sun_dir.normalize_or(Vec3::Y);
    for &(from, to, wall, open) in runs {
        // The light foam stands in: daylight in a flume, the wall's glow in a closed tube.
        let lit = if open && look.sunken {
            [0.5, 0.78, 0.72]
        } else if open {
            [1.0, 0.9, 0.78]
        } else {
            [
                0.3 + wall[0] * 0.45,
                0.3 + wall[1] * 0.45,
                0.28 + wall[2] * 0.45,
            ]
        };
        // Long runs are cut up so each mesh stays small and sorts well, and so each can be as
        // rough as the fall it is on.
        let pieces = ((to - from) / 9.0).ceil().max(1.0) as u32;
        for i in 0..pieces {
            let (a, b) = (
                from + (to - from) * i as f32 / pieces as f32,
                from + (to - from) * (i + 1) as f32 / pieces as f32,
            );
            let fall = (frame(rail, a).0.y - frame(rail, b).0.y) / (b - a).max(0.1);
            let steep = ((fall - 0.12) / 0.4).clamp(0.0, 1.0);
            let shader = ShaderMaterial::from_fragment(WATER_WGSL)
                .with_uniform(0, [sun.x, sun.y, sun.z, 0.0])
                .with_uniform(1, [look.warm[0], look.warm[1], look.warm[2], 0.0])
                .with_uniform(2, [wall[0], wall[1], wall[2], f32::from(open)])
                .with_uniform(
                    3,
                    [
                        look.section_len,
                        STREAM * look.radius * 0.97,
                        FILM * look.radius,
                        steep,
                    ],
                )
                .with_uniform(4, [lit[0], lit[1], lit[2], f32::from(look.sunken)])
                .with_double_sided(true)
                .with_depth_write(false)
                .transparent();
            scene.add(
                Mesh::new(
                    Geometry::custom(surface(rail, a, b, look.radius)),
                    StandardMaterial::default(),
                )
                .with_shader(shader)
                .with_name("tube-water")
                .with_cast_shadow(false),
            );
        }
    }
}
