//! What the hillside stands in: the painted sky, the paper sun with a lamp behind it, the edge of
//! the table and the dark loft under and beyond it.

use relic::core::{Vertex, sphere_mesh};
use relic::prelude::*;

use super::models::{Kind, Models};
use super::{Made, look, put};
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::links::meshkit::noise;
use crate::zone::{BuildCtx, BuildResult};

/// Radius of the paper sun.
pub(super) const SUN_SIZE: f32 = 1.15;
/// How high the table is: the way out never comes down to the floor.
const TABLE: f32 = 1.90;
/// Radius of the painted sky.
const SKY: f32 = 82.0;

pub(super) fn build(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    made: &Made<'_>,
    nodes: &mut Vec<NodeId>,
) -> BuildResult<()> {
    let land = made.land;
    let edge = land.edge;
    let side = land.over.cross(Vec3::Y);
    let top = land.ground(edge.x, edge.z) - 0.42;
    let floor = top - TABLE;
    let long = made.open.length();

    // The sky.
    let middle = made.open.rail.position(long * 0.55);
    let mut dome = sphere_mesh(SKY, 28, 56);
    for v in &mut dome.vertices {
        v.pos = (Vec3::from(v.pos) + middle).to_array();
    }
    let painted = look::picture(scene, ctx, "reel_backdrop.jpg", TexKind::Color)?;
    let look = (made.shared)(SKY_WGSL)
        .with_uniform(11, middle.extend(SKY).to_array())
        .with_uniform(12, [floor, 0.0, 0.0, 0.0])
        .with_texture(0, painted)
        .with_texture(1, made.brush)
        .with_double_sided(true);
    nodes.push(put(scene, dome, look, "outside-sky"));

    // The boards of the loft, from under the table on.
    let planks = look::picture(scene, ctx, "wood_planks_albedo.jpg", TexKind::Color)?;
    let boards = look::picture(scene, ctx, "reel_ply_albedo.jpg", TexKind::Color)?;
    let ground = boards_of(edge.with_y(floor), (land.over, side), made.beyond);
    let look = (made.shared)(LOFT_WGSL)
        .with_texture(0, planks)
        .with_double_sided(true);
    nodes.push(put(scene, ground, look, "outside-loft"));

    let look = (made.shared)(EDGE_WGSL)
        .with_texture(0, boards)
        .with_texture(1, made.brush)
        .with_double_sided(true);
    nodes.push(put(scene, cut(made, top, side), look, "table-edge"));

    // The sun: a disc of paper on a hoop, not quite flat.
    let sun = made.open.sun;
    let to = (made.open.rail.position(long * 0.8) - sun).normalize_or(Vec3::X);
    let across = to.cross(Vec3::Y).normalize_or(Vec3::Z);
    let high = across.cross(to);
    let mut paper = Parts::new();
    paper.sheet(14, 48, |u, v| {
        let a = v * std::f32::consts::TAU;
        let (sin, cos) = a.sin_cos();
        let r = u * SUN_SIZE;
        let warp = 0.05 * u * u * (a * 2.0 + 0.6).sin();
        (
            sun + across * (cos * r) + high * (sin * r) + to * warp,
            [cos * u, sin * u],
        )
    });
    let look = (made.shared)(SUN_WGSL)
        .with_texture(0, made.brush)
        .with_double_sided(true);
    nodes.push(put(scene, paper.mesh(), look, "outside-sun"));

    let numbers = look::picture(scene, ctx, "reel_numbers.png", TexKind::Data)?;
    let look = (made.shared)(FLAT_WGSL)
        .with_texture(0, numbers)
        .with_double_sided(true);
    nodes.push(put(
        scene,
        canvas(made.beyond, floor),
        look,
        "outside-flats",
    ));

    let mut models = Models::default();
    sleeve(&mut models, made.beyond, long);
    for (foot, turn) in SPARES.map(|spare| spare_place(made.beyond, floor, spare)) {
        let wood = models.parts(Kind::Wood, long);
        let mut batten = |wide: f32, high: f32, x: f32, y: f32, lean: f32| {
            wood.block(
                Vec3::new(wide, high, 0.05),
                0.004,
                foot + turn * Vec3::new(x, y, 0.04),
                turn * Quat::from_rotation_z(lean),
            );
        };
        for x in [-0.5, 0.0, 0.5] {
            batten(0.09, SPARE.1, x * (SPARE.0 - 0.09), SPARE.1 * 0.5, 0.0);
        }
        for y in [0.05, 1.5, SPARE.1 - 0.05] {
            batten(SPARE.0, 0.09, 0.0, y, 0.0);
        }
        batten(1.1, 0.07, -1.25, SPARE.1 - 0.5, 0.75);
        batten(1.1, 0.07, 1.25, SPARE.1 - 0.5, -0.75);
        // Cast-iron stage weight grounding the back of each spare flat.
        models.parts(Kind::Black, long).block(
            Vec3::new(0.42, 0.14, 0.24),
            0.012,
            foot + turn * Vec3::new(0.0, 0.07, 0.22),
            turn,
        );
    }
    lamp(&mut models, sun, (to, across), floor);
    legs(&mut models, made, (edge, side), (top, floor));
    let brass = (made.shared)(super::models::MODEL_WGSL)
        .with_texture(0, made.brush)
        .with_texture(1, boards)
        .with_double_sided(true);
    for mesh in models.meshes() {
        nodes.push(put(scene, mesh, brass.clone(), "outside-lamp"));
    }
    Ok(())
}

