//! The bottom of the sea: sand in ripples, rocks, coral, the pedal boat with the star in it, a diving
//! helmet, and a lamp post like the one up there, lying down.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::plan::{BED, ISLANDS, PEDALO};
use super::water::{SUN, sunken};
use super::{hash, unseen};
use crate::interact::kit::{Parts, plain};
use crate::zone::{BuildCtx, BuildResult, Collider};

const UP: Quat = Quat::IDENTITY;

/// The sand: ripples, grains, the threads of light that run over it, and the soft shades of what hangs
/// between it and the surface. `uv` is metres. Uniforms 0 to 5 = (the middle of a shade, how wide it is,
/// how soft its edge).
const SAND_WGSL: &str = r#"
fn ripple(p: vec2<f32>) -> f32 {
    let bent = p + 1.1 * vec2<f32>(noise2(p * 0.45), noise2(p * 0.45 + 7.0));
    let a = 0.5 + 0.5 * sin(bent.x * 13.0 + bent.y * 3.5 + 2.6 * noise2(p * 0.9));
    let runs = smoothstep(0.15, 0.75, noise2(p * 0.21 + 3.0));
    return pow(a, 1.7) * (0.25 + 0.75 * runs) + 0.5 * noise2(p * 2.7);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.uv;
    let far = length(scene.camera_pos.xyz - in.world_pos);
    let near = exp(-far * 0.045);
    let e = 0.03 + far * 0.0018;
    let h = ripple(p);
    let slope = vec2<f32>(ripple(p + vec2<f32>(e, 0.0)) - h, ripple(p + vec2<f32>(0.0, e)) - h) / e;
    let n = normalize(normalize(in.world_normal) - vec3<f32>(slope.x, 0.0, slope.y) * 0.055 * (0.25 + 0.75 * near));
    let grain = noise2(p * 95.0) * 0.5 + noise2(p * 41.0 + 5.0) * 0.5;
    let broad = noise2(p * 0.12 + 20.0) * 0.6 + noise2(p * 0.55) * 0.4;
    var sand = mix(vec3<f32>(0.40, 0.33, 0.22), vec3<f32>(0.66, 0.58, 0.42), broad);
    sand *= 0.78 + 0.30 * h * 0.7 + 0.22 * (grain - 0.5) * near;
    // Bits of shell.
    let i = floor(p * 5.0);
    let bit = smoothstep(0.17, 0.10, length(fract(p * 5.0) - 0.3 - 0.4 * hash22(i))) * step(0.955, hash21(i + 8.0));
    sand = mix(sand, vec3<f32>(0.86, 0.82, 0.76), bit * near);
    var shade = 1.0;
    for (var k = 0; k < 6; k++) {
        let one = model.custom[k];
        let off = length(p - one.xy);
        shade *= 1.0 - 0.72 * smoothstep(one.z + one.w, one.z - one.w, off);
    }
    let light = daylight(in.world_pos, n);
    let round = water_colour(n) * 1.25;
    return vec4<f32>(drowned(sand * mix(round, light, shade) * 1.15, in.world_pos), 1.0);
}
"#;

