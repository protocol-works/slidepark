//! What months of building left on the floor and the walls: damp, dust, tracks, chalk lines,
//! and puddles that show the sea in the roof.

use std::f32::consts::FRAC_PI_2;

use relic::core::Vertex;
use relic::prelude::*;

use super::kit::{Batch, Rng, sheet};
use super::shell::towards;
use super::{Set, WALL_X, WALL_Z, damp, odd, roof, works};
use crate::assets::TexKind;
use crate::interact::kit::find;
use crate::zone::BuildResult;

/// Where water stands: `x`, `z` and how far it reaches. `tools/paint_floor.py` darkens the floor
/// round the same places.
const PUDDLES: [(f32, f32, f32); 6] = [
    (1.9, -6.5, 1.5),
    (9.3, -8.3, 1.35),
    // The low spot one sees on arriving, with the bright opening in the far wall in it.
    (-4.3, 5.8, 1.9),
    (12.8, 3.6, 0.9),
    (-2.1, 7.9, 1.1),
    (8.2, -5.3, 0.9),
];

/// Lays all of it. Returns the puddles, which mirror the whale.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<NodeId> {
    wear(set)?;
    marks(set)?;
    damp::build(set)?;
    Ok(puddles(set))
}

/// A picture with transparency to lay over a surface.
pub fn layer(set: &mut Set<'_, '_>, file: &str) -> BuildResult<StandardMaterial> {
    let map = set.ctx.texture(&mut set.scene, file, TexKind::Color)?;
    Ok(StandardMaterial::from_hex(0xffffff)
        .with_roughness(0.93)
        .with_rim(0.0)
        .with_albedo_map(map)
        .transparent(1.0))
}

/// One picture over the whole floor; it is clear where the river runs.
fn wear(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let point = |u: f32, v: f32| {
        (
            Vec3::new((u * 2.0 - 1.0) * WALL_X, 0.004, (v * 2.0 - 1.0) * WALL_Z),
            [u, v],
        )
    };
    let mut all = Batch::new();
    all.add(&towards(sheet(6, 6, point), Vec3::Y), Mat4::IDENTITY);
    let look = layer(set, "wear.webp")?;
    set.trim(all, look, "wear");
    Ok(())
}

/// The atlas of marks, 1024 by 2048 pixels: what is painted and trodden on the floor, and in its lower
/// half what [`super::week`] lays.
pub const MARKS: &str = "marks.webp";

/// The part of it at `[left, top, width, height]`, in its pixels.
pub fn cell(rect: [f32; 4]) -> [f32; 4] {
    [
        rect[0] / 1024.0,
        rect[1] / 2048.0,
        (rect[0] + rect[2]) / 1024.0,
        (rect[1] + rect[3]) / 2048.0,
    ]
}

/// A mark of `size` lying on the floor at `(x, z)`, read by somebody who looks along `-Z` turned
/// by `yaw`.
pub fn lay(batch: &mut Batch, rect: [f32; 4], at: (f32, f32), yaw: f32, size: (f32, f32)) {
    let r = cell(rect);
    let turn = Quat::from_rotation_y(yaw);
    let point = |u: f32, v: f32| {
        let p = turn * Vec3::new((u - 0.5) * size.0, 0.0, (v - 0.5) * size.1);
        (
            p + Vec3::new(at.0, 0.007, at.1),
            [r[0] + (r[2] - r[0]) * u, r[1] + (r[3] - r[1]) * v],
        )
    };
    batch.add(&towards(sheet(1, 1, point), Vec3::Y), Mat4::IDENTITY);
}

/// A chalk line from `a` to `b`.
fn chalk(batch: &mut Batch, a: (f32, f32), b: (f32, f32)) {
    let way = Vec2::new(b.0 - a.0, b.1 - a.1);
    let long = way.length();
    let middle = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
    lay(
        batch,
        [0.0, 448.0, (long * 260.0).min(1024.0), 32.0],
        middle,
        -way.y.atan2(way.x),
        (long, 0.055),
    );
}