/// The floor of the loft. The way out goes on over it behind the flat.
fn boards_of(middle: Vec3, (over, side): (Vec3, Vec3), beyond: &[Vec3]) -> MeshData {
    const TILE: f32 = 2.0;
    // The boards run the way the ride does.
    let ahead = (beyond[1] - beyond[0]).with_y(0.0).normalize_or(over);
    let right = ahead.cross(Vec3::Y);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for k in 0..60 * 30_u32 {
        let (i, j) = ((k % 60) as f32 - 30.0, (k / 60) as f32 - 3.0);
        let at = |di: f32, dj: f32| middle + side * (i + di) * TILE + over * (j + dj) * TILE;
        let base = mesh.vertices.len() as u16;
        for (di, dj) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            let p = at(di, dj);
            let uv = [(p - middle).dot(ahead), (p - middle).dot(right)];
            mesh.vertices
                .push(Vertex::new(p.to_array(), [0.0, 1.0, 0.0], uv));
        }
        mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|n| base + n));
    }
    mesh
}

/// The side of the land where it was sawn off: how high over the table top, and how far along.
fn cut(made: &Made<'_>, top: f32, side: Vec3) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let half = 26.0;
    let count = 260_u16;
    for i in 0..=count {
        let d = (f32::from(i) / f32::from(count) * 2.0 - 1.0) * half;
        let p = made.land.edge + side * d;
        let ground = made.land.ground(p.x, p.z).max(top + 0.02);
        let ragged = made.land.over * (0.02 + 0.05 * noise(d * 3.0, 1.0, 9));
        for (y, out) in [
            (ground + 0.004, Vec3::ZERO),
            (ground - 0.03, ragged),
            (top, ragged * 0.6),
            (top, made.land.over * 0.10),
            (top - 0.045, made.land.over * 0.10),
        ] {
            mesh.vertices.push(Vertex::new(
                (p.with_y(y) + out).to_array(),
                made.land.over.to_array(),
                [y - top, d],
            ));
        }
        if i > 0 {
            for k in 0..4 {
                let a = (i - 1) * 5 + k;
                mesh.indices.extend([a, a + 1, a + 5, a + 1, a + 6, a + 5]);
            }
        }
    }
    mesh
}

