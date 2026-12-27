//! The way into her: from her lips over her tongue into her throat. The room has it as far as the plane in which one
//! sees the ride through her, the ride has it from there on, and both ask here for its shape and its skin, so that
//! nobody sees where the one goes over into the other.
//!
//! All of it is told from the middle of that plane: `x` metres down her throat (before the plane: less than nothing),
//! `y` up and `z` to the right of whoever goes in. The ride falls by a tenth there.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::super::plan::{self, JAW, SIZE};
use super::super::super::state::Sky;
use super::super::{hash, unseen};
use super::skins::WITHIN_WGSL;
use super::stream::{self, Bed};
use crate::portal::hole::Shows;
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::zone::Gap;
use crate::zones::whale::body;

/// How wide her throat is to either side of the ride, how high over it and how far down to her tongue.
const WIDE: f32 = 2.15;
const HIGH: f32 = 2.25;
const LOW: f32 = 1.16;
/// Where the folds stand that go round her throat, and how far they reach into it.
const ARCHES: [(f32, f32); 3] = [(-2.4, 0.52), (1.3, 0.50), (6.4, 0.55)];
/// How far before the plane her tongue ends, under the end of the jetty, and where the water comes up on it.
const TIP: f32 = -8.2;
const SPRINGS: f32 = -7.0;

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Soft lumps about one unit across, `0.0..1.0`.
fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let at = |dx: f32, dy: f32| {
        let (i, j) = ((fx + dx) as i32, (fy + dy) as i32);
        hash(
            (i.wrapping_mul(157) ^ j.wrapping_mul(7919)) as u32,
            930 + seed,
        )
    };
    let (u, v) = (smooth(0.0, 1.0, x - fx), smooth(0.0, 1.0, y - fy));
    let mix = |a: f32, b: f32, k: f32| a + (b - a) * k;
    mix(
        mix(at(0.0, 0.0), at(1.0, 0.0), u),
        mix(at(0.0, 1.0), at(1.0, 1.0), u),
        v,
    )
}

/// How far her tongue and the water on it lie lower before the plane than the ride does: under the end of the jetty.
fn dips(x: f32) -> f32 {
    0.42 * (1.0 - smooth(-7.0, -1.5, x))
}

/// How much the ride falls with every metre here.
pub const FALLS: f32 = 0.1;

/// A place on her throat `x` metres down it and `a` round from above, from the ride there: up and to the right.
pub fn ring(x: f32, a: f32) -> Vec2 {
    let (sin, cos) = a.sin_cos();
    // It gets wider the further down one is.
    let wider = 1.0 + 0.55 * smooth(0.5, 9.0, x);
    let round = Vec2::new(
        if cos > 0.0 {
            HIGH * wider * cos
        } else {
            -LOW * (-cos).powf(0.62)
        },
        -WIDE * wider * sin,
    );
    // Folds along her, as in the throat of a whale, which wander, run out and are never two the same.
    let sway = noise(x * 0.17, 2.0 * cos + 1.5 * sin + 6.0, 5);
    let pleat = (a * 5.0 + 3.4 * sway).sin().powi(2)
        * smooth(0.25, 0.75, noise(x * 0.24 + 4.0, a.sin() * 2.0 + 9.0, 6));
    let slack = noise(x * 0.55 + 1.7 * sin, 2.0 * cos + 1.6 * sin + 9.0, 7) - 0.5;
    let over = smooth(-0.55, 0.25, cos);
    let arch: f32 = (ARCHES.iter().enumerate())
        .map(|(k, (at, reach))| {
            let k = k as f32;
            // Each comes in from one side more than from the other, and stands askew.
            let lean = 0.9 * (a + 1.9 * k).cos()
                + 0.9 * (noise(a.cos() * 1.6 + k, a.sin() * 1.6 + 7.0, 8) - 0.5);
            let off = (x - at - lean) / (0.80 + 0.25 * (a - k).sin());
            let much = 0.30 + 0.70 * (0.5 + 0.5 * (a + 2.3 * k + 0.6).cos());
            reach * much * (-off * off).exp()
        })
        .sum();
    let inward = (0.22 * pleat + 0.34 * slack) * (0.30 + 0.70 * over) + arch * over;
    let out = Vec2::new(round.x / (HIGH * HIGH), round.y / (WIDE * WIDE)).normalize_or(Vec2::X);
    round - out * inward
}

