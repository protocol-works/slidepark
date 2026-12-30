//! The three streams: which way each winds round the bore, and its water.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::super::rail::Rail;
use super::{RIM, on_wall};
use crate::interact::kit::find_all;
use crate::links::meshkit::smooth;

/// Pink, green and blue, as the robes in them.
pub const MANY: usize = 3;
/// Where the water wells up; before that everybody walks.
pub const WELLS: f32 = 28.0;
/// Between where and where one stream becomes three.
const PARTS: (f32, f32) = (WELLS + 4.0, 52.0);
/// Where each is round the bore, in degrees from the floor over the left wall: at first, once they have
/// parted, and at the rim.
const ANGLES: [[f32; 3]; MANY] = [
    [38.0, 38.0, 262.0],
    [38.0, 104.0, 482.0],
    [38.0, 178.0, 566.0],
];
/// Half the width of one, with the wet wall on either side of it.
const HALF: f32 = 1.25;

/// Where stream `k` is at `s`, in radians.
pub fn angle(k: usize, s: f32) -> f32 {
    // Straight from one to the next, and round the corners.
    let raw = |s: f32| {
        let [first, parted, last] = ANGLES[k % MANY];
        if s < PARTS.1 {
            first + (parted - first) * ((s - PARTS.0) / (PARTS.1 - PARTS.0)).clamp(0.0, 1.0)
        } else {
            parted + (last - parted) * ((s - PARTS.1) / (RIM - PARTS.1)).clamp(0.0, 1.0)
        }
    };
    let mean = (-6..=6).map(|n| raw(s + n as f32 * 0.8)).sum::<f32>() / 13.0;
    mean.to_radians()
}

/// A name for everything that has running water in it.
pub const WATER: &str = "spiral-water";

const NOISE_WGSL: &str = r"
fn hash21(p: vec2<f32>) -> f32 {
    let q = fract(vec3<f32>(p.xyx) * 0.1031);
    let r = q + dot(q, q.yzx + 33.33);
    return fract((r.x + r.y) * r.z);
}
fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
";

/// A look that uses noise. Its uniform 0 = (seconds, how much sky there is), as [`Streams::show`] sets it.
pub fn noisy(wgsl: &str) -> ShaderMaterial {
    ShaderMaterial::from_fragment(format!("{NOISE_WGSL}{wgsl}"))
}

