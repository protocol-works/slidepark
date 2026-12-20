//! The tiles that have come off the walls. The holes they left, with the bed, the render and the
//! brick behind it, are worked out in [`broken.wgsl`](broken.wgsl); this adds, today only, those
//! that still hang by a corner or have slipped, and the heap of the others on the deck below.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::Mats;
use super::silt::{hash, noise};
use super::skin::{self, GONE, Place, below};
use crate::interact::kit::Parts;

pub(super) const WGSL: &str = include_str!("broken.wgsl");

/// How thick a tile is: the shader's `THICK`, less its bed.
const THICK: f32 = 0.0085;

/// Where a tile's own skin has its colour, and whether it is glazed.
const TINT: usize = 10;

/// A piece of tile, lit as the wall behind it is: the light probes in a wall are dark, so it asks
/// those further into the room.
const PIECE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let n = normalize(in.world_normal);
    let eye = normalize(scene.camera_pos.xyz - p);
    let sun = normalize(model.custom[0].xyz);
    var middle = vec3<f32>(0.0, p.y + 0.6, clamp(p.z, -10.8, 4.3));
    if (p.z > 5.78) { middle.z = clamp(p.z, 7.2, 12.3); } else if (p.z < -12.22) { middle.z = clamp(p.z, -18.9, -13.6); }
    let room = p + normalize(middle - p) * 0.55;
    let glazed = model.custom[10].w;
    let own = textureSample(tex0, tex_sampler, in.uv * model.custom[1].w).rgb;
    let dust = 0.5 + 0.5 * noise((p.xz + p.yy) * 23.0);
    var rgb = mix(vec3<f32>(dust), own, glazed) * model.custom[10].rgb;
    rgb *= relic_probe_light(room, n) + vec3<f32>(1.97, 1.86, 1.80) * max(dot(n, sun), 0.0) * sunlit(p + n * 0.01, sun);
    let away = 1.0 - max(dot(n, eye), 0.0);
    rgb += relic_probe_ambient(room) * (0.03 + 0.5 * pow(away, 4.0)) * glazed;
    return vec4<f32>(rgb, 1.0);
}
"#;

/// The skin of pieces of `colour`: with the glaze of a wall, or bare clay.
fn piece(colour: u32, glaze: Option<&StandardMaterial>) -> ShaderMaterial {
    let shader = ShaderMaterial::from_fragment(skin::source(PIECE_WGSL));
    let shader = skin::lit(shader, 1.0, glaze.map_or(1.0, |m| m.uv_scale[0]))
        .with_uniform_color_hex(TINT, colour, if glaze.is_some() { 1.0 } else { 0.0 });
    match glaze.and_then(|m| m.albedo_map) {
        Some(map) => shader.with_texture(0, map),
        None => shader,
    }
}

/// A number from 0 to 1 that is always the same for the same two.
fn chance(a: usize, b: usize) -> f32 {
    ((a as f32 * 12.9898 + b as f32 * 78.233 + 1.7).sin() * 43_758.547)
        .fract()
        .abs()
}

/// Side of the tiles a patch is in: the plunge room has small ones.
fn side(gone: &[f32; 4]) -> f32 {
    if (8.0..12.0).contains(&gone[0]) {
        0.05
    } else {
        0.15
    }
}

/// The twin of `from_middle` in the shader: how far `m` is from the middle of a patch, its edge
/// being at 1.
fn from_middle(m: Vec2, gone: &[f32; 4]) -> f32 {
    let (middle, swapped) = (Vec2::new(gone[1], gone[2]), Vec2::new(gone[2], gone[1]));
    let q = m - middle;
    let a = TAU * hash(middle * 5.0 + 1.0);
    let way = Vec2::from_angle(a);
    let drawn = hash(swapped * 3.0 + 2.0);
    let first = Vec2::new(
        q.dot(way) / (1.0 + 0.50 * drawn),
        q.dot(way.perp()) * (1.0 + 0.55 * drawn),
    );
    let b = a + 1.2 + 3.6 * hash(middle * 2.0 + 7.0);
    let second = (q - Vec2::from_angle(b) * gone[3] * 0.95).length();
    let second = second * (1.55 + 1.1 * hash(swapped + 4.0));
    first.length().min(second) / gone[3]
}

/// The twin of `holds` in the shader: below 0 the tile in `cell` has gone, above 1 it is whole.
fn holds(cell: Vec2, gone: &[f32; 4]) -> f32 {
    let size = side(gone);
    let (middle, swapped) = (Vec2::new(gone[1], gone[2]), Vec2::new(gone[2], gone[1]));
    let m = (cell + 0.5) * size;
    let lobes = noise(m * 3.1 + middle * 7.0) - 0.5;
    let luck = hash(cell + middle * 3.0) - 0.5;
    let far = from_middle(m, gone);
    let k = (far + 0.62 * lobes + 0.34 * luck - 0.84) / 0.24;
    if gone[3] > 0.3 && k <= 0.0 && far > 0.25 && hash(cell + swapped * 2.0 + 23.0) > 0.93 {
        return 1.2;
    }
    if k > 0.0 && k < 1.0 && hash(cell + 51.0) > 0.45 {
        return if k > 0.5 { 1.01 } else { -0.01 };
    }
    k
}