/// A place on her skin, `deep` metres within it, with her mouth open at the jetty, in the room.
fn posed(s: f32, a: f32, deep: f32) -> Vec3 {
    let own = body::skin(s, a) - body::normal(s, a) * (deep / SIZE);
    // As in `JAW_WGSL`.
    let under = a.rem_euclid(TAU).min(TAU - a.rem_euclid(TAU)) - body::mouth(s);
    let cheek = (s - body::CORNER).max(0.0) * 9.0;
    // Her cheek is stretched between them, or there would be a tear in it.
    let low = smooth(-0.40, 0.40 + cheek, under);
    let corner = body::CORNER;
    let angle = -JAW * low * smooth(corner + 0.115, corner - 0.040, s);
    let hinge = plan::hinge();
    plan::moored().place(hinge + Quat::from_rotation_x(angle) * (own - hinge))
}

/// Carries a place of the room to where it is told from here, and back again.
fn told(gap: &Gap, at: Vec3) -> Vec3 {
    let off = at - gap.middle;
    Vec3::new(
        off.dot(gap.through),
        off.y,
        off.dot(gap.through.cross(Vec3::Y)),
    )
}

/// Her mouth from the plane out to her lips: the walls go over into her skin, and her tongue comes out under the
/// jetty. `uv.x` = how much of it there is. The first has all of what is solid, the second what fades into her skin: the
/// one has to be there before the water that lies on it, the other after what is behind it.
pub fn mouth() -> [MeshData; 2] {
    const ROUND: u16 = 200;
    const ALONG: u16 = 96;
    let gap = plan::gullet();
    // How far along her the plane is.
    let from = body::skin(body::CORNER, 0.0).z;
    let hinge = told(&gap, plan::moored().place(Vec3::Z * from)).x;
    let at = |x: f32, a: f32| {
        let off = ring(x, a);
        let near = Vec3::new(x, off.x - FALLS * x, off.y);
        let open = smooth(-0.1, -5.6, x);
        if open <= 0.0 {
            return (near, 1.0);
        }
        let tongue = smooth(-0.25, -0.78, a.cos());
        let s = (body::CORNER + (x - hinge) / (body::LENGTH * SIZE)).max(0.02);
        // Without the creases of her lips.
        let wall = (-2..=2)
            .map(|k| posed(s, a + 0.11 * k as f32, 0.16))
            .sum::<Vec3>()
            / 5.0;
        let wall = told(&gap, wall);
        let wall = wall.with_x(wall.x + (x - wall.x) * 0.6);
        // It is broad, and goes down at its tip.
        let tip = smooth(TIP + 2.6, TIP, x);
        let flat = Vec3::new(
            x,
            near.y - dips(x) - 2.6 * tip * tip,
            near.z * (1.0 + 0.25 * open - 0.45 * tip),
        );
        let there = near.lerp(wall.lerp(flat, tongue), open);
        (there, 1.0 - smooth(-3.0, -5.6, x) * (1.0 - tongue))
    };
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..=ALONG {
        let k = f32::from(i) / f32::from(ALONG);
        let x = TIP * (0.45 * k + 0.55 * k * k);
        for j in 0..=ROUND {
            let a = f32::from(j) / f32::from(ROUND) * TAU;
            let (p, there) = at(x, a);
            let along = at((x + 0.02).min(0.0), a).0 - at(x - 0.02, a).0;
            let round = at(x, a + 0.012).0 - at(x, a - 0.012).0;
            let n = along.cross(round).normalize_or(Vec3::Y);
            (mesh.vertices).push(Vertex::new(p.to_array(), n.to_array(), [there, 0.0]));
        }
    }
    let across = ROUND + 1;
    let mut fades = Vec::new();
    for i in 0..ALONG {
        for j in 0..ROUND {
            let a = i * across + j;
            let corners = [a, a + 1, a + across, a + across + 1];
            let [a, b, c, d] = corners;
            let solid = (corners.iter()).all(|k| mesh.vertices[usize::from(*k)].uv[0] > 0.999);
            let part = if solid { &mut mesh.indices } else { &mut fades };
            part.extend([a, c, b, b, c, d]);
        }
    }
    let fades = MeshData::new(mesh.vertices.clone(), fades);
    [mesh, fades]
}