/// The water: one sees the tiles through it. `uv` = (metres from the middle of the stream, metres along it).
/// Uniform 1 = (whether it falls, where that begins along it). What is beside the stream is the wet wall.
const WATER_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let time = model.custom[0].x;
    let sky = model.custom[0].y;
    let falls = model.custom[1].x;
    let down = max(in.uv.y - model.custom[1].y, 0.0) * falls;
    let away = scene.camera_pos.xyz - in.world_pos;
    let far = length(away);
    let x = in.uv.x;
    let y = in.uv.y - time * 6.5;
    let near = smoothstep(34.0, 5.0, far);
    let streaks = noise2(vec2<f32>(x * 10.0, y * 0.45)) * 0.6 + noise2(vec2<f32>(x * 24.0 + 5.0, y * 1.0)) * 0.4;
    let swell = noise2(vec2<f32>(x * 2.6 + 9.0, y * 0.7)) - 0.5;
    let n = normalize(normalize(in.world_normal) + 0.35 * vec3<f32>(swell, swell * 0.5, streaks - 0.5));
    let shine = pow(1.0 - clamp(abs(dot(n, away / max(far, 0.01))), 0.0, 1.0), 3.0);
    let wide = 0.62 + 0.14 * noise2(vec2<f32>(y * 0.55, 3.0 + sign(x) * 7.0));
    let inside = wide - abs(x);
    let mirrored = mix(vec3<f32>(0.95, 1.0, 1.0), vec3<f32>(1.0, 0.62, 0.56), sky);
    let dusk = mix(vec3<f32>(1.0), vec3<f32>(0.66, 0.52, 0.64), sky);
    // The wall beside it is wet: darker, and it shines.
    if (inside < 0.0) {
        let wet = smoothstep(-0.50, -0.02, inside) * (1.0 - falls);
        let c = mix(vec3<f32>(0.26, 0.36, 0.37) * dusk, mirrored, clamp(shine * 1.5, 0.0, 1.0));
        return vec4<f32>(c, wet * (0.24 + 0.50 * shine));
    }
    let torn = noise2(vec2<f32>(x * 9.0, y * 1.7));
    let lace = smoothstep(0.24, 0.02, inside) * smoothstep(0.22, 0.58, torn);
    let threads = smoothstep(0.56, 0.80, streaks) * (0.25 + 0.45 * near);
    let foam = clamp(max(lace * 0.92, threads) + falls * 0.45 * smoothstep(0.30, 0.70, streaks), 0.0, 1.0);
    let depth = smoothstep(0.0, 0.30, inside);
    let clear = vec3<f32>(0.20, 0.52, 0.55) * dusk;
    var c = mix(clear, vec3<f32>(0.95, 0.98, 0.97) * dusk, foam);
    c = mix(c, mirrored, shine * 0.6 * (1.0 - foam));
    var alpha = max(0.16 + 0.22 * depth + 0.40 * shine, foam * 0.90);
    // Off the rim it comes apart into threads, and then into nothing.
    let apart = clamp(down / 20.0, 0.0, 1.0);
    alpha *= mix(1.0, smoothstep(0.30 + 0.45 * apart, 0.52 + 0.45 * apart, streaks * 0.7 + torn * 0.3 + 0.12), falls);
    alpha *= 1.0 - smoothstep(0.55, 1.0, apart);
    return vec4<f32>(c, alpha);
}
";

/// The pattern is counted from here, in metres along the ride: near nought it is exact.
pub const MIDST: f32 = 82.0;

/// The streams and what falls off the rim, and whatever else has [`WATER`] in it.
pub struct Streams {
    water: Vec<NodeId>,
}

/// A ribbon of water: for every row its middle, the way to its right and what it lies on.
fn ribbon(rows: &[(Vec3, Vec3, Vec3, f32)], half: f32, across: u16) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for &(at, right, up, along) in rows {
        for i in 0..=across {
            let x = (f32::from(i) / f32::from(across) * 2.0 - 1.0) * half;
            let dome = 0.05 * (1.0 - (x / half).powi(2)).powi(2);
            let normal = (up + right * (0.10 * x / (half * half))).normalize_or(up);
            mesh.vertices.push(Vertex::new(
                (at + right * x + up * dome).to_array(),
                normal.to_array(),
                [x, along - MIDST],
            ));
        }
    }
    let row = across + 1;
    for j in 0..(rows.len() as u16).saturating_sub(1) {
        for i in 0..across {
            let p = j * row + i;
            (mesh.indices).extend([p, p + row, p + 1, p + 1, p + row, p + row + 1]);
        }
    }
    mesh
}

/// Where the water that left the rim in stream `k` is after `t` seconds, and which way it goes.
fn falls(rail: &Rail, k: usize, t: f32) -> (Vec3, Vec3) {
    let (from, inwards) = on_wall(rail, RIM, angle(k, RIM), 0.03);
    let (_, on, ..) = super::axis(rail, RIM);
    let start = on * 5.2 - inwards * 2.6;
    (
        from + start * t - Vec3::Y * (2.6 * t * t),
        start - Vec3::Y * (5.2 * t),
    )
}