/// A film lamp on a stand behind the sun, its doors wide open, and the wire the sun hangs by.
fn lamp(models: &mut Models, sun: Vec3, (to, across): (Vec3, Vec3), floor: f32) {
    // As small as things are at the end: nothing here is air or paint.
    let x = 70.0;
    let level = to.with_y(0.0).normalize_or(Vec3::X);
    let head = sun - to * 1.25 - Vec3::Y * 0.1;
    let turn = Quat::from_mat3(&relic::glam::Mat3::from_cols(across, across.cross(to), to));
    let mast = head - level * 0.25;
    let foot = mast.with_y(floor);
    let steel = models.parts(Kind::Steel, x);
    steel.rod(foot + Vec3::Y * 0.9, mast.with_y(mast.y - 0.4), 0.035, 12);
    steel.rod(foot + Vec3::Y * 0.7, foot + Vec3::Y * 3.4, 0.055, 12);
    steel.rod(foot + Vec3::Y * 3.35, foot + Vec3::Y * 3.5, 0.075, 12);
    for k in 0..3_u8 {
        let a = f32::from(k) * std::f32::consts::TAU / 3.0 + 0.5;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        steel.rod(foot + Vec3::Y * 2.0, foot + out * 1.7, 0.026, 10);
        steel.rod(
            foot + Vec3::Y * 0.8,
            foot + out * 1.05 + Vec3::Y * 0.76,
            0.018,
            8,
        );
    }
    // The yoke, and the lamp in it.
    for side in [-1.0_f32, 1.0] {
        let arm = mast + across * side * 0.62;
        steel.rod(arm - Vec3::Y * 0.42, arm + Vec3::Y * 0.12, 0.022, 8);
        steel.rod(mast - Vec3::Y * 0.42, arm - Vec3::Y * 0.42, 0.022, 8);
    }
    let black = models.parts(Kind::Black, x);
    let along = turn * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    black.turned(
        &[
            (0.0, -0.62),
            (0.30, -0.60),
            (0.46, -0.42),
            (0.50, 0.20),
            (0.55, 0.22),
            (0.55, 0.30),
            (0.48, 0.30),
        ],
        28,
        head,
        along,
    );
    for k in 0..4_u8 {
        let a = f32::from(k) * std::f32::consts::FRAC_PI_2;
        let spin = Quat::from_axis_angle(to, a);
        let hinge = head + to * 0.32 + spin * (across * 0.52);
        let out = (to * 0.55 + spin * across * 0.83).normalize_or(Vec3::Y);
        let wide = spin * across.cross(to);
        let face = Quat::from_mat3(&relic::glam::Mat3::from_cols(out, wide, out.cross(wide)));
        black.block(
            Vec3::new(0.62, 0.98, 0.012),
            0.003,
            hinge + out * 0.31,
            face,
        );
    }
    // A sandbag on one leg, and the cable to somewhere.
    let bag = models.parts(Kind::Wood, x);
    bag.egg(
        Vec3::new(0.24, 0.11, 0.16),
        foot + Vec3::new(0.9, 0.12, 0.55),
        Quat::from_rotation_y(0.7),
    );
    models.parts(Kind::Black, x).bent(
        &[
            head - to * 0.6,
            mast - level * 0.4 - Vec3::Y * 1.6,
            foot - level * 0.25 + Vec3::Y * 2.2,
            foot - level * 0.5 + Vec3::Y * 0.02,
            foot - level * 3.0 + across * 1.5 + Vec3::Y * 0.02,
            foot - level * 9.0 + across * 0.5 + Vec3::Y * 0.02,
        ],
        0.014,
        8,
    );
    // The hoop of the sun and the wires that hold it.
    let steel = models.parts(Kind::Steel, x);
    steel.ring(sun - to * 0.02, to, SUN_SIZE * 1.0, 0.014);
    for side in [-1.0_f32, 1.0] {
        let a = sun + across * side * SUN_SIZE * 0.7 + Vec3::Y * SUN_SIZE * 0.7;
        steel.rod(a, a + Vec3::Y * 14.0, 0.006, 6);
    }
}