/// The water on her tongue before the plane: it comes up from under the end of the jetty.
pub fn wells(x: f32) -> Bed {
    let up = smooth(SPRINGS, SPRINGS + 2.2, x);
    Bed {
        middle: Vec3::new(
            x,
            -FALLS * x - stream::UNDER - dips(x) - 0.25 * (1.0 - up),
            0.0,
        ),
        right: Vec3::Z,
        up: Vec3::Y,
        half: 1.92,
        thick: 0.10,
    }
}

/// From where to where that is.
pub const WELLS: (f32, f32) = (SPRINGS, 0.0);

/// Her skin from her lips to where her heart lights it. Needs `COMMON_WGSL` and [`WITHIN_WGSL`]. `p`, `n` and `v` are
/// told as everything here is; `beat` is how brightly her heart shines, `t` seconds.
pub const GULLET_WGSL: &str = r#"
const HEART_IS = vec3<f32>(40.3, -1.6, 1.9);
fn rough(p: vec3<f32>) -> vec3<f32> { return vec3<f32>(noise3(p), noise3(p + 5.3), noise3(p + 9.1)) - 0.5; }
fn gullet(p: vec3<f32>, n0: vec3<f32>, v: vec3<f32>, far: f32, t: f32, beats: f32) -> vec3<f32> {
    let d = p.x;
    let beat = mix(0.5, beats, smoothstep(1.0, 7.0, d));
    let high = p.y + 0.1 * d;
    // How far a fold stands out of the wall.
    let wider = 1.0 + 0.55 * smoothstep(0.5, 9.0, d);
    let q = vec2<f32>(p.z / 2.15, max(high, 0.0) / 2.25) / wider;
    let crest = clamp((1.0 - length(q)) * 2.6, 0.0, 1.0) * smoothstep(-0.6, 0.4, high);
    let hand = smoothstep(20.0, 5.0, far);
    let finger = smoothstep(6.0, 1.5, far);
    let long = vec3<f32>(0.45, 1.0, 1.0);
    let g0 = noise3(p * long * 0.9 + 3.0);
    let g1 = noise3(p * long * 3.6);
    let g2 = noise3(p * long * 13.0);
    var g3 = 0.5;
    if (finger > 0.0) { g3 = noise3(p * 47.0); }
    let swells = rough(p * long * 1.6);
    var grain = vec3<f32>(0.0);
    if (hand > 0.0) { grain = rough(p * long * 8.0) * 0.16 * hand; }
    if (finger > 0.0) { grain += rough(p * vec3<f32>(9.0, 24.0, 24.0)) * 0.12 * finger; }
    let n = normalize(n0 + swells * 0.34 + grain);
    // At her lips she is the colour of the night, and the deeper one goes the warmer.
    let k = smoothstep(-4.6, 3.5, d + (g0 - 0.5) * 2.4);
    let deep = smoothstep(2.0, 12.0, d);
    var skin = mix(vec3<f32>(0.120, 0.125, 0.300), vec3<f32>(0.260, 0.070, 0.150), k);
    skin = mix(skin, vec3<f32>(0.230, 0.040, 0.050), deep);
    skin *= (0.78 + 0.44 * g0) * (0.84 + 0.32 * g1) * (1.0 + 0.45 * (g2 - 0.5) * hand + 0.40 * (g3 - 0.5) * finger);
    // Pale where it is stretched over a fold, dark in the creases.
    skin *= 0.70 + 0.42 * crest;
    // Vessels under the skin, which run along her and branch.
    let turn = atan2(p.z, high + 0.4);
    let warp = vec2<f32>(turn * 2.6 + (g0 - 0.5) * 1.1, d * 0.34 + (g1 - 0.5) * 0.4);
    let wide = 1.0 - abs(noise2(warp * vec2<f32>(1.0, 0.55) + 3.0) * 2.0 - 1.0);
    let small = 1.0 - abs(noise2(warp * vec2<f32>(3.1, 1.7) + 11.0) * 2.0 - 1.0);
    let vein = (smoothstep(0.86, 1.0, wide) + 0.5 * smoothstep(0.88, 1.0, small) * hand) * smoothstep(0.35, 0.65, noise2(warp * 0.8 + 20.0));
    skin = mix(skin, skin * vec3<f32>(0.70, 0.48, 0.70), clamp(vein, 0.0, 1.0) * 0.55);

    // The night comes in between her lips; the lamps of the jetty are in it.
    let out = normalize(vec3<f32>(-1.0, 0.30, 0.0));
    let night = exp(-max(d + 4.0, 0.0) / 6.0);
    var c = skin * vec3<f32>(0.72, 0.74, 1.05) * night * (0.30 + 0.95 * max(dot(n, out), 0.0));
    c += skin * vec3<f32>(0.42, 0.36, 0.78) * 0.10;
    // Her heart, far down: on whatever looks that way, and through every fold that stands before it.
    let to = HEART_IS - p;
    let way = normalize(to);
    let glow = (0.40 + 0.75 * beat) * mix(0.30, 1.0, smoothstep(-5.0, 9.0, d));
    let facing = dot(n, way);
    c += skin * vec3<f32>(1.00, 0.47, 0.25) * pow(max(facing * 0.6 + 0.4, 0.0), 1.6) * glow * 1.35;
    c += vec3<f32>(0.62, 0.115, 0.055) * (0.12 + 0.88 * crest) * pow(1.0 - abs(dot(n0, v)), 1.4) * glow * 0.34 * k;
    c += vec3<f32>(0.90, 0.17, 0.09) * clamp(vein, 0.0, 1.0) * crest * glow * 0.09 * k;
    // The water lights what is over it, and its swell runs along there.
    let over = max(high + 0.85, 0.0);
    let threads = net(vec2<f32>(d * 1.9 - t * 0.35, p.z * 2.3 + high * 1.9), t * 0.7) * smoothstep(0.0, 1.6, abs(d)) + 0.25 * smoothstep(1.6, 0.0, abs(d));
    c += skin * vec3<f32>(0.60, 1.55, 1.75) * exp(-over * 1.5) * (0.30 + 0.60 * min(threads, 0.8)) * smoothstep(-7.0, -3.5, d);
    // It is wet.
    let r = reflect(v, n);
    let r0 = reflect(v, normalize(n0 + swells * 0.30));
    let drops = mix(0.14, smoothstep(0.25, 0.95, noise3(p * vec3<f32>(7.0, 21.0, 21.0) + 2.0)), finger);
    c += vec3<f32>(1.0, 0.60, 0.38) * (pow(max(dot(r0, way), 0.0), 7.0) * 0.050 + pow(max(dot(r, way), 0.0), 26.0) * 0.10 * drops) * glow;
    c += vec3<f32>(0.60, 0.68, 1.0) * (pow(max(dot(r0, out), 0.0), 8.0) * 0.06 + pow(max(dot(r, out), 0.0), 26.0) * 0.11 * drops) * night;
    c += vec3<f32>(0.35, 0.80, 0.95) * pow(max(-r.y, 0.0), 6.0) * exp(-over * 0.8) * 0.06;
    return c;
}
"#;

