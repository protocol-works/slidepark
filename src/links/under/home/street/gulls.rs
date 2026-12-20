//! Gulls on the lamps of the front. They sit there under water as they do over it, look at whoever
//! comes by, and at the last moment each thinks better of it and goes.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::Passage;
use super::super::evening::put;
use super::{ARM, KERB, LAMPS, road, street};
use crate::interact::kit::Parts;
use crate::links::rail::Rail;

/// Which lamps have one, as metres from the first window and the side; which of the two arms it
/// sits on; and how many metres before it the rider is when it leaves.
const PERCHES: [(f32, f32, f32, f32); 6] = [
    (22.5, -1.0, 1.0, 7.5),
    (40.5, 1.0, -1.0, 9.0),
    (49.5, -1.0, 1.0, 10.5),
    (58.5, 1.0, -1.0, 13.0),
    (58.5, 1.0, 1.0, 11.0),
    (67.5, -1.0, 1.0, 12.0),
];

/// `uv.x` = the part: 0 body, 1 grey, 2 black, 3 beak and feet; plus 10 for a wing, whose `uv.y` is
/// how far out along it a point is. The bird faces `+Z` and its feet are at the origin.
///
/// Uniform 7 = its perch, `w` = how far the rider is past the first window when it leaves; 8 = the
/// way it goes, `w` = its own time.
const GULL_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = scene.time.x + model.custom[8].w;
    let gone = max(ridden(scene.camera_pos.xyz) - model.custom[7].w, 0.0);
    let off = smoothstep(0.0, 1.6, gone);
    let wing = step(5.0, v.uv.x);
    let out = v.uv.y * wing;
    var p = v.pos;
    var n = unpacked(v.normal_oct);
    // Folded along its back, or spread and beating: the hand bends after the arm.
    let side = sign(p.x);
    let beat = sin(gone * 2.1) * (1.0 - 0.6 * smoothstep(9.0, 16.0, gone));
    let hand = sin(gone * 2.1 - 0.9) * (1.0 - 0.6 * smoothstep(9.0, 16.0, gone));
    if (wing > 0.5) {
        let arm = min(out, 0.45);
        let rest = max(out - 0.45, 0.0);
        let a = 0.62 * beat + 0.16;
        let b = a + 0.55 * hand - 0.22;
        let chord = p.z;
        let spread = vec3<f32>(side * (0.055 + arm * 0.62 * cos(a) + rest * 0.62 * cos(b)), 0.175 + arm * 0.62 * sin(a) + rest * 0.62 * sin(b), chord - 0.10 * rest);
        let fold = vec3<f32>(side * (0.078 - 0.055 * out), 0.165 + 0.018 * (1.0 - out) + chord * 0.30, 0.055 - 0.36 * out + chord * 0.35);
        p = mix(fold, spread, off);
        n = normalize(mix(vec3<f32>(side * 0.9, 0.5, 0.0), vec3<f32>(-side * sin(b) * step(0.45, out) - side * sin(a) * step(out, 0.45), 1.0, 0.0), off));
    } else if (p.y > 0.205 && off < 1.0) {
        // It turns its head.
        let a = (0.9 * sin(t * 0.43) + 0.5 * sin(t * 1.13)) * (1.0 - off);
        let h = vec2<f32>(p.x, p.z - 0.085);
        p = vec3<f32>(h.x * cos(a) + h.y * sin(a), p.y, 0.085 - h.x * sin(a) + h.y * cos(a));
        n = vec3<f32>(n.x * cos(a) + n.z * sin(a), n.y, -n.x * sin(a) + n.z * cos(a));
    }
    // Legs tuck up.
    if (p.y < 0.075) { p = mix(p, vec3<f32>(p.x, 0.095, p.z - 0.09), off); }
    // It drops off the arm, then climbs, leaning into the turn.
    let way = normalize(vec3<f32>(model.custom[8].x, 0.0, model.custom[8].z));
    let turn = atan2(way.x, way.z);
    let lean = 0.35 * off * sin(gone * 0.16);
    p = vec3<f32>(p.x * cos(lean) - p.y * sin(lean), p.x * sin(lean) + p.y * cos(lean), p.z);
    let c = cos(turn);
    let s = sin(turn);
    let at = vec3<f32>(p.x * c + p.z * s, p.y, -p.x * s + p.z * c);
    let m = vec3<f32>(n.x * c + n.z * s, n.y, -n.x * s + n.z * c);
    let right = vec3<f32>(way.z, 0.0, -way.x);
    let path = way * (gone * 0.95 + 0.02 * gone * gone) + right * (0.016 * gone * gone) * sign(model.custom[8].y)
        + vec3<f32>(0.0, -0.55 * smoothstep(0.0, 2.2, gone) + 0.16 * gone + 0.012 * gone * gone - 0.045 * beat * off, 0.0);
    return shown(model.custom[7].xyz + path + at * 1.25, m, v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = in.world_pos;
    let wing = step(5.0, in.uv.x);
    let part = i32(in.uv.x - 10.0 * wing + 0.5);
    var n = normalize(in.world_normal);
    let to_eye = normalize(scene.camera_pos.xyz - at);
    if (dot(n, to_eye) < 0.0) { n = -n; }
    var albedo = vec3<f32>(0.80, 0.79, 0.76);
    if (part == 1) { albedo = vec3<f32>(0.33, 0.37, 0.42); }
    if (part == 2) { albedo = vec3<f32>(0.010); }
    if (part == 3) { albedo = vec3<f32>(0.78, 0.36, 0.03); }
    // Dark at the tips, with the light through the feathers.
    albedo = mix(albedo, vec3<f32>(0.02), wing * smoothstep(0.84, 0.90, in.uv.y));
    let feathers = 0.9 + 0.1 * sin(in.uv.y * 140.0) * wing;
    return vec4<f32>(seen(albedo * feathers * (light(at, n) + light(at, -n) * (0.10 + 0.40 * wing)), at), 1.0);
}
"#;