/// What is left of a tile `size` metres wide once it has been cut along lines, each a direction
/// and how far from the middle the cut is. The corners go round against the clock.
fn cut(size: f32, lines: &[(f32, f32)]) -> Vec<Vec2> {
    let h = size * 0.5 - 0.0015;
    let mut left = vec![
        Vec2::new(-h, -h),
        Vec2::new(h, -h),
        Vec2::new(h, h),
        Vec2::new(-h, h),
    ];
    for (turn, off) in lines {
        let way = Vec2::from_angle(*turn);
        let inside = |p: Vec2| off * size - p.dot(way);
        let mut kept = Vec::with_capacity(left.len() + 1);
        for (k, a) in left.iter().enumerate() {
            let b = left[(k + 1) % left.len()];
            let (da, db) = (inside(*a), inside(b));
            if da >= 0.0 {
                kept.push(*a);
            }
            if (da >= 0.0) != (db >= 0.0) {
                kept.push(a.lerp(b, da / (da - db)));
            }
        }
        left = kept;
    }
    left
}

/// Tiles and pieces of them: the glaze, of large ones and of small, and the clay of their edges
/// and backs.
#[derive(Default)]
struct Heap {
    glaze: Parts,
    small: Parts,
    clay: Parts,
    count: usize,
}

impl Heap {
    /// Adds the piece with the corners `outline`, its glaze facing `+Z` of `at`.
    fn piece(&mut self, outline: &[Vec2], size: f32, at: Mat4) {
        let count = outline.len();
        if count < 3 {
            return;
        }
        // Each shows another tile of the picture of its wall, without the joints.
        self.count += 1;
        let pick = |n: usize| (chance(self.count, n) * 16.0).floor() + 0.5;
        let own = Vec2::new(pick(1), pick(2)) * size;
        let middle = outline.iter().copied().sum::<Vec2>() / count as f32;
        let mut face = MeshData::new(Vec::new(), Vec::new());
        let mut body = MeshData::new(Vec::new(), Vec::new());
        // The glaze falls off a little towards the edge.
        for (inset, z, flat) in [(0.0, THICK - 0.0014, 0.55), (0.16, THICK, 1.0)] {
            for p in outline {
                let out = (*p - middle).normalize_or_zero() * (1.0 - flat);
                let q = p.lerp(middle, inset);
                let n = Vec3::new(out.x, out.y, flat).normalize_or(Vec3::Z);
                face.vertices.push(Vertex::new(
                    [q.x, q.y, z],
                    n.to_array(),
                    (own + q * 0.93).to_array(),
                ));
            }
        }
        let n = count as u16;
        for i in 0..n {
            let j = (i + 1) % n;
            face.indices.extend([i, j, n + i, j, n + j, n + i]);
            if i > 0 && j > 0 {
                face.indices.extend([n, n + i, n + j]);
            }
        }
        for (k, a) in outline.iter().enumerate() {
            let b = outline[(k + 1) % count];
            let way = (b - a).normalize_or_zero();
            let out = [way.y, -way.x, 0.0];
            let first = body.vertices.len() as u16;
            for (p, z) in [
                (*a, 0.0),
                (b, 0.0),
                (b, THICK - 0.0014),
                (*a, THICK - 0.0014),
            ] {
                body.vertices
                    .push(Vertex::new([p.x, p.y, z], out, [p.x + z, p.y]));
            }
            body.indices
                .extend([0, 1, 2, 0, 2, 3].map(|i: u16| first + i));
        }
        let first = body.vertices.len() as u16;
        for p in outline {
            body.vertices
                .push(Vertex::new([p.x, p.y, 0.0], [0.0, 0.0, -1.0], p.to_array()));
        }
        for i in 1..n - 1 {
            body.indices.extend([first, first + i + 1, first + i]);
        }
        let glaze = if size > 0.1 {
            &mut self.glaze
        } else {
            &mut self.small
        };
        glaze.add(&face, at);
        self.clay.add(&body, at);
    }
}

/// The directions of the wall at `place`, so that `+Z` looks into the room and `+Y` up.
fn upright(place: &Place) -> Quat {
    Quat::from_mat4(&Mat4::from_cols(
        Vec3::Y.cross(place.out).extend(0.0),
        Vec3::Y.extend(0.0),
        place.out.extend(0.0),
        Vec3::ZERO.extend(1.0),
    ))
}