/// The point `t`, `0..=1`, along a smooth curve through `points`, and its direction there.
fn along(points: &[Vec2], t: f32) -> (Vec2, Vec2) {
    let last = points.len() - 1;
    let place = |t: f32| {
        let f = t.clamp(0.0, 1.0) * last as f32;
        let i = (f as usize).min(last - 1);
        let k = f - i as f32;
        let p = |j: usize| points[j.min(last)];
        let (a, b, c, d) = (p(i.saturating_sub(1)), p(i), p(i + 1), p(i + 2));
        let (m, n) = ((c - a) * 0.5, (d - b) * 0.5);
        let (k2, k3) = (k * k, k * k * k);
        b * (2.0 * k3 - 3.0 * k2 + 1.0)
            + m * (k3 - 2.0 * k2 + k)
            + c * (3.0 * k2 - 2.0 * k3)
            + n * (k3 - k2)
    };
    (
        place(t),
        (place(t + 0.004) - place(t - 0.004)).normalize_or(Vec2::X),
    )
}

/// Where a dumper went: along the back of the hall, and once round the front.
const TRACKS: [[(f32, f32); 6]; 2] = [
    [
        (-9.4, -7.6),
        (-6.0, -5.5),
        (-1.0, -3.7),
        (4.0, -2.3),
        (8.6, -4.6),
        (10.6, -7.4),
    ],
    [
        (-9.6, 3.1),
        (-6.4, 3.3),
        (-3.0, 5.4),
        (0.6, 7.3),
        (1.5, 9.3),
        (0.4, 11.6),
    ],
];
/// How high over the floor they lie.
const LAID: f32 = 0.006;

/// Corners of one piece of a track, in two rows of `ROW`.
const ROW: usize = 6;
/// Where a slanting line across the picture of the treads, from one edge to the other, meets none
/// of them: one wheel ends at the first, the other a metre further at the second.
const BARE: [[f32; 2]; 2] = [[0.434, 0.475], [0.934, 0.975]];
/// How far the dust between the treads reaches past the last of them, in metres.
const NOSE: f32 = 0.34;

/// Lets the tracks run out instead of ending in a line: the first and the last piece of each stop
/// between two treads, and the dust there thins out to a point. Runs after the bake, which lit
/// them whole.
pub fn run_out(scene: &mut Scene) {
    for node in find(scene, "today") {
        let Some(mesh) = scene.mesh_mut(node) else {
            continue;
        };
        let Geometry::Custom(data) = &mesh.geometry else {
            continue;
        };
        let track = |v: &Vertex| (v.pos[1] - LAID).abs() < 1e-4 && v.uv[1] < 0.125;
        let Some(first) = data.vertices.iter().position(track) else {
            continue;
        };
        let count = data.vertices[first..]
            .iter()
            .take_while(|v| track(v))
            .count();
        let mut own = (**data).clone();
        for at in (first..first + count).step_by(2 * ROW) {
            if at + 2 * ROW <= first + count {
                end_piece(&mut own, at);
            }
        }
        mesh.geometry = Geometry::custom(own);
    }
}

/// Ends the piece of a track whose corners begin at `at`, if it is the first or the last of one.
fn end_piece(own: &mut MeshData, at: usize) {
    let flat = |v: &Vertex| Vec2::new(v.pos[0], v.pos[2]);
    let (from, to) = (flat(&own.vertices[at]), flat(&own.vertices[at + ROW - 1]));
    let way = (to - from).normalize_or_zero();
    // A wheel runs about half a metre aside of the line, so its ends lie square to the line's.
    let meets = |end: (f32, f32), p: Vec2| {
        let off = p - Vec2::new(end.0, end.1);
        (off.length() < 0.80 && off.dot(way).abs() < 0.25).then(|| way.perp_dot(off) > 0.0)
    };
    let begins = TRACKS.iter().find_map(|t| meets(t[0], from));
    let stops = TRACKS.iter().find_map(|t| meets(t[t.len() - 1], to));
    for (wheel, stop) in [(begins, false), (stops, true)] {
        let Some(wheel) = wheel else { continue };
        let cut = BARE[usize::from(wheel)];
        let last = (cut[0] * (ROW - 1) as f32) as usize;
        for (row, u) in cut.into_iter().enumerate() {
            let row = at + row * ROW;
            let part = (u * (ROW - 1) as f32).fract();
            let corner = between(own, row + last, row + last + 1, part);
            let gone = if stop { last + 1..ROW } else { 0..last + 1 };
            for k in gone {
                put(own, row + k, corner);
            }
        }
        let edge = if stop { ROW - 1 } else { 0 };
        let (a, c) = (at + edge, at + ROW + edge);
        let middle = between(own, a, c, 0.5);
        let ahead = if stop { way } else { -way } * NOSE;
        for (side, other) in [(a, c), (c, a)] {
            // Along the bare line only: from the dust in the middle to the clear edge.
            let mut tip = (own.vertices[side], middle.1);
            tip.0.pos = middle.0.pos;
            tip.0.pos[0] += ahead.x;
            tip.0.pos[2] += ahead.y;
            let n = own.vertices.len();
            for corner in [middle, tip] {
                own.vertices.push(corner.0);
                own.lightmap_uvs.extend(corner.1);
            }
            let across = flat(&own.vertices[other]) - flat(&own.vertices[side]);
            let nose = if across.perp_dot(ahead) < 0.0 {
                [side, n, n + 1]
            } else {
                [side, n + 1, n]
            };
            own.indices.extend(nose.map(|k| k as u16));
        }
    }
}