/// The bird.
fn gull() -> MeshData {
    let mut all = MeshData::new(Vec::new(), Vec::new());
    let mut add = |part: f32, shape: &dyn Fn(&mut Parts)| {
        let mut parts = Parts::new();
        shape(&mut parts);
        let mut mesh = parts.mesh();
        for v in &mut mesh.vertices {
            v.uv = [part, 0.0];
        }
        let base = all.vertices.len() as u16;
        all.vertices.append(&mut mesh.vertices);
        all.indices.extend(mesh.indices.iter().map(|i| i + base));
    };
    let v = Vec3::new;
    let tilt = Quat::from_rotation_x;
    add(0.0, &|p| {
        p.egg(v(0.066, 0.064, 0.150), v(0.0, 0.142, 0.0), tilt(-0.16));
        p.egg(v(0.046, 0.058, 0.052), v(0.0, 0.190, 0.085), tilt(0.35));
        p.egg(v(0.039, 0.038, 0.046), v(0.0, 0.246, 0.105), Quat::IDENTITY);
        p.egg(v(0.034, 0.009, 0.075), v(0.0, 0.108, -0.185), tilt(-0.22));
    });
    add(1.0, &|p| {
        p.egg(v(0.058, 0.036, 0.118), v(0.0, 0.180, -0.030), tilt(-0.22));
    });
    add(2.0, &|p| {
        for side in [-1.0_f32, 1.0] {
            p.egg(
                v(0.0055, 0.0060, 0.0060),
                v(side * 0.0335, 0.254, 0.123),
                Quat::IDENTITY,
            );
        }
        p.egg(v(0.026, 0.006, 0.034), v(0.0, 0.103, -0.240), tilt(-0.22));
    });
    add(3.0, &|p| {
        p.cone(
            v(0.0, 0.244, 0.140),
            v(0.0, 0.234, 0.198),
            0.0125,
            0.0035,
            8,
        );
        for side in [-1.0_f32, 1.0] {
            let hip = v(side * 0.026, 0.088, 0.004);
            let foot = v(side * 0.028, 0.004, 0.012);
            p.rod(hip, foot, 0.0042, 6);
            for toe in [-0.35_f32, 0.0, 0.35] {
                p.rod(foot, foot + v(toe * 0.045, -0.002, 0.040), 0.0032, 5);
            }
        }
    });
    // The wings: how far out along one, and its leading and trailing edge.
    let edge: [(f32, f32, f32); 10] = [
        (0.0, 0.070, -0.095),
        (0.12, 0.082, -0.095),
        (0.28, 0.098, -0.085),
        (0.45, 0.104, -0.070),
        (0.58, 0.086, -0.060),
        (0.70, 0.058, -0.056),
        (0.82, 0.024, -0.058),
        (0.91, -0.008, -0.060),
        (0.97, -0.032, -0.064),
        (1.0, -0.052, -0.068),
    ];
    for side in [-1.0_f32, 1.0] {
        let base = all.vertices.len() as u16;
        for (out, lead, trail) in edge {
            for k in 0..=3 {
                let t = k as f32 / 3.0;
                let z = lead + (trail - lead) * t;
                let white = if t > 0.9 { 10.0 } else { 11.0 };
                all.vertices.push(Vertex::new(
                    [side * 0.06, 0.0, z],
                    [0.0, 1.0, 0.0],
                    [white, out],
                ));
            }
        }
        for i in 0..edge.len() as u16 - 1 {
            for k in 0..3 {
                let a = base + i * 4 + k;
                all.indices.extend([a, a + 4, a + 1, a + 1, a + 4, a + 5]);
            }
        }
    }
    all
}

/// Puts them on their lamps.
pub(super) fn add(scene: &mut Scene, rail: &Rail, line: &Passage) {
    let gull = gull();
    let look = street(line, rail, true, &[GULL_WGSL]).with_double_sided(true);
    for (k, (s, side, arm, early)) in PERCHES.into_iter().enumerate() {
        // On top of the arm's cap, over the globe.
        let y = road(line) + KERB.1 - 0.02 + LAMPS.2 + 0.395;
        let perch = line.at(s, side * LAMPS.0 + arm * ARM, y);
        // Away over the sea and a little on.
        let way = (line.along.with_y(0.0) * 0.75 + line.right * (side * 0.65)).normalize();
        let shader = look
            .clone()
            .with_uniform(7, [perch.x, perch.y, perch.z, s - early])
            .with_uniform(8, [way.x, side, way.z, 2.3 * k as f32]);
        put(scene, gull.clone(), shader, "sea-gull");
    }
}