/// The tube as the land sees it, open at its mouth, and the flat of canvas it leaves the set by.
fn sleeve(models: &mut Models, beyond: &[Vec3], long: f32) {
    let last = beyond.len() - 1;
    let frame = |i: usize| {
        let ahead = (beyond[(i + 1).min(last)] - beyond[i.saturating_sub(1)]).normalize_or(Vec3::X);
        let right = ahead.cross(Vec3::Y).normalize_or(Vec3::Z);
        (right, right.cross(ahead), ahead)
    };
    models
        .parts(Kind::Yellow, long)
        .sheet(last as u32, 32, |u, v| {
            let i = (u * last as f32).round() as usize;
            let (right, up, _) = frame(i);
            let (sin, cos) = (v * std::f32::consts::TAU).sin_cos();
            (beyond[i] + (right * cos + up * sin) * 1.04, [u, v])
        });
    let (_, _, ahead) = frame(0);
    let lip = models.parts(Kind::Yellow, long);
    lip.ring(beyond[0], ahead, 0.98, 0.07);
    // A flat on its frame of battens, seen from behind; nobody sees the tube go on beyond it.
    let (right, up, ahead) = frame(last);
    let turn = Quat::from_mat3(&relic::glam::Mat3::from_cols(right, up, -ahead));
    let at = beyond[last];
    let wood = models.parts(Kind::Wood, long);
    for x in [-6.9, -3.0, 3.0, 6.9] {
        wood.block(
            Vec3::new(0.09, 3.1, 0.05),
            0.004,
            at + turn * Vec3::new(x, 0.4, 0.05),
            turn,
        );
    }
    // Braces across the corners, and a stage weight on the foot of each.
    for (x, lean) in [(-5.9, 0.7_f32), (5.9, -0.7), (-3.9, -0.7), (3.9, 0.7)] {
        wood.block(
            Vec3::new(1.5, 0.07, 0.04),
            0.004,
            at + turn * Vec3::new(x, 1.35, 0.055),
            turn * Quat::from_rotation_z(lean),
        );
    }
    for y in [1.93, 0.45, -1.12] {
        if y == 0.45 {
            for x in [-4.95, 4.95] {
                wood.block(
                    Vec3::new(3.9, 0.08, 0.05),
                    0.004,
                    at + turn * Vec3::new(x, y, 0.05),
                    turn,
                );
            }
            continue;
        }
        wood.block(
            Vec3::new(13.9, 0.09, 0.05),
            0.004,
            at + turn * Vec3::new(0.0, y, 0.05),
            turn,
        );
    }
}

/// The canvas of the flat round the way out, in metres from its middle.
fn canvas(beyond: &[Vec3], floor: f32) -> MeshData {
    let last = beyond.len() - 1;
    let ahead = (beyond[last] - beyond[last - 1]).normalize_or(Vec3::X);
    let right = ahead.cross(Vec3::Y).normalize_or(Vec3::Z);
    let up = right.cross(ahead);
    let mut parts = Parts::new();
    for (w, h, x, y) in [
        (6.0, 3.0, -4.05, 0.4),
        (6.0, 3.0, 4.05, 0.4),
        (2.1, 0.84, 0.0, 1.48),
    ] {
        parts.sheet(12, 6, |u, v| {
            let (a, b) = (x + (u - 0.5) * w, y + (v - 0.5) * h);
            // Canvas never hangs quite flat.
            let slack = 0.02 * (a * 2.3).sin() * (b * 1.9 + 0.4).cos();
            (beyond[last] + right * a + up * b + ahead * slack, [a, b])
        });
    }
    for (foot, turn) in SPARES.map(|spare| spare_place(beyond, floor, spare)) {
        parts.sheet(8, 4, |u, v| {
            let (a, b) = ((u - 0.5) * SPARE.0, v * SPARE.1);
            // The middle of it is where the first flat has its left number.
            (foot + turn * Vec3::new(a, b, 0.0), [a - 4.5, b - 0.75])
        });
    }
    parts.mesh()
}

/// Two more flats that lean about on the floor of the loft: how far past the end of the tube, how
/// far to the right, and which way they are turned. And how wide and high they are.
const SPARES: [(f32, f32, f32); 3] = [(1.5, -9.5, 0.45), (4.5, -14.0, 0.20), (2.5, 15.0, -0.35)];
const SPARE: (f32, f32) = (3.4, 3.3);