/// The corner `t` of the way from corner `a` to corner `b`, with its place in the baked light.
fn between(own: &MeshData, a: usize, b: usize, t: f32) -> (Vertex, Option<[f32; 2]>) {
    let mix = |p: f32, q: f32| p + (q - p) * t;
    let (p, q) = (&own.vertices[a], &own.vertices[b]);
    let mut corner = *p;
    for k in 0..3 {
        corner.pos[k] = mix(p.pos[k], q.pos[k]);
    }
    corner.uv = [mix(p.uv[0], q.uv[0]), mix(p.uv[1], q.uv[1])];
    let light = own.lightmap_uvs.get(a).zip(own.lightmap_uvs.get(b));
    (
        corner,
        light.map(|(p, q)| [mix(p[0], q[0]), mix(p[1], q[1])]),
    )
}

fn put(own: &mut MeshData, k: usize, corner: (Vertex, Option<[f32; 2]>)) {
    own.vertices[k] = corner.0;
    if let (Some(to), Some(light)) = (own.lightmap_uvs.get_mut(k), corner.1) {
        *to = light;
    }
}

/// Tyre tracks, boot prints and the setting-out of what was to stand here.
fn marks(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let mut all = Batch::new();
    for points in TRACKS {
        let points = points.map(|(x, z)| Vec2::new(x, z));
        let long: f32 = points.windows(2).map(|p| p[0].distance(p[1])).sum();
        for side in [-0.56_f32, 0.56] {
            // The atlas repeats once every two metres: one strip for each.
            let pieces = (long / 2.0).ceil() as u32;
            for k in 0..pieces {
                let point = |u: f32, v: f32| {
                    let (p, way) = along(&points, (k as f32 + u) / pieces as f32);
                    let off = Vec2::new(-way.y, way.x) * (side + (v - 0.5) * 0.36);
                    (
                        Vec3::new(p.x + off.x, LAID, p.y + off.y),
                        [u, 0.002 + v * 0.121],
                    )
                };
                all.add(&towards(sheet(5, 1, point), Vec3::Y), Mat4::IDENTITY);
            }
        }
    }
    // Boots: from the tube to the boards, round the mixer, and to the valve and back.
    let mut rng = Rng::new(12);
    let walks: [&[(f32, f32)]; 4] = [
        &[(-4.2, 10.4), (-6.6, 8.0), (-7.1, 5.4), (-4.9, 2.9)],
        &[(-1.0, 8.9), (1.8, 8.5), (3.3, 7.9), (3.8, 5.9)],
        &[(8.9, 8.6), (9.6, 7.0), (9.2, 4.9)],
        &[
            (-3.4, -3.6),
            (-0.8, -6.6),
            (3.2, -9.0),
            (7.8, -9.4),
            (11.0, -9.8),
        ],
    ];
    for walk in walks {
        let points: Vec<Vec2> = walk.iter().map(|(x, z)| Vec2::new(*x, *z)).collect();
        let long: f32 = points.windows(2).map(|p| p[0].distance(p[1])).sum();
        let steps = (long / 0.66) as usize;
        for k in 0..steps {
            let (p, way) = along(&points, (k as f32 + rng.range(0.3, 0.6)) / steps as f32);
            let left = k % 2 == 0;
            let off = Vec2::new(-way.y, way.x) * if left { -0.11 } else { 0.11 };
            // Toes first: the print's top points the way it went.
            let yaw = (-way.x).atan2(-way.y) + rng.jitter(0.14);
            let print = (k % 4) as f32;
            lay(
                &mut all,
                [print * 192.0, 256.0, 192.0, 192.0],
                (p.x + off.x, p.y + off.y),
                yaw,
                (0.34, 0.34),
            );
        }
    }
    // And one pair that went over to the right-hand wall and on up it.
    for k in 0..4 {
        let print = (k % 4) as f32;
        let side = if k % 2 == 0 { 0.11 } else { -0.11 };
        lay(
            &mut all,
            [print * 192.0, 256.0, 192.0, 192.0],
            (12.35 + 0.62 * k as f32, 7.15 + side),
            -FRAC_PI_2,
            (0.34, 0.34),
        );
    }
    for k in 0..7 {
        let up = 0.45 + 0.56 * k as f32;
        // Not on the tie beam.
        if (up - 3.28).abs() < 0.30 {
            continue;
        }
        let mut print = cell([812.0, 829.0, 192.0, 192.0]);
        if k % 2 == 1 {
            print.swap(0, 2);
        }
        let middle = 7.30 + if k % 2 == 0 { 0.11 } else { -0.11 };
        let point = |u: f32, v: f32| {
            let p = odd::on(up + (0.5 - v) * 0.34, 0.010, middle + (u - 0.5) * 0.34);
            (
                p,
                [
                    print[0] + (print[2] - print[0]) * u,
                    print[1] + (print[3] - print[1]) * v,
                ],
            )
        };
        all.add(&towards(sheet(1, 1, point), Vec3::NEG_X), Mat4::IDENTITY);
    }
    // What was to stand where, snapped in blue chalk.
    for (x0, z0, x1, z1) in [
        (-9.45, 0.75, -5.9, 3.5),
        (6.3, -6.6, 9.0, -4.9),
        (-9.4, 9.0, -5.4, 10.0),
    ] {
        for (a, b) in [
            ((x0, z0), (x1, z0)),
            ((x1, z0), (x1, z1)),
            ((x1, z1), (x0, z1)),
            ((x0, z1), (x0, z0)),
        ] {
            // They cross at the corners.
            let way = Vec2::new(b.0 - a.0, b.1 - a.1).normalize() * 0.16;
            chalk(
                &mut all,
                (a.0 - way.x, a.1 - way.y),
                (b.0 + way.x, b.1 + way.y),
            );
        }
    }
    let back = std::f32::consts::PI;
    lay(
        &mut all,
        [0.0, 490.0, 560.0, 120.0],
        (-7.3, 3.1),
        0.04,
        (1.5, 0.32),
    );
    lay(
        &mut all,
        [560.0, 490.0, 464.0, 120.0],
        (-7.4, 9.5),
        back + 0.03,
        (1.5, 0.39),
    );
    lay(
        &mut all,
        [560.0, 716.0, 464.0, 110.0],
        (7.6, -6.0),
        -0.05,
        (1.3, 0.31),
    );
    lay(
        &mut all,
        [800.0, 612.0, 224.0, 104.0],
        (-5.6, 2.2),
        1.55,
        (0.55, 0.26),
    );
    // Where the cables were to come down, sprayed.
    for x in [-0.4_f32, 2.0] {
        lay(
            &mut all,
            [0.0, 828.0, 196.0, 196.0],
            (x, -4.0),
            0.1 * x,
            (0.5, 0.5),
        );
    }
    lay(
        &mut all,
        [0.0, 612.0, 800.0, 104.0],
        (0.8, -4.75),
        0.02,
        (2.7, 0.35),
    );
    lay(
        &mut all,
        [0.0, 716.0, 560.0, 110.0],
        (-6.4, -8.9),
        -0.03,
        (1.9, 0.37),
    );
    lay(
        &mut all,
        [200.0, 828.0, 300.0, 196.0],
        (-4.6, -8.2),
        back + 0.15,
        (0.8, 0.5),
    );
    for (x, z, yaw) in [
        (3.9, 8.2, 0.3),
        (6.1, 5.9, 2.0),
        (-7.0, 2.2, 1.1),
        (2.3, 9.4, -0.8),
        (5.0, 8.4, 3.7),
    ] {
        lay(
            &mut all,
            [510.0, 828.0, 300.0, 196.0],
            (x, z),
            yaw,
            (0.62, 0.40),
        );
    }
    let look = layer(set, MARKS)?;
    set.trim(all, look, "marks");
    Ok(())
}