/// Brain coral: walls and valleys that wind over a dome, pale on the walls and green in the valleys.
const BRAIN_WGSL: &str = r#"
fn walls(p: vec3<f32>) -> f32 {
    let q = p * 9.0;
    let bent = q + 1.3 * vec3<f32>(noise2(p.yz * 5.0), noise2(p.zx * 5.0 + 3.0), noise2(p.xy * 5.0 + 6.0));
    // A maze: the edge between two noises is one long wall that never crosses itself.
    let a = noise2(bent.xz) + noise2(bent.zy + 9.0) + noise2(bent.yx + 21.0) - 1.5;
    return smoothstep(0.0, 0.9, abs(sin(a * 11.0)));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let far = length(scene.camera_pos.xyz - in.world_pos);
    let near = exp(-far * 0.07);
    let up = normalize(in.world_normal);
    let p = in.world_pos;
    let e = 0.006 + far * 0.0008;
    let h = walls(p);
    let slope = vec3<f32>(walls(p + vec3<f32>(e, 0.0, 0.0)), walls(p + vec3<f32>(0.0, e, 0.0)), walls(p + vec3<f32>(0.0, 0.0, e))) - h;
    let n = normalize(up - (slope - up * dot(slope, up)) / e * 0.022 * near);
    var c = mix(vec3<f32>(0.10, 0.17, 0.07), vec3<f32>(0.66, 0.52, 0.24), h * near + 0.62 * (1.0 - near));
    c *= 0.8 + 0.3 * noise2(p.xz * 37.0 + p.y * 21.0);
    let low = 0.45 + 0.55 * smoothstep(-0.2, 0.6, up.y);
    return vec4<f32>(drowned(c * (daylight(p, n) * 1.1 + water_colour(n) * 0.35) * low, p), 1.0);
}
"#;

/// The shades of the islands on the sand, for the uniforms of its shader.
fn shades() -> [[f32; 4]; 6] {
    ISLANDS.map(|island| {
        let up = island.at.y - BED;
        let at = island.at - SUN * (up / SUN.y);
        // The higher it hangs, the softer: the swell scatters the light.
        [at.x, at.z, island.radius * 0.92, 0.6 + 0.045 * up]
    })
}

/// How high the sand lies at `(x, z)`.
fn sand(x: f32, z: f32) -> f32 {
    let dunes = 0.55 * (x * 0.13 + 1.3 * (z * 0.07).sin()).sin() * (z * 0.11 + 0.4).cos();
    let far = Vec2::new(x, z).length();
    let rises = ((far - 34.0) / 30.0).clamp(0.0, 1.0).powi(2) * 9.0;
    // Level round the boat, where one has to get at things.
    let off = Vec2::new(x - PEDALO.x, z - PEDALO.z).length();
    BED + dunes * ((off - 2.0) / 5.0).clamp(0.0, 1.0) + rises
}

/// Adds it all. Returns what is there only in the sea.
pub fn add(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    colliders: &mut Vec<Collider>,
) -> BuildResult<Vec<NodeId>> {
    let mut of = |scene: &mut Scene, dir: &str, name: &str, tile: f32| {
        (ctx.assets.material(scene, dir, name, tile)).map(|look| look.with_rim(0.0))
    };
    let stone = of(scene, "pier", "rock", 2.6)?.with_color_hex(0xa8a4a0);
    let paint = of(scene, "links", "tram_paint", 1.4)?;
    let brass = of(scene, "links", "tram_brass", 1.0)?.with_metallic(1.0);
    let steel = of(scene, "links", "rust_steel", 1.6)?;

    colliders.push(Collider::cuboid(
        Vec3::new(0.0, BED - 0.5, 0.0),
        Vec3::new(120.0, 1.0, 120.0),
    ));
    let mut look = sunken(false, &[SAND_WGSL]);
    look.uniforms[..6].copy_from_slice(&shades());
    let [branches, brains, fans, sponges] = corals();
    let mut nodes = vec![
        scene.add(unseen(Geometry::custom(dunes()), look, "sea-bed")),
        scene.add(unseen(
            Geometry::custom(brains),
            sunken(false, &[BRAIN_WGSL]),
            "brain-coral",
        )),
    ];
    let mut put = |scene: &mut Scene, mesh: MeshData, look: StandardMaterial, name: &str| {
        // What coral and brass on the sand would cast is lost in the threads of light.
        let casts = name.starts_with("sea-rocks") || name.starts_with("pedal");
        let mesh = Mesh::new(Geometry::custom(mesh), look).with_name(name);
        nodes.push(scene.add(mesh.with_cast_shadow(casts)));
    };
    put(scene, rocks(), stone, "sea-rocks");
    let coral = |hex: u32| {
        plain(hex, 0.9, 0.0)
            .with_double_sided(true)
            .with_translucency(0.25, 0xffc0a0)
    };
    put(scene, branches, coral(0xe06a4a), "coral");
    put(scene, fans, coral(0xa84a9a), "coral");
    put(scene, sponges, coral(0x5a78c8), "coral");

    let (mut red, mut white, mut iron, mut gilt, mut glass) = (
        Parts::new(),
        Parts::new(),
        Parts::new(),
        Parts::new(),
        Parts::new(),
    );
    pedal_boat(&mut red, &mut white, &mut iron);
    colliders.push(Collider::cuboid(
        PEDALO + Vec3::Y * 0.35,
        Vec3::new(1.55, 0.7, 2.5),
    ));
    helmet(&mut gilt, &mut glass);
    lying_lamp(&mut iron);
    put(
        scene,
        red.mesh(),
        paint.with_color_hex(0xd04a34),
        "pedal-boat",
    );
    put(
        scene,
        white.mesh(),
        paint.with_color_hex(0xeee4cc),
        "pedal-boat",
    );
    put(scene, iron.mesh(), steel, "sunken-iron");
    put(scene, gilt.mesh(), brass, "diving-helmet");
    let pane = plain(0x0c2a30, 0.12, 0.0).with_clearcoat(1.0, 0.05);
    put(scene, glass.mesh(), pane, "helmet-glass");
    Ok(nodes)
}

