//! The flume: the one thing that keeps its size, so everything it is made with seems to grow. It is
//! plastic with a film of water in it at first, and painted card held by wood screws in the end.

use relic::core::Vertex;
use relic::prelude::*;

use super::models::{Kind, Models};
use super::{Made, look, put, size};
use crate::assets::TexKind;
use crate::links::meshkit::smooth;
use crate::zone::{BuildCtx, BuildResult};

/// Radius inside, and how thick the wall is.
const INSIDE: f32 = 0.85;
const THICK: f32 = 0.035;
/// How far up the sides the wall goes at `x`, in radians from the bottom: to the rider's eyes where
/// it leaves the tube, and lower and lower, so that they see where they are.
fn arc(x: f32) -> f32 {
    1.75 - 0.55 * smooth(0.0, 7.0, x) - 0.24 * smooth(9.0, 34.0, x)
}

/// Metres from joint to joint.
const JOINT: f32 = 3.0;

/// Points across the wall: from the left rim down and up to the right one inside, and back outside,
/// each with the way it faces, as `(right, up)`, for a wall that goes `arc` up.
fn across(arc: f32) -> Vec<(Vec2, Vec2, f32)> {
    const STEPS: usize = 30;
    let mut points = Vec::new();
    for (r, sign) in [(INSIDE, -1.0), (INSIDE + THICK, 1.0)] {
        for i in 0..=STEPS {
            let a = (i as f32 / STEPS as f32 * 2.0 - 1.0) * arc * -sign;
            let out = Vec2::new(a.sin(), -a.cos());
            points.push((out * r, out * sign, a * r));
        }
    }
    points
}

fn sweep(made: &Made<'_>) -> Vec<MeshData> {
    let rail = &made.open.rail;
    let long = rail.length();
    let rows = (long / 0.35).ceil() as usize;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut strip = |across: &dyn Fn(f32) -> Vec<(Vec2, Vec2, f32)>| {
        let wide = across(0.0).len();
        let base = mesh.vertices.len();
        for j in 0..=rows {
            let x = long * j as f32 / rows as f32;
            let (_, right, up) = rail.level_frame(x);
            let at = rail.position(x);
            for (p, n, u) in across(x) {
                mesh.vertices.push(Vertex::new(
                    (at + right * p.x + up * p.y).to_array(),
                    (right * n.x + up * n.y).to_array(),
                    [x, u],
                ));
            }
        }
        for j in 0..rows {
            for i in 0..wide - 1 {
                let a = (base + j * wide + i) as u16;
                let (b, c, d) = (a + 1, a + wide as u16, a + wide as u16 + 1);
                mesh.indices.extend([a, b, c, b, d, c]);
            }
        }
    };
    strip(&|x| {
        let mut inside = across(arc(x));
        inside.truncate(inside.len() / 2);
        inside
    });
    strip(&|x| {
        let mut outside = across(arc(x));
        let half = outside.len() / 2;
        outside.split_off(half)
    });
    for side in [-1.0_f32, 1.0] {
        // A rounded lip, a little wider than the wall.
        strip(&|x| {
            let a = side * arc(x);
            let out = Vec2::new(a.sin(), -a.cos());
            let along = Vec2::new(a.cos(), a.sin()) * side;
            let middle = out * (INSIDE + THICK * 0.5);
            (0..=8)
                .map(|k| {
                    let t = (f32::from(k as u8) / 8.0 - 0.5) * 3.7;
                    let n = out * t.sin() * -side + along * t.cos();
                    (middle + n * 0.032, n, 40.0 + t)
                })
                .collect()
        });
    }
    vec![mesh]
}

pub(super) fn build(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    made: &Made<'_>,
    nodes: &mut Vec<NodeId>,
) -> BuildResult<()> {
    let coat = look::picture(
        scene,
        ctx,
        "tube_wall_coral_worn_albedo.jpg",
        TexKind::Color,
    )?;
    let look = (made.shared)(FLUME_WGSL)
        .with_texture(0, coat)
        .with_texture(1, made.brush)
        .with_double_sided(true);
    for mesh in sweep(made) {
        nodes.push(put(scene, mesh, look.clone(), "flume"));
    }
    Ok(())
}

/// Joints, bolts and posts, among the models.
pub(super) fn hardware(made: &Made<'_>, models: &mut Models) {
    let rail = &made.open.rail;
    let long = rail.length();
    let count = (long / JOINT) as u32;
    for i in 0..=count {
        let x = (i as f32 * JOINT + 0.6).min(long - 0.4);
        let s = size(x);
        let (ahead, right, up) = rail.level_frame(x);
        let at = rail.position(x);
        let turn = Quat::from_mat3(&relic::glam::Mat3::from_cols(right, up, right.cross(up)));
        // A collar round the outside of the joint.
        let collar = |a: f32, r: f32| at + (right * a.sin() - up * a.cos()) * r;
        for k in 0..16_u8 {
            let a = (f32::from(k) / 15.0 * 2.0 - 1.0) * (arc(x) - 0.02);
            let b = (f32::from(k + 1).min(15.0) / 15.0 * 2.0 - 1.0) * (arc(x) - 0.02);
            models.parts(Kind::Collar, x).rod(
                collar(a, INSIDE + THICK + 0.02),
                collar(b, INSIDE + THICK + 0.02),
                0.034,
                8,
            );
        }
        // Bolts on the rims either side of it, in life 24 mm across.
        let r = (0.012 / s.powf(0.90)).min(0.135);
        let gap = (r * 1.55).max(0.07);
        for side in [-1.0_f32, 1.0] {
            let lip = collar(side * (arc(x) + 0.03), INSIDE + THICK * 0.5 + r * 0.30);
            for d in [-gap, gap] {
                // They lean back and in, so that the rider sees their slots.
                let lean = Quat::from_rotation_z(side * 0.35) * Quat::from_rotation_x(0.75);
                let lean = turn * lean;
                screw(
                    models,
                    x,
                    lip + up * r * 0.45 + ahead * d,
                    lean,
                    r,
                    (i as f32 + d + side) * 2.3,
                );
            }
        }
        // Posts: steel, then dowels, then whatever was in the pot with the brushes.
        if i % 2 == 0 {
            for side in [-0.42_f32, 0.42] {
                let top = at + right * side - up * 0.80;
                let foot = top + right * side * (0.6 + 1.2 * s);
                let foot = foot.with_y(made.land.ground(foot.x, foot.z) - 0.15);
                let thick = 0.018 + 0.05 * smooth(0.0, 0.6, s);
                let kind = if s > 0.3 { Kind::Steel } else { Kind::Wood };
                models.parts(kind, x).rod(top, foot, thick, 10);
            }
        }
    }
}

