//! The seats as they were when the house was new: arched backs in plush with a gilt cord round the
//! edge, a padded cushion, and every row whole.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::{Vertex, box_mesh};
use relic::prelude::*;

use super::super::meshkit::shash;
use super::{
    BACK_PIVOT, BLOCK_X, CLEARED, PER_BLOCK, PITCH, RECLINE, SEAT_PIVOT, TIPPED, armrest_mesh,
    rows, standard_mesh,
};
use crate::interact::kit;

/// How finely a seat is made.
#[derive(Clone, Copy, Debug)]
struct Make {
    /// Points round the edge of a pad.
    round: usize,
    /// The rings of its padded face, from the middle out.
    face: &'static [f32],
}

/// For whoever stands by it, and from [`FAR`] on.
const NEAR: Make = Make {
    round: 36,
    face: &[0.0, 0.42, 0.7, 0.87, 0.965, 1.0],
};
const COARSE: Make = Make {
    round: 16,
    face: &[0.0, 0.7, 1.0],
};
const FAR: f32 = 5.0;

/// What the seats are covered with.
#[derive(Clone, Copy, Debug)]
pub struct Cloth {
    /// The plush.
    pub plush: StandardMaterial,
    /// The cord round the backs.
    pub cord: StandardMaterial,
}

/// The edge of a pad that stands on the origin, `round` points apart evenly, anticlockwise seen
/// from `+Z`: `foot` and `crown` say how square its lower and its upper half are.
fn edge(
    round: usize,
    (half, height, middle): (f32, f32, f32),
    (foot, crown): (f32, f32),
) -> Vec<Vec2> {
    const FINE: usize = 480;
    let at = |k: usize| {
        let (sin, cos) = (k as f32 / FINE as f32 * TAU).sin_cos();
        let (n, reach) = if sin < 0.0 {
            (foot, middle)
        } else {
            (crown, height - middle)
        };
        Vec2::new(
            half * cos.signum() * cos.abs().powf(2.0 / n),
            middle + reach * sin.signum() * sin.abs().powf(2.0 / n),
        )
    };
    let whole: f32 = (0..FINE).map(|k| at(k).distance(at(k + 1))).sum();
    let mut curve = Vec::with_capacity(round);
    let mut run = 0.0;
    for k in 0..FINE {
        let (from, to) = (at(k), at(k + 1));
        let long = from.distance(to);
        while curve.len() < round {
            let on = whole * curve.len() as f32 / round as f32 - run;
            if on > long {
                break;
            }
            curve.push(from.lerp(to, on / long.max(1e-9)));
        }
        run += long;
    }
    curve
}

/// Rings strung one after the other into a smooth skin, each with as many points; the first can
/// be a single point. Its outside is where the rings run anticlockwise.
fn skin(rings: &[Vec<Vec3>], uv: impl Fn(Vec3) -> [f32; 2]) -> MeshData {
    let mut points = Vec::new();
    let mut starts = Vec::new();
    for ring in rings {
        starts.push((points.len(), ring.len()));
        points.extend(ring.iter().copied());
    }
    let mut faces: Vec<[usize; 3]> = Vec::new();
    for pair in starts.windows(2) {
        let ((a, na), (b, nb)) = (pair[0], pair[1]);
        for k in 0..nb {
            let next = (k + 1) % nb;
            faces.push([a + k % na, b + k, b + next]);
            if na > 1 {
                faces.push([a + k, b + next, a + next]);
            }
        }
    }
    let mut normals = vec![Vec3::ZERO; points.len()];
    for [a, b, c] in &faces {
        let n = (points[*b] - points[*a]).cross(points[*c] - points[*a]);
        for index in [a, b, c] {
            normals[*index] += n;
        }
    }
    let vertices = (points.iter().zip(&normals))
        .map(|(p, n)| Vertex::new(p.to_array(), n.normalize_or(Vec3::Z).to_array(), uv(*p)))
        .collect();
    let indices = faces.iter().flatten().map(|index| *index as u16).collect();
    MeshData::new(vertices, indices)
}

