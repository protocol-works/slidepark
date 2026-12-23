//! Her bones: gilded ribs like the arches of a church and a spine over them, seen through her skin of
//! glass. They swim as she does.

use std::f32::consts::PI;

use relic::core::Vertex;
use relic::prelude::*;

use crate::interact::kit::Parts;
use crate::zones::whale::body;

/// Pairs of ribs, and how far apart they are along her, of her length.
const PAIRS: u32 = 19;
const FIRST: f32 = 0.275;
const APART: f32 = 0.0255;

/// Uniform 0 as everywhere on her, 4 = seconds of the room, 5 = (how much of her is sea, `1.0` or
/// `0.0`).
pub const BONES_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let phase = seconds() * model.custom[10].x;
    let at = placed(bowed(vec4<f32>(v.pos, 1.0), v.pos.z, phase));
    let n = turned(bowed(vec4<f32>(unpacked(v.normal_oct), 0.0), v.pos.z, phase));
    var out = shown(at, n, vec2<f32>(v.pos.z, v.uv.y));
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let n = normalize(in.world_normal);
    let wet = model.custom[5].x;
    let g = model.custom[0].z;
    let front = mix(-8.6, 11.5, g);
    if (wet < 0.5 && in.uv.x > front) { discard; }
    let r = reflect(-view, n);
    let gold = vec3<f32>(1.0, 0.58, 0.20);
    let worn = 0.75 + 0.25 * noise2(vec2<f32>(in.uv.x * 9.0, in.uv.y * 14.0));
    // The light above her, the lamp of stars that she is, and what stands in the metal.
    var c = gold * worn * (0.10 + 0.55 * clamp(n.y * 0.6 + 0.4, 0.0, 1.0));
    c += gold * pow(max(r.y, 0.0), 3.0) * 1.1 + vec3<f32>(1.0, 0.85, 0.60) * pow(max(dot(r, normalize(vec3<f32>(0.25, 0.93, -0.26))), 0.0), 24.0) * 1.6;
    c += vec3<f32>(0.45, 0.20, 0.75) * pow(1.0 - max(dot(n, view), 0.0), 3.0) * 0.55;
    let brink = exp(-pow((in.uv.x - front) / 0.5, 2.0)) * step(0.001, g) * step(g, 0.999) * (1.0 - wet);
    c += vec3<f32>(0.75, 0.80, 1.0) * brink * 1.2;
    let keep = exp(-far * 0.45 * 0.021 * wet);
    let sea = vec3<f32>(0.010, 0.085, 0.120);
    return vec4<f32>(mix(sea, c, keep), 1.0);
}
"#;

/// The ribs and the spine, in her own space.
pub fn bones() -> MeshData {
    const PIECES: u32 = 30;
    let mut parts = Parts::new();
    for k in 0..PAIRS {
        let s = FIRST + APART * k as f32;
        let share = k as f32 / (PAIRS - 1) as f32;
        // The longest are behind her shoulders.
        let reach = 2.62 - 0.95 * share * share;
        let stout = 0.062 - 0.020 * share;
        for side in [-1.0, 1.0] {
            let line: Vec<Vec3> = (0..=PIECES)
                .map(|i| {
                    let t = i as f32 / PIECES as f32;
                    let a = 0.04 + (reach - 0.04) * t;
                    let on = body::skin(s + 0.022 * (t * 2.0).sin(), a);
                    let p = on - body::normal(s, a) * (0.17 + 0.05 * t);
                    p.with_x(p.x.abs() * side)
                })
                .collect();
            let thick = |t: f32| stout * (1.0 - 0.72 * t.powf(1.5)) * (1.0 + 0.12 * (t * PI).sin());
            parts.add(&horn(&line, 9, thick), Mat4::IDENTITY);
        }
    }
    // One bone to every half rib, each with a wing up and one to either side.
    let bones = (0.62 / APART * 2.0) as u32;
    for k in 0..bones {
        let s = 0.235 + APART * 0.5 * k as f32;
        let small = 1.0 - 0.55 * (k as f32 / bones as f32);
        let at = body::skin(s, 0.0) - Vec3::Y * 0.22 * small.max(0.6);
        let way = (body::skin(s + 0.01, 0.0) - body::skin(s - 0.01, 0.0)).normalize_or(Vec3::Z);
        let turn = Quat::from_rotation_arc(Vec3::Y, way);
        let size = 0.105 * small;
        let neck = [(1.0, -0.90), (0.72, -0.30), (0.72, 0.35), (1.0, 0.90)]
            .map(|(r, y)| (r * size, y * size));
        parts.turned(&neck, 12, at, turn);
        for (out, long) in [(Vec3::X, 2.6), (Vec3::NEG_X, 2.6), (Vec3::Y, 1.5)] {
            parts.cone(at, at + out * size * long, size * 0.42, size * 0.14, 7);
        }
    }
    parts.mesh()
}

/// A horn: a bar of `sides` sides through `points`, as thick at each as `thick` says, `0.0..=1.0` along.
pub fn horn(points: &[Vec3], sides: u16, thick: impl Fn(f32) -> f32) -> MeshData {
    let last = points.len().saturating_sub(1);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut across = Vec3::X;
    let mut along = 0.0;
    for (i, at) in points.iter().enumerate() {
        let way = (points[(i + 1).min(last)] - points[i.saturating_sub(1)]).normalize_or(Vec3::Y);
        // Carried on from the last ring, so that it does not twist.
        across = (across - way * across.dot(way)).normalize_or(way.any_orthonormal_vector());
        let over = way.cross(across);
        let r = thick(i as f32 / last.max(1) as f32);
        for k in 0..=sides {
            let a = f32::from(k) / f32::from(sides) * std::f32::consts::TAU;
            let out = across * a.cos() + over * a.sin();
            let uv = [a * r, along];
            (mesh.vertices).push(Vertex::new((*at + out * r).to_array(), out.to_array(), uv));
        }
        if i < last {
            along += at.distance(points[i + 1]);
            let a = i as u16 * (sides + 1);
            for k in a..a + sides {
                let next = k + sides + 1;
                mesh.indices.extend([k, k + 1, next, k + 1, next + 1, next]);
            }
        }
    }
    mesh
}