fn dunes() -> MeshData {
    const CELLS: u16 = 96;
    const WIDE: f32 = 170.0;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=CELLS {
        for i in 0..=CELLS {
            let k = Vec2::new(f32::from(i), f32::from(j)) / f32::from(CELLS) * 2.0 - 1.0;
            // Finer in the middle.
            let at = k * (0.35 + 0.65 * k.abs()) * WIDE * 0.5;
            let y = sand(at.x, at.y);
            let slope = |dx: f32, dz: f32| sand(at.x + dx, at.y + dz) - y;
            let n = Vec3::new(-slope(0.3, 0.0), 0.3, -slope(0.0, 0.3)).normalize();
            let p = Vec3::new(at.x, y, at.y);
            (mesh.vertices).push(Vertex::new(p.to_array(), n.to_array(), at.to_array()));
        }
    }
    let row = CELLS + 1;
    for j in 0..CELLS {
        for i in 0..CELLS {
            let a = j * row + i;
            (mesh.indices).extend([a, a + row, a + 1, a + 1, a + row, a + row + 1]);
        }
    }
    mesh
}

/// Where rocks lie in heaps, how large, and which grow coral.
const HEAPS: [(f32, f32, f32); 11] = [
    (-10.5, 1.0, 1.5),
    (-1.0, 8.5, 1.3),
    (3.0, -3.0, 1.9),
    (-14.0, 13.0, 2.4),
    (12.0, 6.0, 2.6),
    (8.0, 18.0, 2.0),
    (-4.0, -13.0, 2.3),
    (18.0, -8.0, 3.1),
    (-20.0, -6.0, 3.0),
    (-9.0, 25.0, 2.7),
    (24.0, 14.0, 3.2),
];