/// One ring: the edge drawn in to `share` about its middle, at `z`.
fn ring(edge: &[Vec2], share: f32, z: f32) -> Vec<Vec3> {
    let centre = edge.iter().copied().sum::<Vec2>() / edge.len().max(1) as f32;
    if share <= 0.0 {
        return vec![centre.extend(z)];
    }
    (edge.iter())
        .map(|p| (centre + (*p - centre) * share).extend(z))
        .collect()
}

/// The padded face of a pad, at `z` round its edge and `dome` further out in its middle.
fn face(make: Make, edge: &[Vec2], z: f32, dome: f32) -> Vec<Vec<Vec3>> {
    (make.face.iter().copied())
        .map(|share| ring(edge, share, z + dome * (1.0 - share.powf(3.2))))
        .collect()
}

fn merged(meshes: &[MeshData]) -> MeshData {
    let mut whole = MeshData::new(Vec::new(), Vec::new());
    for mesh in meshes {
        let base = whole.vertices.len() as u16;
        whole.vertices.extend(mesh.vertices.iter().copied());
        whole.indices.extend(mesh.indices.iter().map(|i| base + i));
    }
    whole
}

/// A mesh turned and shifted.
fn moved(mut mesh: MeshData, turn: Quat, by: Vec3) -> MeshData {
    for vertex in &mut mesh.vertices {
        vertex.pos = (turn * Vec3::from(vertex.pos) + by).to_array();
        vertex.normal = (turn * Vec3::from(vertex.normal)).to_array();
    }
    mesh
}

/// The outline of a back: straight at the foot, an arch at the top.
fn arch(make: Make, grow: f32) -> Vec<Vec2> {
    edge(make.round, (0.236 + grow, 0.6 + grow, 0.30), (5.5, 2.35))
}

/// Metre UVs in the plane of a pad.
fn flat(p: Vec3) -> [f32; 2] {
    [p.x + 0.45, 0.72 - p.y]
}

/// The same for the side of a pad whose face ends at `z` and has its middle at `middle`: the cloth
/// goes on over the edge.
fn over(z: f32, middle: f32) -> impl Fn(Vec3) -> [f32; 2] {
    move |p| {
        let out = Vec2::new(p.x, p.y - middle);
        let on = 1.0 + (z - p.z).max(0.0) / out.length().max(0.05);
        flat(Vec3::new(out.x * on, middle + out.y * on, 0.0))
    }
}

/// The padded front of a back. It is made facing `+Z` and turned round.
fn back(make: Make) -> MeshData {
    let arch = arch(make, 0.0);
    let side = [ring(&arch, 1.0, 0.0), ring(&arch, 1.0, -0.034)];
    let pad = merged(&[
        skin(&face(make, &arch, 0.0, 0.052), flat),
        skin(&side, over(0.0, 0.3)),
    ]);
    moved(pad, Quat::from_rotation_y(std::f32::consts::PI), Vec3::ZERO)
}

/// The cord along the edge of a back: the outer half of a round one.
fn cord(make: Make) -> MeshData {
    let arch = arch(make, 0.0);
    let strips: Vec<Vec<Vec3>> = [(-0.7_f32, 1.0_f32), (0.35, 0.95), (1.0, 0.1), (0.5, -0.8)]
        .into_iter()
        .map(|(out, up)| {
            // In metres, whatever the size of the back.
            ring(&arch, 1.0 + out * 0.0065 / 0.27, up * 0.0065)
        })
        .collect();
    let cord = skin(&strips, |p| [p.x * 3.0, p.y * 3.0]);
    moved(
        cord,
        Quat::from_rotation_y(std::f32::consts::PI),
        Vec3::ZERO,
    )
}

