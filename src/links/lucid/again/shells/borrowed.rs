//! The buildings of the first lap as they stand on its hill (`links/hill/`), taken from there whole, with
//! their windows, their rust and their ivy, put up at three times their size, and with a way cut through
//! them for the river.

use relic::core::Vertex;
use relic::prelude::*;

use crate::links::hill::{self, Building, Hour};
use crate::zone::{BuildCtx, BuildResult};

/// A hole right through something: all that lies on the inner side of every one of its planes.
#[derive(Clone, Debug)]
pub struct Hole(Vec<(Vec3, Vec3)>);

impl Hole {
    /// An arch along `on` from `from` metres to `to` past `at`, `half` wide to either side, from `low` to
    /// where its curve begins at `spring`.
    pub fn arch(
        at: Vec3,
        on: Vec3,
        (from, to): (f32, f32),
        half: f32,
        (low, spring): (f32, f32),
    ) -> Self {
        let right = on.cross(Vec3::Y);
        let mut planes = vec![
            (at + on * from, -on),
            (at + on * to, on),
            (at + Vec3::Y * low, Vec3::NEG_Y),
            (at + right * half, right),
            (at - right * half, -right),
        ];
        for k in 1..8 {
            let a = k as f32 / 8.0 * std::f32::consts::PI;
            let out = right * a.cos() + Vec3::Y * a.sin();
            planes.push((at + Vec3::Y * spring + out * half, out));
        }
        Self(planes)
    }

    /// All that is on the inner side of these: a point of each, and its way out.
    pub fn between(planes: Vec<(Vec3, Vec3)>) -> Self {
        Self(planes)
    }

    /// One that has only straight sides.
    pub fn gate(
        at: Vec3,
        on: Vec3,
        (from, to): (f32, f32),
        half: f32,
        (low, high): (f32, f32),
    ) -> Self {
        let right = on.cross(Vec3::Y);
        Self(vec![
            (at + on * from, -on),
            (at + on * to, on),
            (at + Vec3::Y * low, Vec3::NEG_Y),
            (at + Vec3::Y * high, Vec3::Y),
            (at + right * half, right),
            (at - right * half, -right),
        ])
    }

    /// Whether all of `points` are outside of one of its planes.
    fn misses(&self, points: &[Vec3]) -> bool {
        (self.0.iter()).any(|(at, out)| points.iter().all(|p| (*p - *at).dot(*out) >= 0.0))
    }
}

/// `a` and `b` mixed.
fn mixed(a: &Vertex, b: &Vertex, t: f32) -> Vertex {
    let mut c = *a;
    c.pos = Vec3::from(a.pos).lerp(Vec3::from(b.pos), t).to_array();
    c.normal = Vec3::from(a.normal)
        .lerp(Vec3::from(b.normal), t)
        .normalize_or(Vec3::Y)
        .to_array();
    c.uv = Vec2::from(a.uv).lerp(Vec2::from(b.uv), t).to_array();
    c
}

/// What of the polygon `face` lies on the outer side of a plane, and what on the inner one.
fn split(face: &[Vertex], (at, out): (Vec3, Vec3)) -> (Vec<Vertex>, Vec<Vertex>) {
    let far = |v: &Vertex| (Vec3::from(v.pos) - at).dot(out);
    let (mut outer, mut inner) = (Vec::new(), Vec::new());
    for (i, a) in face.iter().enumerate() {
        let b = &face[(i + 1) % face.len()];
        let (da, db) = (far(a), far(b));
        if da >= 0.0 {
            outer.push(*a);
        }
        if da <= 0.0 {
            inner.push(*a);
        }
        if da * db < 0.0 {
            let c = mixed(a, b, da / (da - db));
            outer.push(c);
            inner.push(c);
        }
    }
    (outer, inner)
}