fn rocks() -> MeshData {
    let mut parts = Parts::new();
    for (heap, (x, z, size)) in HEAPS.iter().enumerate() {
        for k in 0..5_u32 {
            let seed = heap as u32 * 9 + k;
            let roll = |j: u32| hash(seed, 940 + j);
            let a = k as f32 * 2.399 + heap as f32;
            let far = size * 0.8 * (k as f32 / 5.0).sqrt();
            let r = size * (0.62 - 0.08 * k as f32) * (0.8 + 0.4 * roll(1));
            let at = Vec3::new(x + a.cos() * far, 0.0, z + a.sin() * far);
            let at = at.with_y(sand(at.x, at.z) + r * 0.22);
            let turn = Quat::from_rotation_y(roll(2) * TAU) * Quat::from_rotation_x(roll(3) - 0.5);
            // A ball with its sides knocked off.
            parts.sheet(26, 16, |u, v| {
                let (a, b) = (u * TAU, (v - 0.5) * std::f32::consts::PI);
                let d = Vec3::new(a.cos() * b.cos(), -b.sin(), a.sin() * b.cos());
                let mut far = 1.0_f32;
                for face in 0..9_u32 {
                    let h = |j: u32| hash(seed * 11 + face, 950 + j) * 2.0 - 1.0;
                    let n = Vec3::new(h(1), h(2), h(3)).normalize_or(Vec3::Y);
                    let cut = 0.62 + 0.24 * (h(4) * 0.5 + 0.5);
                    let toward = d.dot(n);
                    if toward > 0.05 {
                        far = far.min(cut / toward);
                    }
                }
                let lumps = 0.03 * ((a * 7.0 + b * 5.0).sin() + (a * 11.0 - b * 9.0).cos());
                let p = turn * (d * (far + lumps * b.cos()) * r * Vec3::new(1.15, 0.85, 1.0));
                (at + p, [u * r * 5.0, v * r * 3.0])
            });
        }
    }
    parts.mesh()
}

/// Antlers, brains, fans and tubes.
fn corals() -> [MeshData; 4] {
    let mut all = [Parts::new(), Parts::new(), Parts::new(), Parts::new()];
    for (heap, (x, z, size)) in HEAPS.iter().enumerate() {
        for k in 0..7_u32 {
            let seed = heap as u32 * 31 + k;
            let roll = |j: u32| hash(seed, 970 + j);
            let a = k as f32 * 2.399 + 0.7;
            let far = size * (0.55 + 0.75 * roll(1));
            let at = Vec3::new(x + a.cos() * far, 0.0, z + a.sin() * far);
            let at =
                at.with_y(sand(at.x, at.z) + size * 0.34 * (1.35 - far / size).max(0.0) - 0.06);
            let grown = (0.55 + 0.6 * roll(2)) * size.sqrt() * 0.62;
            match (seed + heap as u32) % 4 {
                0 => antler(
                    &mut all[0],
                    at,
                    Vec3::Y,
                    grown * 0.42,
                    grown * 0.075,
                    4,
                    seed,
                ),
                1 => {
                    all[1].egg(
                        Vec3::new(grown * 0.52, grown * 0.38, grown * 0.48),
                        at + Vec3::Y * grown * 0.16,
                        Quat::from_rotation_y(roll(3) * TAU),
                    );
                }
                2 => fan(&mut all[2], at, grown, roll(4) * TAU),
                _ => {
                    for j in 0..6_u32 {
                        let b = j as f32 * 1.1 + roll(5);
                        let out = Vec3::new(b.cos(), 0.0, b.sin());
                        let foot = at + out * grown * 0.10;
                        let tall = grown * (0.5 + 0.7 * hash(seed * 7 + j, 980));
                        let turn =
                            Quat::from_rotation_arc(Vec3::Y, (Vec3::Y + out * 0.32).normalize());
                        let r = grown * 0.085;
                        all[3].turned(
                            &[
                                (0.0, 0.0),
                                (r * 0.7, 0.0),
                                (r, tall * 0.7),
                                (r * 1.18, tall),
                                (r * 0.86, tall * 0.99),
                                (r * 0.7, tall * 0.6),
                                (0.0, tall * 0.5),
                            ],
                            12,
                            foot,
                            turn,
                        );
                    }
                }
            }
        }
    }
    all.map(Parts::mesh)
}

/// One branch of a coral, and the two or three that grow out of it.
fn antler(into: &mut Parts, from: Vec3, way: Vec3, long: f32, wide: f32, more: u32, seed: u32) {
    let to = from + way * long;
    // A little into the next one, and round at its tips.
    into.cone(from - way * wide * 0.4, to, wide, wide * 0.74, 6);
    if more == 0 {
        into.cone(to, to + way * wide * 0.6, wide * 0.74, wide * 0.2, 6);
        return;
    }
    let side = way.any_orthonormal_vector();
    let forks = if more > 2 { 3 } else { 2 };
    for k in 0..forks {
        let a = (k as f32 + hash(seed * 5 + more, 990 + k)) / forks as f32 * TAU;
        let out = Quat::from_axis_angle(way, a) * side;
        let next = (way + out * 0.62 + Vec3::Y * 0.22).normalize();
        antler(
            into,
            to,
            next,
            long * 0.74,
            wide * 0.74,
            more - 1,
            seed * 3 + k,
        );
    }
}

