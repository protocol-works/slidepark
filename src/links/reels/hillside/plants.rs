//! Trees: pictures of real ones where the world is large, then lumps of sponge on wire.

use relic::core::Vertex;
use relic::prelude::*;

use super::{Made, clues, look, put, size};
use crate::assets::TexKind;
use crate::links::meshkit::{hash1, noise};
use crate::zone::{BuildCtx, BuildResult};

/// One tree.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tree {
    pub(super) foot: Vec3,
    pub(super) high: f32,
    pub(super) wide: f32,
    seed: u32,
}

/// Trees this much of life size and more are real ones.
const REAL: f32 = 0.60;
/// Sprays of leaves on a real one.
const SPRAYS: u32 = 660;
/// Boughs they are on.
const BOUGHS: u32 = 11;

/// Where the trees stand: the smaller they are, the more there are, and none in the ride's way.
fn wood(made: &Made<'_>) -> Vec<Tree> {
    let mut trees: Vec<Tree> = Vec::new();
    let long = made.open.length();
    let mut seed = 0_u32;
    let mut x = -4.0;
    while x < long - 5.5 {
        let s = size(x);
        x += 0.30 + 0.55 * s;
        for _ in 0..3 {
            seed += 1;
            let h = |k| hash1(seed, k);
            let side = if h(1) < 0.5 { -1.0 } else { 1.0 };
            let off = 1.55 + 2.6 * s + h(2).powf(1.7) * (3.5 + 30.0 * s);
            let at = made.open.rail.position(x.clamp(0.0, long));
            let (ahead, right, _) = made.open.rail.level_frame(x.clamp(0.1, long - 0.1));
            let p = at + right * side * off + ahead * (x.min(0.0) + 1.5 * (h(3) - 0.5));
            let near = made.land.near(p.x, p.z);
            let s = near.size;
            let high = 8.2 * s * (0.62 + 0.62 * h(4)) * (1.0 + 0.5 * (0.25 - s).max(0.0));
            let wide = high * (0.24 + 0.12 * h(5));
            let close = near.away < 1.25 + wide || made.land.beyond(p.x, p.z) > -wide - 0.3;
            let tube = made.before.iter().chain(made.beyond);
            let inside = tube
                .map(|t| t.with_y(0.0).distance(p.with_y(0.0)))
                .any(|d| d < 1.35 + wide * 1.6);
            let crowded = (trees.iter())
                .any(|t| t.foot.with_y(0.0).distance(p.with_y(0.0)) < (t.wide + wide) * 0.72);
            // The way from the room winds about somewhere behind the first of them.
            if close || inside || crowded || x < -1.0 || clues::taken(made.open, p, wide) {
                continue;
            }
            let foot = p.with_y(made.land.ground(p.x, p.z) - 0.02);
            trees.push(Tree {
                foot,
                high,
                wide,
                seed,
            });
        }
    }
    trees
}

pub(super) fn build(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    made: &Made<'_>,
    nodes: &mut Vec<NodeId>,
) -> BuildResult<Vec<Tree>> {
    let trees = wood(made);
    let mut real = vec![MeshData::new(Vec::new(), Vec::new())];
    let mut sponge = vec![MeshData::new(Vec::new(), Vec::new())];
    for tree in &trees {
        let s = made.land.near(tree.foot.x, tree.foot.z).size;
        if s > REAL {
            sprays(room(&mut real, SPRAYS as usize * 4), tree);
            lump(&mut sponge, tree, s);
        } else {
            lump(&mut sponge, tree, s);
        }
    }
    let atlas = look::picture(scene, ctx, "veg_leaf_atlas.png", TexKind::Color)?;
    let look = (made.shared)(REAL_WGSL)
        .with_texture(0, atlas)
        .with_double_sided(true);
    for mesh in real {
        nodes.push(put(scene, mesh, look.clone(), "outside-trees"));
    }
    let foam = look::picture(scene, ctx, "reel_sponge_albedo.jpg", TexKind::Color)?;
    let canopy = look::picture(scene, ctx, "veg_canopy.jpg", TexKind::Color)?;
    let relief = look::picture(scene, ctx, "reel_sponge_height.jpg", TexKind::Data)?;
    let look = (made.shared)(SPONGE_WGSL)
        .with_texture(0, foam)
        .with_texture(1, canopy)
        .with_texture(2, relief);
    for mesh in sponge {
        nodes.push(put(scene, mesh, look.clone(), "outside-sponge"));
    }
    Ok(trees)
}

/// The mesh of `meshes` that has room for `more` vertices.
fn room(meshes: &mut Vec<MeshData>, more: usize) -> &mut MeshData {
    let last = meshes.len() - 1;
    if meshes[last].vertices.len() + more > 65_000 {
        meshes.push(MeshData::new(Vec::new(), Vec::new()));
    }
    let last = meshes.len() - 1;
    &mut meshes[last]
}

