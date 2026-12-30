//! The windows: a pane of old glass in each side of every section, in a rubber bead and a
//! painted steel frame with its bolts.

use std::f32::consts::FRAC_PI_2;

use relic::core::Vertex;
use relic::prelude::*;

use super::water::SEA_WGSL;
use crate::links::meshkit::{Batch, hash1};
use crate::links::rail::Rail;
use crate::links::tube::TubeStyle;
use crate::sea::COMMON_WGSL;

/// How far the glass is set back behind the face of the wall, metres.
const SET_BACK: f32 = 0.016;
/// Distance between the bolts of a frame, and how far they are from the opening.
const BOLTS: (f32, f32) = (0.185, 0.028);

/// The bead and the frame, cut across: metres outwards from the edge of the opening and metres in
/// from the wall, with the stretch of `uv.y` each is told by.
const BEAD: [(f32, f32); 6] = [
    (-0.026, -0.016),
    (-0.026, 0.004),
    (-0.021, 0.011),
    (-0.012, 0.015),
    (-0.003, 0.015),
    (0.002, 0.012),
];
const FRAME: [(f32, f32); 8] = [
    (0.000, 0.004),
    (0.000, 0.020),
    (0.004, 0.027),
    (0.011, 0.030),
    (0.043, 0.030),
    (0.051, 0.026),
    (0.055, 0.018),
    (0.055, -0.002),
];

/// The steel and the rubber. `uv.x` is metres round the frame, `uv.y` metres across it, plus 1
/// for the bead and 2 for a bolt.
const FRAME_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let part = floor(in.uv.y + 0.5);
    let across = in.uv.y - part;
    let n = normalize(in.world_normal);
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    let r = reflect(-to_eye, n);
    let grain = noise2(in.uv * vec2<f32>(160.0, 900.0));
    // Rust breaks out in patches, and where it does it starts as flakes.
    let worn = noise2(vec2<f32>(in.uv.x * 30.0, across * 75.0 + part * 9.0)) * 0.55 + noise2(vec2<f32>(in.uv.x * 110.0, across * 230.0)) * 0.45;
    let flaking = noise2(vec2<f32>(in.uv.x * 3.1, part * 5.0)) * 0.22 + 0.10 * smoothstep(0.065, 0.09, across);
    let chips = smoothstep(0.69, 0.73, worn + flaking);
    var albedo = mix(vec3<f32>(0.105, 0.205, 0.195) * (0.75 + 0.4 * grain), vec3<f32>(0.175, 0.066, 0.026) * (0.5 + grain), chips);
    var gloss = 0.30 * (1.0 - 0.8 * chips);
    if (part == 1.0) {
        albedo = vec3<f32>(0.016, 0.018, 0.017) * (0.7 + 0.6 * grain) + vec3<f32>(0.05, 0.06, 0.05) * smoothstep(0.6, 0.9, worn);
        gloss = 0.10;
    } else if (part == 2.0) {
        albedo = mix(vec3<f32>(0.20, 0.22, 0.21), vec3<f32>(0.15, 0.058, 0.024), smoothstep(0.35, 0.7, noise2(vec2<f32>(floor(in.uv.x * 5.0), 7.0)))) * (0.7 + 0.5 * grain);
        gloss = 0.45;
    }
    // It is lit through the windows, from above and from either side.
    let sea = vec3<f32>(0.22, 0.70, 0.68);
    let above = 0.5 + 0.5 * n.y;
    let lit = sea * (0.10 + 0.85 * above * above + 0.16 * (1.0 - abs(n.y)));
    let bright = smoothstep(-0.15, 0.65, r.y) * (0.45 + 0.55 * smoothstep(0.35, 0.85, length(r.xz)));
    let fresnel = pow(1.0 - max(dot(n, to_eye), 0.0), 4.0);
    return vec4<f32>(albedo * lit + sea * (0.05 + 1.25 * bright) * (gloss * 0.35 + 0.5 * gloss * fresnel), 1.0);
}
"#;