const PUDDLE_WGSL: &str = r#"
fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
// `to`, how far it is to the middle of a pane, if that is within it.
fn nearer(d: vec2<f32>, to: vec2<f32>) -> vec2<f32> {
    return select(d, to, to.x < 1.8 && to.y < 1.55);
}
// The slope of the rings that a drip from the roof makes now and then.
fn rings(p: vec2<f32>, t: f32) -> vec2<f32> {
    let cell = floor(p / 1.7);
    let seed = hash21(cell);
    let at = (cell + 0.3 + 0.4 * vec2<f32>(seed, hash21(cell + 7.7))) * 1.7;
    let age = fract(t / (3.5 + 3.0 * seed) + seed) * 4.0;
    let d = p - at;
    let r = length(d);
    let wave = sin(r * 60.0 - age * 34.0) * exp(-abs(r - age * 0.42) * 9.0) * exp(-age * 1.3);
    return d / max(r, 0.02) * wave;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let p = in.world_pos;
    let shape = noise2(p.xz * 1.5) * 0.62 + noise2(p.xz * 4.7) * 0.26 + noise2(p.xz * 13.0) * 0.12;
    let level = 0.86 - length(in.uv) + (shape - 0.5) * 1.25;
    let wet = smoothstep(0.0, 0.07, level);
    if (wet < 0.004) { discard; }
    let still = vec2<f32>(noise2(p.xz * 5.0 + t * 0.35), noise2(p.zx * 5.0 - t * 0.31)) - 0.5;
    let tilt = still * 0.010 + rings(p.xz, t) * 0.075;
    let view = normalize(p - scene.camera_pos.xyz);
    let normal = normalize(vec3<f32>(tilt.x, 1.0, tilt.y));
    let ray = reflect(view, normal);
    let roof = model.custom[0];
    // The boards of the roof and, hung under them, the beams.
    let far = (roof.x + roof.y * p.x - p.y) / max(ray.y - roof.y * ray.x, 0.03);
    let q = p + ray * far;
    let low = p + ray * (far * (1.0 - 1.18 / roof.x));
    var seen = relic_probe_light(q - vec3<f32>(0.0, 0.8, 0.0), vec3<f32>(0.0, -1.0, 0.0)) * vec3<f32>(0.30, 0.165, 0.075) * (0.7 + 0.3 * noise2(q.xz * vec2<f32>(0.6, 9.0)));
    if (abs(q.x) > 15.0 || abs(q.z) > 12.0) {
        // A wall: blocks with damp on them, piers and tie beams, warm low down by the lamps.
        let tx = (sign(ray.x) * 15.0 - p.x) / (abs(ray.x) + 1e-4) * sign(ray.x);
        let tz = (sign(ray.z) * 12.0 - p.z) / (abs(ray.z) + 1e-4) * sign(ray.z);
        let w = p + ray * min(abs(tx), abs(tz));
        let side = select(w.z, w.x, abs(tz) < abs(tx));
        let inwards = select(vec3<f32>(0.0, 0.0, -sign(ray.z)), vec3<f32>(-sign(ray.x), 0.0, 0.0), abs(tx) < abs(tz));
        let light = relic_probe_light(w + inwards * 0.7, inwards);
        seen = light * vec3<f32>(0.20, 0.19, 0.17) * (0.55 + 0.9 * noise2(vec2<f32>(side * 0.9, w.y * 0.5)));
        let band = min(abs(w.y - 3.28), abs(w.y - 6.48));
        let pier = abs(fract(side / 4.0 + 0.5) - 0.5) * 4.0;
        seen = mix(seen, light * vec3<f32>(0.34, 0.32, 0.29), max(smoothstep(0.17, 0.13, band), smoothstep(0.18, 0.14, pier)));
        // The opening with polythene over it.
        if (w.z < -11.9) {
            let o = model.custom[10];
            let inside = min(min(w.x - o.x, o.y - w.x), min(w.y - o.z, o.w - w.y));
            let folds = 0.75 + 0.35 * noise2(vec2<f32>(w.x * 3.0, w.y * 0.3));
            seen = mix(seen, model.custom[1].rgb * 0.62 * folds, smoothstep(0.0, 0.06, inside));
        }
    } else {
        var d = vec2<f32>(9.0);
        PANES
        let bay = d.y;
        let pane = d.x;
        if (pane < 1.8) {
            let swirl = noise2(q.xz * 0.9 + t * 0.22) * noise2(q.xz * 2.3 - t * 0.31);
            seen = model.custom[1].rgb * (0.55 + 1.5 * swirl) * model.custom[1].w;
            seen *= 1.0 - 0.85 * smoothstep(0.05, 0.02, min(pane, abs(bay - 0.52)));
        }
        if (abs(fract(low.z / 4.0 + 0.5) - 0.5) * 4.0 < 0.15 && abs(low.z) < 8.3) {
            seen = relic_probe_light(low, vec3<f32>(0.0, -1.0, 0.0)) * vec3<f32>(0.42, 0.23, 0.10);
        }
    }
    // The whale, as the balls it bounces things off.
    for (var i = 2; i < 10; i++) {
        let ball = model.custom[i];
        let to = ball.xyz - p;
        let near = dot(to, ray);
        let miss = length(to - ray * near);
        let hide = smoothstep(ball.w, ball.w * 0.90, miss) * step(0.0, near);
        seen = mix(seen, vec3<f32>(0.40, 0.42, 0.41) * (1.15 - 0.7 * miss / ball.w), hide);
    }
    let facing = clamp(-dot(view, normal), 0.0, 1.0);
    let mirror = 0.06 + 0.94 * pow(1.0 - facing, 3.4);
    let deep = smoothstep(0.02, 0.22, level);
    // Wet concrete is darker; the mirror lies on top of it.
    let dark = wet * mix(0.34, 0.58, deep);
    let floor_tint = vec3<f32>(0.010, 0.011, 0.010);
    let gleam = seen * mirror * deep * 1.7;
    return vec4<f32>(floor_tint + gleam / max(dark, 0.05), dark);
}
"#;