/// Leaves in sprays all over a crown, facing out, on a lump that is all shade.
fn sprays(mesh: &mut MeshData, tree: &Tree) {
    let row = (tree.seed % 2) as f32;
    for k in 0..SPRAYS {
        let h = |i: u32| hash1(tree.seed * 97 + k, 40 + i);
        // Evenly round the crown, from its top down.
        let bough = k % BOUGHS;
        let y = 1.0 - 1.75 * ((k / BOUGHS) as f32 + 0.5) / (SPRAYS / BOUGHS) as f32;
        let turn = k as f32 * 2.399_963 + h(1);
        let r = (1.0 - y * y).max(0.0).sqrt();
        let out = Vec3::new(r * turn.cos(), y, r * turn.sin());
        let lumpy = 0.68
            + 0.16 * h(8)
            + 0.42
                * noise(
                    out.x * 2.1 + h(9) * 0.1 + tree.seed as f32,
                    out.z * 2.1 + out.y * 1.7,
                    71,
                );
        let crown = Vec3::new(tree.wide * 1.15, tree.high * 0.36, tree.wide * 1.15);
        // A crown is a few boughs, each with leaves of its own, and air between them.
        let g = |i: u32| hash1(tree.seed * 31 + bough, 60 + i);
        let (middle, full) = if bough == 0 {
            (Vec3::Y * 0.12, 0.66)
        } else {
            let round = (bough as f32 + 0.6 * g(1)) * std::f32::consts::TAU / (BOUGHS - 1) as f32;
            let high = 0.95 * g(2) - 0.45;
            let off = 0.56 + 0.20 * g(3) - 0.35 * high.max(0.0);
            (
                Vec3::new(round.cos() * off, high, round.sin() * off),
                0.36 + 0.17 * g(4),
            )
        };
        let at = tree.foot + Vec3::Y * tree.high * 0.62 + (middle + out * full * lumpy) * crown;
        let out = (middle * 0.6 + out).normalize_or(Vec3::Y);
        let face =
            (out + Vec3::new(h(2) - 0.5, h(3) - 0.5, h(4) - 0.5) * 1.1).normalize_or(Vec3::Y);
        let side = face.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = side.cross(face);
        let (sin, cos) = (h(5) * 6.3).sin_cos();
        let size = tree.high * (0.050 + 0.030 * h(6));
        let (side, up) = (
            (side * cos + up * sin) * size,
            (up * cos - side * sin) * size,
        );
        let base = mesh.vertices.len() as u16;
        for (u, v) in [(0.0_f32, 0.0_f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            let p = at + side * (u * 2.0 - 1.0) + up * (v * 2.0 - 1.0);
            mesh.vertices.push(Vertex::new(
                p.to_array(),
                (out + Vec3::Y * 0.25).normalize_or(Vec3::Y).to_array(),
                [(3.02 + 0.96 * u) / 5.0, (row + 0.98 - 0.96 * v) / 4.0],
            ));
        }
        mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|k| base + k));
    }
}

/// A crown torn from a sponge, or two, on a trunk that is a piece of wire in the end.
fn lump(meshes: &mut Vec<MeshData>, tree: &Tree, s: f32) {
    let (rings, round) = if tree.high < 0.9 { (7, 11) } else { (11, 18) };
    let crowns: u32 = if tree.seed.is_multiple_of(3) { 1 } else { 2 };
    for crown in 0..crowns {
        let mesh = room(meshes, (rings + 1) * (round + 1));
        let h = |k| hash1(tree.seed, 20 + crown * 10 + k);
        let up = if crown == 0 { 0.58 } else { 0.82 };
        let full = if s > REAL { 0.58 } else { 1.0 };
        let r = Vec3::new(tree.wide, tree.high * 0.32, tree.wide)
            * full
            * if crown == 0 { 1.0 } else { 0.62 };
        let middle = tree.foot
            + Vec3::new(
                (h(1) - 0.5) * tree.wide * 0.5,
                tree.high * up,
                (h(2) - 0.5) * tree.wide * 0.5,
            );
        let shape = |a: f32, b: f32| {
            let d = Vec3::new(b.sin() * a.cos(), b.cos(), b.sin() * a.sin());
            let n = noise(
                d.x * 1.7 + d.y * 1.3 + h(3) * 30.0,
                d.z * 1.7 - d.y + h(4) * 30.0,
                77,
            );
            let fine = noise(
                d.x * 5.0 + d.y * 4.0 + h(5) * 30.0,
                d.z * 5.0 + h(6) * 30.0,
                78,
            );
            middle + d * r * (0.74 + 0.38 * n + 0.18 * fine)
        };
        let base = mesh.vertices.len() as u16;
        for i in 0..=rings {
            for k in 0..=round {
                let b = i as f32 / rings as f32 * std::f32::consts::PI;
                let a = (k % round) as f32 / round as f32 * std::f32::consts::TAU;
                let p = shape(a, b);
                let n = (shape(a - 0.12, b.clamp(0.08, 3.06))
                    - shape(a + 0.12, b.clamp(0.08, 3.06)))
                .cross(shape(a, (b + 0.12).min(3.1)) - shape(a, (b - 0.12).max(0.04)));
                let out = p - middle;
                let n = if n.dot(out) < 0.0 { -n } else { n };
                mesh.vertices.push(Vertex::new(
                    p.to_array(),
                    n.normalize_or(out.normalize_or(Vec3::Y)).to_array(),
                    [s, (p.y - tree.foot.y) / tree.high],
                ));
            }
        }
        let wide = round as u16 + 1;
        for i in 0..rings as u16 {
            for k in 0..round as u16 {
                let a = base + i * wide + k;
                mesh.indices
                    .extend([a, a + 1, a + wide, a + 1, a + wide + 1, a + wide]);
            }
        }
    }
    let mesh = room(meshes, 14);
    let base = mesh.vertices.len() as u16;
    let thick = (tree.high * 0.022).max(0.006);
    for (y, r) in [(-0.05, 1.3), (tree.high * 0.55, 0.8)] {
        for k in 0..7_u8 {
            let a = f32::from(k) / 6.0 * std::f32::consts::TAU;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            mesh.vertices.push(Vertex::new(
                (tree.foot + out * thick * r + Vec3::Y * y).to_array(),
                out.to_array(),
                // Under nothing: it is wood or wire.
                [s, -1.0],
            ));
        }
    }
    for k in 0..6_u16 {
        let (a, b) = (base + k, base + k + 7);
        mesh.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
    }
}