/// Where the foot of a spare flat is, and its axes: to the right, up, and back to the rider.
fn spare_place(beyond: &[Vec3], floor: f32, (on, off, spin): (f32, f32, f32)) -> (Vec3, Quat) {
    let last = beyond.len() - 1;
    let ahead = (beyond[last] - beyond[0]).with_y(0.0).normalize_or(Vec3::X);
    let right = ahead.cross(Vec3::Y);
    let turn = Quat::from_mat3(&relic::glam::Mat3::from_cols(right, Vec3::Y, -ahead));
    (
        (beyond[last] + ahead * on + right * off).with_y(floor),
        Quat::from_rotation_y(spin) * turn * Quat::from_rotation_x(-0.10),
    )
}

/// The legs of the table, and the rafters over the end of it.
fn legs(
    models: &mut Models,
    made: &Made<'_>,
    (edge, side): (Vec3, Vec3),
    (top, floor): (f32, f32),
) {
    let over = made.land.over;
    let turn = Quat::from_rotation_y((-over.z).atan2(over.x));
    let x = 70.0;
    let wood = models.parts(Kind::Wood, x);
    for i in -6..=6_i8 {
        let p = edge + side * (f32::from(i) * 2.1 + 0.9) - over * 0.12;
        let high = top - floor;
        wood.block(
            Vec3::new(0.09, high, 0.09),
            0.006,
            p.with_y(floor + high * 0.5),
            turn,
        );
    }
    wood.block(
        Vec3::new(0.05, 0.12, 27.0),
        0.006,
        (edge - over * 0.10).with_y(top - 0.10),
        turn,
    );
}

const SKY_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let o = model.custom[11].xyz;
    let d = normalize(p - o);
    let l = model.custom[4].xyz;
    let near = 1.0 - smoothstep(0.10, 0.45, model.custom[3].y);
    // The same cloth four times round, every other one the wrong way about.
    let turn = (atan2(d.z, d.x) - atan2(l.z, l.x)) / 6.2831853 * 4.0 + 0.5;
    let f = abs(fract(turn * 0.5) * 2.0 - 1.0);
    let high = asin(clamp(d.y, -1.0, 1.0));
    let uv = vec2<f32>(0.02 + 0.96 * f, clamp(0.985 - (high + 0.055) / 0.95, 0.01, 0.985));
    let gx = dpdx(p) / 128.0;
    let gy = dpdy(p) / 128.0;
    let cloth = textureSampleGrad(tex0, tex_sampler, uv, vec2<f32>(length(gx.xz), gx.y), vec2<f32>(length(gy.xz), gy.y)).rgb;
    let arc = atan2(d.z, d.x) * model.custom[11].w;
    let stroke = textureSampleGrad(tex1, tex_sampler, vec2<f32>(arc, p.y) / 5.5, vec2<f32>(length(gx.xz), gx.y) * 23.0, vec2<f32>(length(gy.xz), gy.y) * 23.0).r;
    var c = pow(cloth, vec3<f32>(1.25)) * vec3<f32>(0.62, 0.47, 0.40);
    c = mix(c, vec3<f32>(0.13, 0.125, 0.18), smoothstep(0.35, 1.0, high) * 0.8);
    c *= mix(1.0, 0.66 + 0.75 * stroke, near);
    // Seams, and the folds of a cloth that hangs.
    let seam = abs(fract(arc / 6.0) - 0.5) * 6.0;
    c *= 1.0 - near * 0.30 * smoothstep(0.035, 0.0, seam);
    c *= 1.0 + near * 0.045 * sin(arc * 1.7 + sin(arc * 0.6) * 2.0);
    // The light round the sun: in the air at first, on the cloth in the end.
    let v = normalize(p - scene.camera_pos.xyz);
    let s = normalize(model.custom[5].xyz - scene.camera_pos.xyz);
    let off = acos(clamp(dot(v, s), -1.0, 1.0));
    c += vec3<f32>(1.0, 0.58, 0.24) * (1.05 * exp(-off * 11.0) + 0.42 * exp(-off * 2.8)) * mix(1.0, 0.45, near);
    // Under the cloth it is dark.
    let hem = smoothstep(-0.055, -0.045, high);
    c = mix(vec3<f32>(0.045, 0.034, 0.026), c, hem);
    return vec4<f32>(c, 1.0);
}
"#;