impl Streams {
    pub fn new(scene: &mut Scene, rail: &Rail) -> Self {
        let look = |falls: f32| {
            (noisy(WATER_WGSL).transparent())
                .with_uniform(1, [falls, RIM - MIDST, 0.0, 0.0])
                .with_double_sided(true)
        };
        let mut add = |mesh: MeshData, look: ShaderMaterial| {
            scene.add(
                Mesh::from_shader(Geometry::custom(mesh), look)
                    .with_name(WATER)
                    .with_cast_shadow(false)
                    .with_receive_shadow(false)
                    .with_pickable(false),
            );
        };
        for k in 0..MANY {
            // As long as they are one, each lies a hair over the one before it.
            let from = if k == 0 { WELLS } else { PARTS.0 + 1.0 };
            let off = |s: f32| 0.02 + 0.012 * k as f32 * smooth(PARTS.1, PARTS.0, s);
            let many = ((RIM - from) / 0.3) as u32;
            let rows: Vec<_> = (0..=many)
                .map(|n| {
                    let s = from + (RIM - from) * n as f32 / many as f32;
                    let place = |s: f32| on_wall(rail, s, angle(k, s), off(s));
                    let (at, up) = place(s);
                    let on = (place(s + 0.1).0 - place(s - 0.1).0).normalize_or(Vec3::X);
                    (at, on.cross(up).normalize_or(Vec3::Z), up, s)
                })
                .collect();
            add(ribbon(&rows, HALF, 12), look(0.0));
            let rows: Vec<_> = (0..=40)
                .map(|n| {
                    let t = n as f32 * 0.09;
                    let (at, on) = falls(rail, k, t);
                    let (_, inwards) = on_wall(rail, RIM, angle(k, RIM), 0.0);
                    let right = on.cross(inwards).normalize_or(Vec3::X);
                    (
                        at,
                        right,
                        right.cross(on).normalize_or(Vec3::Y),
                        RIM + 6.0 * t,
                    )
                })
                .collect();
            add(ribbon(&rows, HALF, 10), look(1.0));
        }
        let water = find_all(scene, |name| name == WATER);
        Self { water }
    }

    /// At `time`, where one sees so much of the `sky`.
    pub fn show(&self, scene: &mut Scene, sky: f32, time: f32) {
        for node in &self.water {
            if let Some(shader) = scene.shader_mut(*node) {
                // The pattern is as long as it is: it begins again where nobody can tell.
                shader.uniforms[0] = [time % 512.0, sky, 0.0, 0.0];
            }
        }
    }
}

/// Where stream `k` is on the way round, from 0 to one whole turn.
#[cfg(test)]
fn round(k: usize, s: f32) -> f32 {
    angle(k, s).rem_euclid(std::f32::consts::TAU)
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::super::tests::rail;
    use super::*;

    /// They never cross, and there is room for a robe between them.
    #[test]
    fn they_keep_their_order() {
        for n in (PARTS.1 as i32)..=(RIM as i32) {
            let s = n as f32;
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let apart = (round(b, s) - round(a, s)).rem_euclid(TAU).to_degrees();
                assert!((40.0..320.0).contains(&apart), "{a} {b} at {s}: {apart}");
            }
        }
        // None goes round too fast for those in it.
        for k in 0..MANY {
            for n in 160..1150 {
                let s = n as f32 * 0.1;
                let fast = (angle(k, s + 0.1) - angle(k, s)).to_degrees() * 10.0;
                assert!(
                    (-0.1..8.5).contains(&fast),
                    "{k} at {s}: {fast} degrees a metre"
                );
            }
        }
        // Green goes over one, blue passes under one, and everybody has been overhead.
        println!(
            "{:?}",
            [60.0, 77.0, 89.0, 104.0].map(|s| [0, 1, 2].map(|k| round(k, s).to_degrees()))
        );
    }

    #[test]
    fn the_water_keeps_clear_of_the_rider() {
        let rail = rail();
        for k in 0..MANY {
            for n in 0..40 {
                let (at, _) = falls(&rail, k, n as f32 * 0.09);
                for m in (RIM as i32)..(super::super::SHUT as i32) {
                    let far = at.distance(rail.position(m as f32));
                    assert!(far > 2.4, "{k} at {n}: {far} from {m}");
                }
            }
        }
    }
}