/// The bent plywood behind it.
fn shell(make: Make) -> MeshData {
    let arch = arch(make, 0.014);
    let dome = |share: f32| 0.068 + 0.02 * (1.0 - share.powi(3));
    let leaf = [
        ring(&arch, 0.0, dome(0.0)),
        ring(&arch, 0.6, dome(0.6)),
        ring(&arch, 0.96, dome(0.96)),
        ring(&arch, 1.0, 0.058),
        ring(&arch, 1.0, 0.026),
    ];
    let mut whole = skin(&leaf, flat);
    let rail = box_mesh(Vec3::new(0.5, 0.05, 0.03));
    whole = merged(&[
        whole,
        moved(rail, Quat::IDENTITY, Vec3::new(0.0, 0.07, 0.085)),
    ]);
    whole
}

/// The cushion laid flat: its hinge on the origin, the front towards `-Z`.
fn cushion(make: Make) -> MeshData {
    let plan = edge(make.round, (0.226, 0.43, 0.2), (4.6, 3.3));
    let side = [
        ring(&plan, 1.0, 0.072),
        ring(&plan, 1.022, 0.05),
        ring(&plan, 1.018, 0.02),
        ring(&plan, 0.98, 0.0),
    ];
    // The board underneath, which is what one sees of a seat that is up.
    let under = [ring(&plan, 0.98, 0.0), ring(&plan, 0.0, -0.012)];
    let mut under = skin(&[under[1].clone(), under[0].clone()], flat);
    for corners in under.indices.as_chunks_mut::<3>().0 {
        corners.swap(1, 2);
    }
    for vertex in &mut under.vertices {
        vertex.normal = vertex.normal.map(|n| -n);
    }
    let pad = merged(&[
        skin(&face(make, &plan, 0.072, 0.05), flat),
        skin(&side, over(0.072, 0.21)),
        under,
    ]);
    let lay = Quat::from_rotation_x(-FRAC_PI_2);
    moved(pad, lay, Vec3::new(0.0, -0.045, 0.0))
}

/// Folds the cushions of [`whole`] down as far as `down` says for each seat, `0.0..=1.0`. The
/// balcony keeps its own up.
pub fn sit(scene: &mut Scene, cushions: NodeId, down: impl Fn((u32, f32, u32)) -> f32) {
    let mut seats = rows()
        .into_iter()
        .enumerate()
        .flat_map(|(r, (z, y, upstairs))| {
            let r = r as u32;
            [-1.0_f32, 1.0]
                .into_iter()
                .filter(move |side| upstairs || !CLEARED.contains(&(r, *side)))
                .flat_map(move |side| (0..PER_BLOCK).map(move |i| (r, side, i, z, y, upstairs)))
        });
    let Some(mesh) = scene.instanced_mesh_mut(cushions) else {
        return;
    };
    mesh.refit_matrices(|_, matrix| {
        let Some((r, side, i, z, y, upstairs)) = seats.next() else {
            return;
        };
        let id = r * 64 + i + if side > 0.0 { 32 } else { 0 };
        let down = if upstairs { 0.0 } else { down((r, side, i)) };
        let up = TIPPED + shash(id, 81) * 0.02;
        let base = Vec3::new(side * (BLOCK_X + PITCH * (i as f32 + 0.5)), y, z);
        *matrix = Mat4::from_rotation_translation(
            Quat::from_rotation_x(up + (0.04 - up) * down),
            base + SEAT_PIVOT,
        );
    });
}