/// Standing water: what it mirrors is worked out from where the skylights, the beams and the
/// whale are.
fn puddles(set: &mut Set<'_, '_>) -> NodeId {
    let mut water = Batch::new();
    for (x, z, r) in PUDDLES {
        let point = |u: f32, v: f32| {
            let d = Vec2::new(u * 2.0 - 1.0, v * 2.0 - 1.0) * 1.35;
            (
                Vec3::new(x + d.x * r, 0.010, z + d.y * r * 0.85),
                d.to_array(),
            )
        };
        water.add(&towards(sheet(1, 1, point), Vec3::Y), Mat4::IDENTITY);
    }
    let slope = roof::lining(1.0) - roof::lining(0.0);
    let panes: String = roof::skylights()
        .map(|(at, _)| {
            format!(
                "d = nearer(d, abs(q.xz - vec2<f32>({:.4}, {:.4})));\n",
                at.x, at.z
            )
        })
        .collect();
    let look = ShaderMaterial::from_fragment(PUDDLE_WGSL.replace("PANES", &panes))
        .with_uniform(0, [roof::lining(0.0), slope, 0.0, 0.0])
        .with_uniform_color_hex(1, 0xbfe0de, 1.9)
        .with_uniform(10, works::OPENING)
        .transparent();
    let mesh = water.finish().into_iter().next().unwrap_or_default();
    let node = set.scene.add(
        Mesh::from_shader(Geometry::custom(mesh), look)
            .with_name("puddles")
            .with_cast_shadow(false),
    );
    set.probe_lit.push(node);
    node
}