/// A sea fan: a sheet of branches in one plane.
fn fan(into: &mut Parts, foot: Vec3, size: f32, turn: f32) {
    let across = Vec3::new(turn.cos(), 0.0, turn.sin());
    let mut tips = vec![(foot, Vec2::new(0.0, 1.0))];
    for level in 0..5 {
        let mut next = Vec::new();
        for (from, way) in tips {
            let long = size * 0.30 * 0.86_f32.powi(level);
            let to = from + across * way.x * long + Vec3::Y * way.y * long;
            let wide = size * 0.022 * 0.72_f32.powi(level);
            into.cone(from, to, wide, wide * 0.8, 5);
            for lean in [-0.36, 0.36_f32] {
                next.push((to, Vec2::from_angle(lean).rotate(way)));
            }
        }
        tips = next;
    }
}

/// The pedal boat: two floats, a tub with two seats, the wheel and the tiller. The star lies between
/// the seats.
fn pedal_boat(red: &mut Parts, white: &mut Parts, iron: &mut Parts) {
    let turn = Quat::from_rotation_z(0.07) * Quat::from_rotation_x(-0.05);
    let p = |x: f32, y: f32, z: f32| PEDALO + turn * Vec3::new(x, y, z);
    for side in [-1.0, 1.0_f32] {
        // A float: round, and drawn up to a point in front.
        let hull = |u: f32, v: f32| {
            let z = -1.5 + 3.0 * v;
            let body = (1.0 - ((v - 0.55) / 0.55).abs().powf(2.6)).max(0.0).sqrt();
            let lift = 0.30 * (1.0 - v / 0.32).max(0.0).powi(2);
            let (s, c) = (u * TAU).sin_cos();
            let q = p(
                side * 0.56 + c * 0.24 * body,
                0.20 + lift + s * 0.21 * body,
                z,
            );
            (q, [u * 1.4, v * 3.0])
        };
        white.sheet(24, 30, hull);
        red.sheet(24, 30, |u, v| {
            let (q, uv) = hull(u, v * 0.96 + 0.02);
            let stripe = (q - p(side * 0.56, 0.20, -1.5 + 3.0 * v)) * 1.012;
            let up = p(side * 0.56, 0.20, -1.5 + 3.0 * v) + stripe;
            // Only the upper half is red.
            (
                if (u * TAU).sin() > 0.12 {
                    up
                } else {
                    p(side * 0.56, 0.30, -1.5 + 3.0 * v)
                },
                uv,
            )
        });
    }
    white.block(Vec3::new(1.35, 0.07, 1.75), 0.03, p(0.0, 0.42, 0.10), turn);
    for x in [-0.36, 0.36] {
        red.block(Vec3::new(0.50, 0.09, 0.46), 0.04, p(x, 0.56, 0.52), turn);
        let back = turn * Quat::from_rotation_x(0.28);
        red.block(Vec3::new(0.50, 0.56, 0.08), 0.035, p(x, 0.84, 0.80), back);
        for s in [-1.0, 1.0] {
            let hub = p(x, 0.62, -0.42);
            let foot = hub + turn * Vec3::new(s * 0.13, s * 0.13, 0.05);
            iron.rod(hub + turn * Vec3::new(s * 0.04, 0.0, 0.0), foot, 0.014, 7);
            white.block(Vec3::new(0.10, 0.03, 0.08), 0.01, foot, turn);
        }
    }
    iron.rod(p(-0.62, 0.62, -0.42), p(0.62, 0.62, -0.42), 0.017, 9);
    for x in [-0.62, 0.62] {
        iron.rod(p(x, 0.42, -0.42), p(x, 0.62, -0.42), 0.02, 8);
    }
    iron.bent(
        &[p(0.0, 0.45, -0.1), p(0.0, 0.86, 0.02), p(0.0, 0.92, 0.22)],
        0.014,
        8,
    );
    red.bead(0.035, p(0.0, 0.92, 0.23), UP);
    // The number it was called back by.
    white.turned(
        &[(0.0, 0.0), (0.20, 0.0), (0.20, 0.02), (0.0, 0.02)],
        24,
        p(0.0, 0.62, -0.72),
        turn * Quat::from_rotation_x(-1.2),
    );
}