/// Her mouth, in the room or in the ride. Uniform 0 = (seconds, how brightly her heart shines, how much of it there
/// is), 1 = the middle of the plane, 2 = the way through it.
const MOUTH_WGSL: &str = r#"
fn told(d: vec3<f32>) -> vec3<f32> {
    let on = model.custom[2].xyz;
    return vec3<f32>(dot(d, on), d.y, dot(d, cross(on, vec3<f32>(0.0, 1.0, 0.0))));
}
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let on = model.custom[2].xyz;
    let aside = cross(on, vec3<f32>(0.0, 1.0, 0.0));
    let at = model.custom[1].xyz + on * v.pos.x + vec3<f32>(0.0, v.pos.y, 0.0) + aside * v.pos.z;
    let n = unpacked(v.normal_oct);
    return shown(at, on * n.x + vec3<f32>(0.0, n.y, 0.0) + aside * n.z, v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let away = in.world_pos - scene.camera_pos.xyz;
    let far = length(away);
    let v = told(away / max(far, 0.01));
    var n = told(normalize(in.world_normal));
    if (dot(n, v) > 0.0) { n = -n; }
    let how = model.custom[0];
    let p = told(in.world_pos - model.custom[1].xyz);
    let torn = noise3(p * 1.7) * 0.6 + noise3(p * 5.0) * 0.4;
    let there = smoothstep(0.0, 1.0, clamp(in.uv.x * 1.5 - 0.5 * torn, 0.0, 1.0)) * how.z;
    if (there < 0.004) { discard; }
    return vec4<f32>(gullet(p, n, v, far, how.x, how.y), there);
}
"#;