const SUN_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let q = in.uv;
    let r = length(q);
    let stroke = textureSample(tex0, tex_sampler, q * 1.3).r;
    let near = 1.0 - smoothstep(0.08, 0.42, model.custom[3].y);
    // From the front the lamp shines through the paper, most of all in the middle.
    var c = vec3<f32>(2.6, 1.55, 0.62) * (0.72 + 0.35 * exp(-r * r * 3.0));
    c *= mix(1.0, 0.70 + 0.62 * stroke, near);
    c = mix(c, vec3<f32>(1.2, 0.55, 0.14), near * smoothstep(0.90, 1.0, r) * 0.6);
    return vec4<f32>(c, 1.0);
}
"#;

const FLAT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let q = in.uv;
    var n = normalize(in.world_normal);
    let v = normalize(scene.camera_pos.xyz - p);
    if (dot(n, v) < 0.0) { n = -n; }
    let px = max(fwidth(q.x), fwidth(q.y));
    let weave = (sin(q.x * 900.0) * sin(q.y * 900.0)) * smoothstep(0.004, 0.001, px);
    let sized = noise2(q * 1.3) * 0.6 + noise2(q * 4.1) * 0.4;
    var c = vec3<f32>(0.46, 0.39, 0.28) * (0.72 + 0.45 * sized + 0.06 * weave);
    // Paint that came through from the front, along the bottom most of all.
    let through = smoothstep(0.55, 0.75, noise2(q * vec2<f32>(1.1, 2.0) + 9.0));
    c = mix(c, c * vec3<f32>(0.62, 0.74, 0.86), through * 0.7);
    c *= 0.70 + 0.30 * smoothstep(-1.1, -0.5, q.y);
    // Which flat it is, with a stencil and a brush.
    let s = (q - vec2<f32>(select(4.4, -5.0, q.x < 0.0), 0.62)) / vec2<f32>(0.62, 0.78);
    let digit = select(5.0, 2.0, s.x < 1.0);
    let ink = textureSampleLevel(tex0, tex_sampler, vec2<f32>((digit + clamp(fract(s.x), 0.02, 0.98)) / 10.0, clamp(1.0 - s.y, 0.02, 0.98)), 0.0).r
        * step(0.0, s.x) * step(s.x, 2.0) * step(0.0, s.y) * step(s.y, 1.0);
    c = mix(c, vec3<f32>(0.05, 0.045, 0.05), ink * (0.65 + 0.35 * noise2(q * 23.0)));
    let to = model.custom[5].xyz - p;
    let d2 = dot(to, to);
    let lamp = max(dot(n, to * inverseSqrt(d2)) * 0.8 + 0.2, 0.0) * 9.0 / (1.0 + d2 * 0.16);
    let lit = c * (vec3<f32>(0.20, 0.165, 0.14) + SUNLIGHT * lamp * 0.55);
    return vec4<f32>(aired(lit, p, 0.05), 1.0);
}
"#;