/// The tiles that have not quite fallen yet, with how strongly each was chosen.
fn hanging(heap: &mut Heap, k: usize, gone: &[f32; 4], place: &Place) {
    let size = side(gone);
    let reach = (gone[3] * 2.05 / size).ceil() as i32;
    let middle = (Vec2::new(gone[1], gone[2]) / size).floor();
    let mut by_the_top = Vec::new();
    let mut slipped = Vec::new();
    // The tile it hangs from or stands on has to be firm; where none is, a looser one must do.
    for firm in [1.0, 0.5, 0.0] {
        for i in -reach..=reach {
            for j in -reach..=reach {
                let cell = middle + Vec2::new(i as f32, j as f32);
                let luck = hash(cell + 91.0);
                if !(-1.6..0.0).contains(&holds(cell, gone)) {
                    continue;
                }
                if holds(cell + Vec2::Y, gone) > firm {
                    by_the_top.push((luck, cell));
                } else if holds(cell - Vec2::Y, gone) > firm {
                    slipped.push((luck, cell));
                }
            }
        }
        if !(by_the_top.is_empty() && slipped.is_empty()) {
            break;
        }
    }
    let wall = upright(place);
    let at = |q: Vec2, n: f32| {
        place.foot + place.along * (q.x - gone[1]) + Vec3::Y * q.y + place.out * n
    };
    // Along the wall the way the piece sees it, which may be against the world's.
    let sign = (wall * Vec3::X).dot(place.along);
    for list in [&mut by_the_top, &mut slipped] {
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    let most = if size > 0.1 { 2 } else { 5 };
    for (n, (luck, cell)) in by_the_top.iter().take(most).enumerate() {
        // It turns about the corner that still sticks, and leans out from there.
        let corner = if luck * 7.0 % 1.0 > 0.5 { 1.0 } else { -1.0 };
        let h = size * 0.5;
        let pin = Vec2::new(corner * h * 0.8, h * 0.94);
        let turn = wall
            * Quat::from_rotation_z(-corner * (0.07 + 0.20 * chance(k, 60 + n)))
            * Quat::from_rotation_x(-(0.12 + 0.22 * chance(k, 70 + n)));
        let hold = at(
            (*cell + 0.5) * size + Vec2::new(sign * pin.x, pin.y),
            -0.002,
        );
        let place = Mat4::from_rotation_translation(turn, hold)
            * Mat4::from_translation(Vec3::new(-pin.x, -pin.y, 0.0));
        let lines = [(
            -FRAC_PI_2 - corner * (0.3 + 0.8 * chance(k, 80 + n)),
            0.18 + 0.25 * chance(k, 90 + n),
        )];
        let broken = chance(k, 64 + n) > 0.45;
        heap.piece(&cut(size, if broken { &lines } else { &[] }), size, place);
    }
    for (n, (luck, cell)) in slipped.iter().take(most / 2 + 1).enumerate() {
        // It stands on the edge of the one below and leans back on the bed.
        let turn = wall * Quat::from_rotation_z((luck - 0.2) * 0.9) * Quat::from_rotation_x(-0.035);
        let off = Vec2::new(size * 0.3 * (chance(k, 95 + n) - 0.5), size * 0.07);
        let lines = [(FRAC_PI_2 + 1.1 * (chance(k, 97 + n) - 0.5), 0.12)];
        heap.piece(
            &cut(size, &lines),
            size,
            Mat4::from_rotation_translation(turn, at((*cell + 0.5) * size + off, -0.001)),
        );
    }
}

/// What lies below: whole tiles and pieces, glaze up or clay up, some leaning on the wall.
fn fallen(heap: &mut Heap, k: usize, gone: &[f32; 4], place: &Place) {
    let size = side(gone);
    let small = size < 0.1;
    let count = (5.0 + gone[3] * if small { 60.0 } else { 26.0 }) as usize;
    for j in 0..count {
        let h = |n: usize| chance(k * 31 + j, n);
        let along = place.along * ((h(2) + h(3) - 1.0) * (gone[3] * 1.15));
        let whole = h(4) < 0.28;
        let turned = TAU * h(5);
        let lines = [
            (turned, 0.02 + 0.34 * h(6)),
            (turned + 1.3 + 1.6 * h(7), 0.04 + 0.36 * h(8)),
        ];
        let outline = cut(
            size,
            if whole {
                &[]
            } else {
                &lines[..1 + usize::from(h(9) > 0.4)]
            },
        );
        let matrix = if h(10) > 0.78 && !small {
            // On its edge against the wall.
            let lean = 0.22 + 0.2 * h(11);
            let turn = upright(place)
                * Quat::from_rotation_x(-lean)
                * Quat::from_rotation_z((h(12) - 0.5) * 0.3);
            let low = outline.iter().map(|p| -p.y).fold(0.0_f32, f32::max);
            Mat4::from_rotation_translation(
                turn,
                place.foot
                    + along
                    + place.out * (0.004 + (low + size * 0.5) * lean.sin())
                    + Vec3::Y * (low * lean.cos()),
            )
        } else {
            let near = h(0) * h(1);
            let lean = if h(13) > 0.6 { 0.30 * h(14) } else { 0.02 };
            let up = if h(15) > 0.4 { -FRAC_PI_2 } else { FRAC_PI_2 };
            let turn = Quat::from_rotation_y(TAU * h(16))
                * Quat::from_rotation_x(lean)
                * Quat::from_rotation_x(up);
            let lift = if up < 0.0 { 0.001 } else { THICK + 0.001 };
            Mat4::from_rotation_translation(
                turn,
                place.foot
                    + along
                    + place.out * (0.06 + 0.50 * near)
                    + Vec3::Y * (lift + 0.5 * size * lean.sin()),
            )
        };
        heap.piece(&outline, size, matrix);
    }
}

/// The crumbs of the bed, finer and further.
fn crumbs(parts: &mut Parts, k: usize, gone: &[f32; 4], place: &Place, seed: usize) {
    for j in 0..(16.0 + gone[3] * 70.0) as usize {
        let h = |n: usize| chance(k * 47 + j, n + seed);
        let r = 0.0035 + 0.013 * h(0) * h(1) * h(8);
        let at = place.foot
            + place.along * ((h(2) + h(3) - 1.0) * gone[3] * 1.5)
            + place.out * (0.015 + 0.62 * h(4) * h(5))
            + Vec3::Y * r * 0.4;
        parts.cuboid(
            Vec3::new(r * 2.0, r * 1.2, r * 1.6),
            at,
            Quat::from_rotation_y(TAU * h(6)) * Quat::from_rotation_x(0.6 * h(7)),
        );
    }
}

/// Adds them all.
pub(super) fn build(scene: &mut Scene, mats: &Mats) -> Vec<NodeId> {
    let (mut loose, mut down) = (Heap::default(), Heap::default());
    let (mut glue, mut sand) = (Parts::new(), Parts::new());
    for (k, gone) in GONE.iter().enumerate() {
        let Some(place) = below(gone) else {
            continue;
        };
        hanging(&mut loose, k, gone, &place);
        fallen(&mut down, k, gone, &place);
        crumbs(&mut glue, k, gone, &place, 20);
        crumbs(&mut sand, k, gone, &place, 40);
    }
    let (large, small) = (
        piece(0xd2cfc2, Some(&mats.wall)),
        piece(0xd2d4c8, Some(&mats.pool)),
    );
    let clay = piece(0xa08c6c, None);
    let mut nodes = Vec::new();
    let mut add = |parts: Parts, shader: &ShaderMaterial, name: &str| {
        let mesh = Mesh::from_shader(Geometry::custom(parts.mesh()), shader.clone());
        nodes.push(scene.add(mesh.with_name(name)));
    };
    for (heap, name) in [(loose, "tiles-hanging"), (down, "tiles-fallen")] {
        add(heap.glaze, &large, name);
        add(heap.small, &small, name);
        add(heap.clay, &clay, name);
    }
    add(glue, &piece(0x8b857a, None), "tile-crumbs");
    add(sand, &piece(0x7d6748, None), "tile-crumbs");
    nodes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The patches are in the walls they are said to be in, and something hangs from the large.
    #[test]
    fn some_tiles_still_hang() {
        for (k, gone) in GONE.iter().enumerate() {
            let Some(place) = below(gone) else {
                continue;
            };
            let mut heap = Heap::default();
            hanging(&mut heap, k, gone, &place);
            let mesh = heap.clay.mesh();
            assert!(!mesh.vertices.is_empty(), "{gone:?}");
            for vertex in &mesh.vertices {
                let off = Vec3::from(vertex.pos) - place.foot;
                let out = off.dot(place.out);
                assert!((-0.012..0.09).contains(&out), "{gone:?}: {out} m out");
                assert!(
                    off.dot(place.along).abs() < gone[3] * 2.05 + 0.16,
                    "{gone:?}"
                );
            }
        }
    }

    #[test]
    fn a_cut_tile_is_smaller() {
        let area = |outline: &[Vec2]| -> f32 {
            (0..outline.len())
                .map(|k| outline[k].perp_dot(outline[(k + 1) % outline.len()]))
                .sum::<f32>()
                * 0.5
        };
        let whole = area(&cut(0.15, &[]));
        let half = area(&cut(0.15, &[(0.4, 0.0)]));
        assert!((whole - 0.0216).abs() < 1e-3, "{whole}");
        assert!((half - whole * 0.5).abs() < 1e-4, "{half}");
    }
}