/// `mesh` without what is in any of `holes`.
pub fn cut(mesh: MeshData, holes: &[Hole]) -> Vec<MeshData> {
    let mut whole = MeshData::new(mesh.vertices, Vec::new());
    let mut rest = MeshData::new(Vec::new(), Vec::new());
    for tri in mesh.indices.as_chunks::<3>().0 {
        let corners = tri.map(|i| whole.vertices[usize::from(i)]);
        let points = corners.map(|v| Vec3::from(v.pos));
        if holes.iter().all(|hole| hole.misses(&points)) {
            whole.indices.extend(tri);
            continue;
        }
        let mut faces = vec![corners.to_vec()];
        for hole in holes {
            let mut kept = Vec::new();
            for face in faces {
                let mut inside = face;
                for plane in &hole.0 {
                    let (outer, inner) = split(&inside, *plane);
                    if outer.len() > 2 {
                        kept.push(outer);
                    }
                    inside = inner;
                    if inside.len() < 3 {
                        break;
                    }
                }
            }
            faces = kept;
        }
        for face in faces {
            if rest.vertices.len() + face.len() > 65_000 {
                break;
            }
            let first = rest.vertices.len() as u16;
            for k in 1..face.len() as u16 - 1 {
                rest.indices.extend([first, first + k, first + k + 1]);
            }
            rest.vertices.extend(face);
        }
    }
    [whole, rest]
        .into_iter()
        .filter(|mesh| !mesh.indices.is_empty())
        .collect()
}

/// What of `mesh` is in `room`.
pub fn part(mesh: &MeshData, room: &Hole) -> MeshData {
    let mut all = MeshData::new(Vec::new(), Vec::new());
    for tri in mesh.indices.as_chunks::<3>().0 {
        let mut face = tri.map(|i| mesh.vertices[usize::from(i)]).to_vec();
        for plane in &room.0 {
            face = split(&face, *plane).1;
        }
        if face.len() < 3 || all.vertices.len() + face.len() > 65_000 {
            continue;
        }
        let first = all.vertices.len() as u16;
        for k in 1..face.len() as u16 - 1 {
            all.indices.extend([first, first + k, first + k + 1]);
        }
        all.vertices.extend(face);
    }
    all
}

/// Puts `which` up: `place` takes a point as it is on the hill, seen from the middle of the building's
/// floor, to where it is here. Returns what it consists of, by its name on the hill.
pub fn raise(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
    which: Building,
    place: Mat4,
    holes: &[Hole],
) -> BuildResult<Vec<(String, NodeId)>> {
    let mut parts = Vec::new();
    let own: Vec<NodeId> = hill::building(scene, ctx, hour, which)?;
    let turn = place.to_scale_rotation_translation().1;
    for node in own {
        let place = place * Mat4::from_translation(-which.stands()) * scene.world_matrix(node);
        let Some(entry) = scene.meshes().iter().find(|entry| entry.node == node) else {
            continue;
        };
        let mut mesh = entry.geometry.to_mesh_data();
        let (material, shader) = (entry.material, entry.shader.clone());
        let casts = entry.cast_shadow;
        let name = (scene.graph().node(node)).map_or_else(String::new, |n| n.name.to_string());
        for v in &mut mesh.vertices {
            v.pos = place.transform_point3(Vec3::from(v.pos)).to_array();
            v.normal = (turn * Vec3::from(v.normal)).to_array();
        }
        scene.remove_node(node);
        for piece in cut(mesh, holes) {
            let mut mesh = Mesh::new(Geometry::custom(piece), material)
                .with_name(format!("again-{name}"))
                .with_pickable(false)
                .with_cast_shadow(casts);
            if let Some(shader) = &shader {
                mesh = mesh.with_shader(shader.clone()).with_receive_shadow(false);
            }
            parts.push((name.clone(), scene.add(mesh)));
        }
    }
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A wall with a hole in it: nothing of it is left in there, and all of it round about.
    #[test]
    fn a_hole_is_a_hole() {
        let wall = Mesh::new(
            Geometry::from(BoxGeometry::new(20.0, 10.0, 1.0)),
            StandardMaterial::default(),
        );
        let hole = Hole::gate(Vec3::ZERO, Vec3::Z, (-3.0, 3.0), 2.0, (-1.0, 3.0));
        let size = |mesh: &MeshData| -> f32 {
            (mesh.indices.as_chunks::<3>().0.iter())
                .map(|tri| {
                    let [a, b, c] = tri.map(|i| Vec3::from(mesh.vertices[usize::from(i)].pos));
                    0.5 * (b - a).cross(c - a).length()
                })
                .sum()
        };
        let whole = wall.geometry.to_mesh_data();
        let before = size(&whole);
        let after: f32 = cut(whole, &[hole]).iter().map(size).sum();
        // Four metres by four, on both sides.
        assert!((before - after - 32.0).abs() < 0.01, "{before} {after}");
    }
}