/// The glass: clear in the middle, green and dirty towards its edges, with what has run down it,
/// and the lit bore behind the rider standing in it faintly. `uv` is metres from the middle of
/// the pane along the tube and up round it; uniform 2 = half its size and the radius of its
/// corners, `w` = which pane it is, spread out over 2 m steps in `uv.x`.
const PANE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let pane = floor(in.uv.x / 10.0 + 0.5);
    let p = vec2<f32>(in.uv.x - pane * 10.0, in.uv.y);
    let half = model.custom[2].xy;
    let c = abs(p) - half + model.custom[2].z;
    let edge = -(length(max(c, vec2<f32>(0.0))) + min(max(c.x, c.y), 0.0) - model.custom[2].z);
    let own = p + pane * vec2<f32>(3.7, 1.9);
    let n = normalize(in.world_normal);
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    let facing = abs(dot(n, to_eye));

    // Scale and weed creep in from the edges, most along the bottom.
    let low = smoothstep(half.y * 0.2, -half.y, p.y);
    let blot = noise2(own * 9.0) * 0.5 + noise2(own * 27.0) * 0.3 + noise2(own * 83.0) * 0.2;
    let creep = smoothstep(0.16 + 0.22 * low, 0.0, edge + (blot - 0.5) * 0.30);
    // Runs: each a hair wide, from somewhere near the top down.
    let lane = floor(own.x * 46.0);
    let h = hash22(vec2<f32>(lane, pane));
    let wander = (noise2(vec2<f32>(p.y * 5.0, lane)) - 0.5) * 0.5;
    let run = smoothstep(0.22, 0.06, abs(fract(own.x * 46.0) - 0.5 + wander * 0.6)) * step(0.94, h.x)
        * smoothstep(h.y * 1.6 - 0.75 * half.y, h.y * 1.6 - 0.75 * half.y - 0.3, p.y - 0.2) * (0.5 + 0.5 * noise2(own * vec2<f32>(60.0, 14.0)));
    // Beads of wet, few and near the bottom, each with a light side and a dark one.
    let grid = own * 38.0;
    let g = hash22(floor(grid));
    let q = fract(grid) - 0.25 - 0.5 * g;
    let size = 0.07 + 0.13 * g.x * g.y;
    let bead = smoothstep(size, size * 0.7, length(q)) * step(0.91 - 0.20 * low, hash21(floor(grid) + 7.0));
    let haze = 0.035 + 0.05 * noise2(own * vec2<f32>(2.2, 1.3));
    let scratch = smoothstep(0.985, 1.0, noise2(vec2<f32>(own.x * 3.0 + own.y * 60.0, own.y * 4.0))) * 0.25;

    let dirt = clamp(creep * (0.35 + 0.75 * blot) + run * 0.07 + haze + scratch, 0.0, 0.92);
    let sea = vec3<f32>(0.16, 0.50, 0.48);
    let grime = mix(vec3<f32>(0.40, 0.52, 0.44), vec3<f32>(0.17, 0.19, 0.07), creep) * sea * (0.45 + 0.5 * low + 0.6 * blot);
    let fresnel = 0.03 + 0.55 * pow(1.0 - facing, 4.0);
    // The far side of the bore, mirrored: its window, the dark wall over it, and the sections
    // going by.
    let inside = sea * (0.10 + 0.34 * smoothstep(0.25, 0.75, noise2(vec2<f32>(dot(in.world_pos, model.custom[1].xyz) * 0.7, p.y * 1.4))));
    let rim = smoothstep(0.05, 0.0, edge);
    var color = mix(inside, grime, dirt / (dirt + fresnel));
    var alpha = clamp(dirt + fresnel, 0.0, 0.95);
    color = mix(color, vec3<f32>(0.010, 0.045, 0.038), rim * 0.7);
    alpha = max(alpha, rim * 0.75);
    let shine = clamp(0.5 - (q.y - q.x * 0.4) / size * 0.9, 0.0, 1.0);
    color = mix(color, sea * (0.10 + 1.9 * shine * shine), bead);
    alpha = mix(alpha, 0.55, bead);
    return vec4<f32>(color, alpha);
}
"#;