const LOFT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let q = in.uv;
    // Boards a hand's breadth and a half wide and four metres long, their ends staggered, each with
    // a grain and a colour of its own, and a dark gap round it.
    let wide = 0.21;
    let long = 5.4;
    let board = floor(q.y / wide);
    let on = q.x / long + fract(sin(board * 127.1) * 437.6);
    let piece = floor(on);
    let own = fract(sin(board * 12.99 + piece * 78.23) * 437.58);
    let part = vec2<f32>(fract(on) * long, fract(q.y / wide) * wide);
    let pix = vec2<f32>(fwidth(q.x), fwidth(q.y));
    // The picture has a dozen boards side by side: a strip out of the middle of one is all grain.
    let grain = textureSampleGrad(tex0, tex_sampler, vec2<f32>(q.x / 2.6 + own * 7.0, 0.043 + 0.026 * part.y / wide + floor(own * 11.0) / 11.0), vec2<f32>(pix.x / 2.6, 0.0), vec2<f32>(0.0, pix.y * 0.16)).rgb;
    let worn = noise2(q * 0.45) * 0.6 + noise2(q * 1.7 + 5.0) * 0.4;
    var t = mix(vec3<f32>(0.185, 0.130, 0.080), grain * vec3<f32>(0.78, 0.68, 0.54), 0.40) * (0.84 + 0.32 * own);
    t *= 0.80 + 0.35 * worn;
    let gap = min(min(part.y, wide - part.y) / max(pix.y, 0.003), min(part.x, long - part.x) / max(pix.x, 0.003));
    let seen = smoothstep(wide * 0.75, wide * 0.2, pix.y);
    t *= 1.0 - 0.72 * (1.0 - smoothstep(0.4, 1.3, gap)) * seen;
    // Two nails at every end.
    let nail = length(vec2<f32>(min(part.x, long - part.x) - 0.05, abs(part.y - wide * 0.5) - wide * 0.27));
    t *= 1.0 - 0.6 * smoothstep(0.009, 0.005, nail) * smoothstep(0.012, 0.004, pix.y);
    // Drops of the green and the ochre somebody painted the hill with.
    let drop = noise2(q * 5.3 + 31.0) * 0.7 + noise2(q * 17.0) * 0.3;
    t = mix(t, select(vec3<f32>(0.12, 0.15, 0.05), vec3<f32>(0.40, 0.26, 0.07), noise2(q * 0.9) > 0.5), smoothstep(0.80, 0.83, drop) * 0.8);
    // The lamp stands on it, and it is waxed: a long gleam comes from there.
    let to = model.custom[5].xyz - p;
    let d2 = dot(to.xz, to.xz);
    let pool = 0.9 / (1.0 + d2 * 0.05);
    let v = normalize(scene.camera_pos.xyz - p);
    let wave = (own - 0.5) * 0.05;
    let r = reflect(-v, normalize(vec3<f32>(wave * 0.4, 1.0, wave)));
    let gleam = pow(max(dot(normalize(r * vec3<f32>(1.0, 0.45, 1.0)), normalize(to * vec3<f32>(1.0, 0.45, 1.0))), 0.0), 26.0);
    let glance = pow(1.0 - max(v.y, 0.0), 4.0);
    var c = t * (vec3<f32>(0.27, 0.215, 0.160) + vec3<f32>(1.0, 0.68, 0.36) * pool * 1.5);
    c += vec3<f32>(1.0, 0.62, 0.30) * (glance * pool * 0.10 + gleam * (0.05 + 0.40 * glance) * (0.55 + 0.6 * worn));
    return vec4<f32>(c, 1.0);
}
"#;

const EDGE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let h = in.uv.x;
    let d = in.uv.y;
    let ply = textureSample(tex0, tex_sampler, vec2<f32>(d / 1.7, h * 2.0)).rgb;
    let stroke = textureSample(tex1, tex_sampler, vec2<f32>(h, d) / 0.9).r;
    let layers = 0.65 + 0.35 * step(0.5, fract(h / 0.015));
    let lumps = noise2(vec2<f32>(d * 9.0, h * 14.0));
    let run = noise2(vec2<f32>(d * 6.0, 1.0)) * 0.7 + noise2(vec2<f32>(d * 17.0, 4.0)) * 0.3;
    var c = vec3<f32>(0.62, 0.57, 0.48) * (0.65 + 0.5 * lumps);
    // Green that ran over the plaster.
    c = mix(c, vec3<f32>(0.16, 0.19, 0.06) * (0.6 + stroke), smoothstep(0.02, -0.02, 0.20 + 0.18 * run - h));
    c = mix(c, ply * layers * vec3<f32>(1.2, 1.0, 0.8), step(h, 0.001));
    let n = normalize(in.world_normal);
    let lit = c * (vec3<f32>(0.24, 0.19, 0.16) + SUNLIGHT * 0.40 * max(dot(n, model.custom[4].xyz) + 0.15, 0.0));
    return vec4<f32>(lit, 1.0);
}
"#;