/// A domed screw with a slot in its head and a washer under it, standing on a rim.
fn screw(models: &mut Models, x: f32, at: Vec3, turn: Quat, r: f32, angle: f32) {
    let turn = turn * Quat::from_rotation_y(angle);
    // Steel washer seated beneath the brass screw head.
    models.parts(Kind::Steel, x).turned(
        &[
            (r * 0.60, -r * 0.14),
            (r * 1.24, -r * 0.14),
            (r * 1.24, -r * 0.06),
            (r * 0.60, -r * 0.06),
        ],
        20,
        at,
        turn,
    );
    models.parts(Kind::Brass, x).turned(
        &[
            (r * 0.40, -r * 1.10),
            (r * 0.62, -r * 0.42),
            (r * 1.00, -r * 0.06),
            (r * 1.02, r * 0.03),
            (r * 0.97, r * 0.10),
            (r * 0.72, r * 0.20),
            (r * 0.40, r * 0.265),
            (0.0, r * 0.28),
        ],
        22,
        at,
        turn,
    );
    // Inset cleanly inside the dome diameter while clearing the crown peak.
    models.parts(Kind::Slot, x).block(
        Vec3::new(r * 1.56, r * 0.22, r * 0.21),
        r * 0.02,
        at + turn * Vec3::Y * r * 0.20,
        turn,
    );
}

const FLUME_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let x = in.uv.x;
    let u = in.uv.y;
    let size = size_at(x);
    let paint = smoothstep(0.55, 0.20, size);
    let v = normalize(scene.camera_pos.xyz - p);
    var g = normalize(in.world_normal);
    if (dot(g, v) < 0.0) { g = -g; }
    let coat = textureSample(tex0, tex_sampler, vec2<f32>(x / 3.0, u / 2.67)).rgb;
    let q = vec2<f32>(x, u) / 2.3;
    let stroke = textureSample(tex1, tex_sampler, q).r;
    let sx = textureSample(tex1, tex_sampler, q + dpdx(q)).r - stroke;
    let sy = textureSample(tex1, tex_sampler, q + dpdy(q)).r - stroke;
    let large = textureSample(tex1, tex_sampler, vec2<f32>(x + 0.4, u * 1.3) / 4.1).r;
    // The painter had coral, and yellow for the end.
    let turn = smoothstep(-0.12, 0.12, (x - model.custom[6].w + 13.0) / 14.0 + (large - 0.45) * 1.2 + (stroke - 0.45) * 0.5);
    let coral = vec3<f32>(0.70, 0.215, 0.105);
    let yellow = vec3<f32>(0.58, 0.42, 0.085);
    var c = mix(coat, mix(coral, yellow, turn) * (0.72 + 0.55 * stroke), paint);
    let n = dented(g, p, sx, sy, dpdx(p), dpdy(p), 0.030 * paint);
    // The sun comes over the left or the right rim; the other side of the trough lies in its shade.
    let l = model.custom[4].xyz;
    let inner = step(abs(u), 1.55);
    let up = clamp(1.0 - abs(u) / 1.45, 0.0, 1.0);
    let deep = inner * up * smoothstep(0.75, 0.15, l.y) * 0.45;
    let shade = 1.0 - deep;
    var light = daylight(n, shade);
    // Plastic glows where the sun is behind it.
    c = c * light + c * SUNLIGHT * max(dot(-g, l), 0.0) * 0.30 * (1.0 - 0.6 * paint);
    // Water in the bottom of it, varnish later.
    let ripple = noise2(vec2<f32>(x * 3.0 - scene.time.x * 5.0, u * 9.0)) - 0.5;
    let wet = inner * smoothstep(0.42, 0.20, abs(u) + ripple * 0.12) * (1.0 - paint);
    let m = normalize(n + vec3<f32>(ripple, 0.0, ripple) * 0.16 * wet);
    let rough = mix(mix(0.42, 0.12, wet), 0.40, paint);
    let fresnel = 0.04 + 0.96 * pow(1.0 - max(dot(m, v), 0.0), 5.0);
    c = mix(c, c * 0.72, wet);
    c += vec3<f32>(1.0, 0.70, 0.40) * shone(m, v, rough) * shade * (0.8 + 0.5 * wet);
    c += mix(vec3<f32>(0.75, 0.55, 0.42), vec3<f32>(0.45, 0.36, 0.28), paint) * fresnel * (0.25 + 0.5 * wet);
    c = aired(c, p, size);
    return vec4<f32>(c, 1.0);
}
"#;