/// Adds the windows of the sections of `rail` that start at `starts`, each `step` metres long.
pub(super) fn add(scene: &mut Scene, rail: &Rail, style: &TubeStyle, starts: &[f32], step: f32) {
    let window = style.window(step);
    let half = Vec2::new(window.half, window.reach * style.radius);
    let paint =
        ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{FRAME_WGSL}")).with_double_sided(true);
    let along = rail.tangent(starts.first().copied().unwrap_or_default());
    let glass = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{SEA_WGSL}{PANE_WGSL}"))
        .with_uniform(1, [along.x, along.y, along.z, 0.0])
        .with_uniform(2, [half.x, half.y, window.corner, 0.0])
        .with_double_sided(true)
        .transparent();
    fit(scene, rail, style, (starts, step), (paint, glass));
}

/// The same with frames and panes that look as `looks` say; their `uv` are what [`FRAME_WGSL`]
/// and [`PANE_WGSL`] say.
pub(in crate::links::under) fn fit(
    scene: &mut Scene,
    rail: &Rail,
    style: &TubeStyle,
    (starts, step): (&[f32], f32),
    looks: (ShaderMaterial, ShaderMaterial),
) {
    let window = style.window(step);
    let half = Vec2::new(window.half, window.reach * style.radius);
    let (mut steel, mut panes) = (Batch::new(), Batch::new());

    // Once round the opening, from the middle of its lower edge: the place and the way out.
    let mut round: Vec<(Vec2, Vec2)> = Vec::new();
    let corner = half - Vec2::splat(window.corner);
    for (k, (sx, sy)) in [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0_f32)]
        .into_iter()
        .enumerate()
    {
        let start = (k as f32 - 1.0) * FRAC_PI_2;
        for i in 0..=7 {
            let (sin, cos) = (start + FRAC_PI_2 * i as f32 / 7.0).sin_cos();
            let out = Vec2::new(cos, sin);
            round.push((corner * Vec2::new(sx, sy) + out * window.corner, out));
        }
        // The straight side on from here follows the curve of the tube.
        let (last, out) = round[round.len() - 1];
        let next = match k {
            0 => Vec2::new(half.x, corner.y),
            1 => Vec2::new(-corner.x, half.y),
            2 => Vec2::new(-half.x, -corner.y),
            _ => Vec2::new(corner.x, -half.y),
        };
        for i in 1..9 {
            round.push((last.lerp(next, i as f32 / 9.0), out));
        }
    }
    round.push(round[0]);

    for (index, from) in starts.iter().enumerate() {
        let middle = from + step * 0.5;
        for side in [-1.0_f32, 1.0] {
            let number = (index * 2) as f32 + f32::from(side > 0.0);
            // `x` along the tube, `y` up round it, `h` in from the wall.
            let place = |x: f32, y: f32, h: f32| {
                let s = middle + x;
                let (_, right, up) = rail.frame(s);
                let phi = side * (window.middle + y / style.radius);
                let out = -up * phi.cos() + right * phi.sin();
                (rail.position(s) + out * (style.radius - h), out)
            };
            let ways = |x: f32, y: f32| {
                let s = middle + x;
                let (tangent, right, up) = rail.frame(s);
                let phi = side * (window.middle + y / style.radius);
                (tangent, (up * phi.sin() + right * phi.cos()) * side)
            };
            let mut sweep = |section: &[(f32, f32)], part: f32| {
                let mut mesh = MeshData::new(Vec::new(), Vec::new());
                let mut over = 0.0;
                for pair in section.windows(2) {
                    let ((o0, h0), (o1, h1)) = (pair[0], pair[1]);
                    let next = over + (o1 - o0).hypot(h1 - h0);
                    let face = Vec2::new(h0 - h1, o1 - o0).normalize_or(Vec2::Y);
                    let base = mesh.vertices.len() as u16;
                    let mut gone = 0.0;
                    for (k, (p, out)) in round.iter().enumerate() {
                        if k > 0 {
                            gone += (*p - round[k - 1].0).length();
                        }
                        let (tangent, climb) = ways(p.x, p.y);
                        for (o, h, across) in [(o0, h0, over), (o1, h1, next)] {
                            let at = *p + *out * o;
                            let (pos, away) = place(at.x, at.y, h);
                            let n = (tangent * out.x + climb * out.y) * face.x - away * face.y;
                            mesh.vertices.push(Vertex::new(
                                pos.to_array(),
                                n.normalize_or(Vec3::Y).to_array(),
                                [gone + number * 7.0, part + across],
                            ));
                        }
                    }
                    over = next;
                    for k in 0..round.len() as u16 - 1 {
                        let i = base + k * 2;
                        let at = |j: u16| Vec3::from(mesh.vertices[usize::from(j)].pos);
                        let n = Vec3::from(mesh.vertices[usize::from(i)].normal);
                        let facing = (at(i + 1) - at(i)).cross(at(i + 2) - at(i)).dot(n);
                        if facing > 0.0 {
                            mesh.indices.extend([i, i + 1, i + 2, i + 2, i + 1, i + 3]);
                        } else {
                            mesh.indices.extend([i, i + 2, i + 1, i + 2, i + 3, i + 1]);
                        }
                    }
                }
                steel.append(&mesh, Mat4::IDENTITY);
            };
            sweep(&BEAD, 1.0);
            sweep(&FRAME, 0.0);

            // Bolts, evenly round it.
            let mut next = BOLTS.0 * 0.5;
            let mut gone = 0.0;
            for pair in round.windows(2) {
                let ((p, out), (q, _)) = (pair[0], pair[1]);
                let length = (q - p).length();
                while next < gone + length {
                    let at = p.lerp(q, (next - gone) / length) + out * BOLTS.1;
                    let (pos, away) = place(at.x, at.y, 0.029);
                    let lost = hash1((index as u32) << 8 | (next * 10.0) as u32, 3) < 0.035;
                    if !lost {
                        bolt(&mut steel, pos, -away, next + index as f32 * 8.0);
                    }
                    next += BOLTS.0;
                }
                gone += length;
            }

            let (across, climb) = (6, 12);
            let corner = |i: u32, j: u32| {
                let x = half.x * 1.01 * (2.0 * i as f32 / across as f32 - 1.0);
                let y = half.y * 1.01 * (2.0 * j as f32 / climb as f32 - 1.0);
                let (pos, away) = place(x, y, -SET_BACK);
                (pos, -away, [x + number * 10.0, y])
            };
            for i in 0..across {
                for j in 0..climb {
                    let quad =
                        [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| corner(i, j));
                    panes.quad_n(
                        quad.map(|c| c.0),
                        quad.map(|c| c.2),
                        quad.map(|c| c.1),
                        quad[0].1,
                    );
                }
            }
        }
    }

    for (batch, shader, name) in [
        (steel, looks.0, "window-frames"),
        (panes, looks.1, "window-panes"),
    ] {
        for mesh in batch.finish() {
            scene.add(
                Mesh::from_shader(Geometry::custom(mesh), shader.clone())
                    .with_name(name)
                    .with_pickable(false)
                    .with_cast_shadow(false),
            );
        }
    }
}

/// A domed bolt with a seating washer standing on the frame at `at`.
fn bolt(batch: &mut Batch, at: Vec3, out: Vec3, along: f32) {
    const SIDES: u16 = 8;
    let turn = Quat::from_rotation_arc(Vec3::Y, out);
    let rings = [
        (1.38, 0.0, 1.0),
        (1.38, 0.22, 0.7),
        (1.0, 0.24, 1.0),
        (0.95, 0.65, 0.8),
        (0.6, 0.98, 0.4),
        (0.0, 1.05, 0.0),
    ];
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for (r, h, lean) in rings {
        for k in 0..=SIDES {
            let (sin, cos) = (f32::from(k) / f32::from(SIDES) * std::f32::consts::TAU).sin_cos();
            let p = at + turn * (Vec3::new(cos * r, h * 0.75, sin * r) * 0.0105);
            let n = turn * Vec3::new(cos * lean, 1.02 - lean, sin * lean).normalize();
            mesh.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), [along, 2.0]));
        }
    }
    for ring in 0..rings.len() as u16 - 1 {
        for k in 0..SIDES {
            let a = ring * (SIDES + 1) + k;
            let b = a + SIDES + 1;
            mesh.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    batch.append(&mesh, Mat4::IDENTITY);
}