/// Hangs [`mouth`] in `scene`, where the plane has its middle at `middle` and is gone through along `through`.
pub fn hang(scene: &mut Scene, middle: Vec3, through: Vec3) -> [NodeId; 2] {
    let look = ShaderMaterial::new(
        [
            MODULE_WGSL,
            COMMON_WGSL,
            WITHIN_WGSL,
            GULLET_WGSL,
            MOUTH_WGSL,
        ]
        .concat(),
    )
    .with_double_sided(true)
    .with_uniform(0, [0.0, 0.5, 1.0, 0.0])
    .with_uniform(1, middle.extend(0.0).to_array())
    .with_uniform(2, through.extend(0.0).to_array());
    let fades = look.clone().transparent().with_depth_write(true);
    let [solid, thin] = mouth().map(Geometry::custom);
    [(solid, look), (thin, fades)].map(|(mesh, look)| scene.add(unseen(mesh, look, "her-mouth")))
}

/// Her mouth and the water in it, in the room.
pub struct Gullet {
    mouth: [NodeId; 2],
    water: NodeId,
}

impl Gullet {
    pub fn new(scene: &mut Scene) -> Self {
        let gap = plan::gullet();
        let mouth = hang(scene, gap.middle, gap.through);
        let turn = Quat::from_rotation_y((-gap.through.z).atan2(gap.through.x));
        let place = |bed: Bed| Bed {
            middle: gap.middle + turn * bed.middle,
            right: turn * bed.right,
            ..bed
        };
        let water = stream::ribbon(WELLS.0, WELLS.1, |x| place(wells(x)));
        let heart = gap.middle + turn * HEART;
        let look = stream::look(WELLS.0, heart, [1.0e3, 1.0e3, 1.0e3, WELLS.0]);
        let water = scene.add(unseen(Geometry::custom(water), look, "her-water"));
        Self { mouth, water }
    }

    pub fn show(&self, scene: &mut Scene, time: f32, sky: &Sky) {
        let there = match sky.show.gullet() {
            Shows::Ride(much) => much,
            _ => 0.0,
        };
        for node in self.mouth {
            scene.set_visible(node, there > 0.0);
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0] = [time, 0.5, there, 0.0];
            }
        }
        scene.set_visible(self.water, there > 0.0);
        if let Some(shader) = scene.shader_mut(self.water) {
            shader.uniforms[0] = [time, WELLS.0, 0.5, there];
        }
    }
}

/// Where her heart hangs, for what is lit by it.
const HEART: Vec3 = Vec3::new(40.3, -1.6, 1.9);

const _: () = assert!(LOW > stream::UNDER, "the water is over her tongue");