/// A brass diving helmet, half in the sand.
fn helmet(gilt: &mut Parts, glass: &mut Parts) {
    let foot = Vec3::new(-2.6, 0.0, 5.4);
    let at = foot.with_y(sand(foot.x, foot.z) - 0.05);
    let turn = Quat::from_rotation_y(2.5) * Quat::from_rotation_x(-0.22);
    let p = |v: Vec3| at + turn * v;
    gilt.turned(
        &[
            (0.0, 0.0),
            (0.31, 0.0),
            (0.33, 0.05),
            (0.26, 0.13),
            (0.185, 0.17),
            (0.185, 0.21),
            (0.215, 0.215),
            (0.215, 0.25),
            (0.19, 0.255),
            (0.225, 0.34),
            (0.232, 0.43),
            (0.205, 0.53),
            (0.145, 0.60),
            (0.06, 0.635),
            (0.0, 0.64),
        ],
        36,
        at,
        turn,
    );
    let middle = Vec3::Y * 0.42;
    for (way, r) in [
        (Vec3::Z, 0.095),
        (Vec3::new(0.94, 0.0, 0.34), 0.072),
        (Vec3::new(-0.94, 0.0, 0.34), 0.072),
        (Vec3::new(0.0, 0.80, 0.60), 0.06),
    ] {
        let way = way.normalize();
        let face = middle + way * 0.235;
        let out = turn * way;
        gilt.ring(p(face), out, r, 0.017);
        gilt.ring(p(face - way * 0.03), out, r * 1.06, 0.014);
        glass.turned(
            &[(r, 0.0), (r * 0.7, 0.010), (0.0, 0.014)],
            20,
            p(face - way * 0.008),
            Quat::from_rotation_arc(Vec3::Y, out),
        );
        let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
        for k in [-1.0, 0.0, 1.0] {
            let bar = face + way * 0.022 + way.cross(side) * (k * r * 0.5);
            gilt.rod(p(bar - side * r * 0.9), p(bar + side * r * 0.9), 0.005, 6);
        }
    }
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        gilt.bead(
            0.017,
            p(Vec3::new(a.cos() * 0.285, 0.105, a.sin() * 0.285)),
            UP,
        );
    }
}

/// One of the park's lamp posts, fallen over.
fn lying_lamp(iron: &mut Parts) {
    let foot = Vec3::new(3.4, 0.0, 5.0);
    let foot = foot.with_y(sand(foot.x, foot.z) + 0.12);
    let turn = Quat::from_rotation_y(0.9) * Quat::from_rotation_z(-1.46);
    iron.turned(
        &[
            (0.0, 0.0),
            (0.24, 0.0),
            (0.20, 0.5),
            (0.11, 0.7),
            (0.06, 1.3),
            (0.05, 4.4),
            (0.10, 4.46),
            (0.05, 4.55),
            (0.16, 4.7),
            (0.0, 4.72),
        ],
        16,
        foot,
        turn,
    );
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU;
        let at = |r: f32, y: f32| foot + turn * Vec3::new(a.cos() * r, y, a.sin() * r);
        iron.rod(at(0.15, 4.7), at(0.24, 5.2), 0.012, 6);
    }
}