const REAL_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = textureSample(tex0, tex_sampler, in.uv);
    // A spray seen from its edge is a blade: leave it out.
    let card = normalize(cross(dpdx(in.world_pos), dpdy(in.world_pos)));
    let edge = abs(dot(card, normalize(scene.camera_pos.xyz - in.world_pos)));
    if (t.a < 0.42 + smoothstep(0.42, 0.20, edge)) { discard; }
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    let n = normalize(in.world_normal);
    let l = model.custom[4].xyz;
    let through = pow(max(dot(-v, l), 0.0), 2.0);
    let under = 0.45 + 0.55 * smoothstep(-0.5, 0.6, n.y);
    var c = t.rgb * vec3<f32>(1.0, 1.05, 0.72) * daylight(n, 0.9) * under * 1.45;
    c += t.rgb * vec3<f32>(1.5, 1.05, 0.25) * through * max(dot(n, l) * 0.5 + 0.6, 0.0) * 0.8;
    return vec4<f32>(aired(c, in.world_pos, 1.0), 1.0);
}
"#;

const SPONGE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let size = in.uv.x;
    let g = normalize(in.world_normal);
    let w = pow(abs(g), vec3<f32>(3.0));
    let k = w / (w.x + w.y + w.z);
    // The holes of a sponge are as large as they are, however small the tree.
    let q = p / 0.62;
    let foam = textureSample(tex0, tex_sampler, q.zy).rgb * k.x + textureSample(tex0, tex_sampler, q.xz).rgb * k.y + textureSample(tex0, tex_sampler, q.xy).rgb * k.z;
    let h = textureSample(tex2, tex_sampler, q.zy).r * k.x + textureSample(tex2, tex_sampler, q.xz).r * k.y + textureSample(tex2, tex_sampler, q.xy).r * k.z;
    let f = p / 2.6;
    let leaf = textureSample(tex1, tex_sampler, f.zy).rgb * k.x + textureSample(tex1, tex_sampler, f.xz).rgb * k.y + textureSample(tex1, tex_sampler, f.xy).rgb * k.z;
    let spongy = smoothstep(0.50, 0.34, size);
    let n = dented(g, p, dpdx(h), dpdy(h), dpdx(p), dpdy(p), 0.05 * spongy);
    let hue = hash21(floor(p.xz * 0.0 + vec2<f32>(size * 40.0, 1.0)));
    var c = mix(leaf * vec3<f32>(0.80, 0.95, 0.55) * 0.8, foam * mix(vec3<f32>(1.35, 1.45, 0.8), vec3<f32>(1.75, 1.30, 0.62), hue) * (0.35 + 1.0 * h), spongy);
    let up = clamp(in.uv.y, 0.0, 1.0);
    let wood_ = step(in.uv.y, -0.5);
    c = mix(c, mix(vec3<f32>(0.10, 0.065, 0.045), vec3<f32>(0.24, 0.23, 0.22), smoothstep(0.2, 0.1, size)), wood_);
    let lit = daylight(n, mix(0.55 + 0.45 * up, 0.5, wood_));
    let v = normalize(scene.camera_pos.xyz - p);
    c = c * lit * mix(0.45 + 0.65 * up, 0.8, wood_);
    c += foam * vec3<f32>(1.2, 0.95, 0.3) * pow(max(dot(-v, model.custom[4].xyz), 0.0), 3.0) * pow(1.0 - max(dot(g, v), 0.0), 2.0) * (1.0 - wood_);
    return vec4<f32>(aired(c, p, size), 1.0);
}
"#;