/// The house on its first night: every row that still has its place, whole, with the cushions up but
/// for those in `taken`, as `(row, side, index)`. Returns the nodes, the cushions third.
pub fn whole(scene: &mut Scene, taken: &[(u32, f32, u32)], cloth: &Cloth) -> Vec<NodeId> {
    let looks = ["seat-shells", "seat-standards"].map(|name| {
        (scene.instanced_meshes().iter())
            .find(|entry| entry.mesh.name == name)
            .map(|entry| entry.mesh.material)
            .unwrap_or_default()
    });
    let [wood, iron] = looks;
    // Waxed, and the iron enamelled: this is an evening they have dressed for.
    let wood = kit::scrubbed(wood.with_color_hex(0xf0cca0), 2.3)
        .with_roughness(0.42)
        .with_clearcoat(0.4, 0.3);
    let iron = iron.with_color_hex(0x9a8e7c).with_roughness(0.75);
    let (mut backs, mut cushions, mut ends) = (Vec::new(), Vec::new(), Vec::new());
    let mut tones = Vec::new();
    for (r, (z, y, upstairs)) in rows().into_iter().enumerate() {
        let r = r as u32;
        for side in [-1.0_f32, 1.0] {
            if !upstairs && CLEARED.contains(&(r, side)) {
                continue;
            }
            for i in 0..=PER_BLOCK {
                let x = side * (BLOCK_X + PITCH * i as f32);
                ends.push(Mat4::from_translation(Vec3::new(x + PITCH * 0.5, y, z)));
            }
            for i in 0..PER_BLOCK {
                let id = r * 64 + i + if side > 0.0 { 32 } else { 0 };
                let base = Vec3::new(side * (BLOCK_X + PITCH * (i as f32 + 0.5)), y, z);
                let lean = Quat::from_rotation_x(RECLINE + shash(id, 80) * 0.012);
                backs.push(Mat4::from_rotation_translation(lean, base + BACK_PIVOT));
                let sat = !upstairs && taken.contains(&(r, side, i));
                let tip = if sat {
                    0.04
                } else {
                    TIPPED + shash(id, 81) * 0.02
                };
                let tip = Quat::from_rotation_x(tip);
                cushions.push(Mat4::from_rotation_translation(tip, base + SEAT_PIVOT));
                // Some have been sat in more than others.
                let worn = 1.0 + 0.16 * shash(id, 82);
                tones.push([worn, worn * (1.0 + 0.05 * shash(id, 83)), worn]);
            }
        }
    }
    let mut add = |mesh: [MeshData; 2], look: StandardMaterial, at: &[Mat4], name: &str| {
        let [near, far] = mesh.map(Geometry::custom);
        let mut seats = InstancedMesh::from_matrices(near, look, at.iter().copied())
            .with_name(name)
            .with_lod_level(FAR, far)
            // Dark seats on a dark floor, and nearly always somebody in them.
            .with_cast_shadow(false);
        if at.len() == tones.len() {
            for (index, tone) in tones.iter().enumerate() {
                seats.set_color_at(index, *tone);
            }
        }
        scene.add_instanced_mesh(seats)
    };
    let both = |make: fn(Make) -> MeshData| [make(NEAR), make(COARSE)];
    let same = |mesh: MeshData| [mesh.clone(), mesh];
    vec![
        add(both(back), cloth.plush, &backs, "new-backs"),
        add(both(shell), wood, &backs, "new-shells"),
        add(both(cushion), cloth.plush, &cushions, "new-cushions"),
        add(same(standard_mesh()), iron, &ends, "new-standards"),
        add(same(armrest_mesh()), wood, &ends, "new-armrests"),
        add(both(cord), cloth.cord, &backs, "new-cords"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seat_is_round_at_the_top_and_faces_outwards() {
        let arch = arch(NEAR, 0.0);
        assert_eq!(arch.len(), NEAR.round);
        let top = arch.iter().map(|p| p.y).fold(0.0, f32::max);
        assert!((top - 0.6).abs() < 0.01, "{top}");
        // The pad's middle bulges towards whoever sits down, along -Z.
        let front = back(NEAR);
        let far = (front.vertices.iter())
            .min_by(|a, b| a.pos[2].total_cmp(&b.pos[2]))
            .map(|v| (v.pos, v.normal));
        assert!(far.is_some_and(|(at, n)| at[2] < -0.04 && n[2] < -0.9));
        let seat = cushion(NEAR);
        let high = (seat.vertices.iter())
            .max_by(|a, b| a.pos[1].total_cmp(&b.pos[1]))
            .map(|v| v.normal[1]);
        assert!(high.is_some_and(|n| n > 0.9));
        for (make, most) in [(NEAR, 1500), (COARSE, 470)] {
            let count = [back(make), shell(make), cushion(make), cord(make)]
                .iter()
                .map(|mesh| mesh.indices.len() / 3)
                .sum::<usize>();
            assert!(count < most, "{count} triangles a seat");
        }
    }
}
