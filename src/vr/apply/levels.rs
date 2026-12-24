//! Coarser shapes for what there are many of, the farther away each of them is: seats, and those
//! who sit in them.

use std::sync::Arc;

use relic::prelude::*;

use super::super::thin::thin_afar;

/// From how far away a coarser shape may take over, in metres.
const FROM: [f32; 3] = [4.0, 8.0, 16.0];
/// From how far away a shape may be off by twice as much: by what a pixel of the headset covers, and
/// not by half of it.
const AFAR: f32 = 8.0;
/// By how many times more it may be off there, the most first, and how much of its surface it has to
/// keep: what is off by more than the back of a seat is thick has hardly a triangle of the back left.
const MORE: [f32; 2] = [2.0, 1.25];
const SURFACE: f32 = 0.55;
/// Another shape is another draw: how many triangles it has to save if all of them were that far
/// away, and what part of the triangles it may have at most.
const WORTH: usize = 6_000;
const PART: f32 = 0.75;

/// Whether `name` is something that is drawn as a whole although only a part of it is in sight.
fn is_everywhere(name: &str) -> bool {
    name.starts_with("light-seats") || name.starts_with("new-") || name == "guests"
}

/// How large the surface of `shape` is.
fn surface(shape: &MeshData) -> f32 {
    let at = |index: u16| (shape.vertices.get(usize::from(index))).map(|v| Vec3::from(v.pos));
    (shape.indices.as_chunks::<3>().0.iter())
        .filter_map(|[a, b, c]| Some((at(*a)?, at(*b)?, at(*c)?)))
        .map(|(a, b, c)| (b - a).cross(c - a).length() * 0.5)
        .sum()
}

/// Gives `mesh`, called `name`, coarser shapes: `error` is how far a surface may be off from how
/// far away. The shapes it has already stay, but thinned.
pub(super) fn level(mesh: &mut InstancedMesh, name: &str, error: impl Fn(f32) -> f32) {
    let Geometry::Custom(base) = mesh.geometry() else {
        return;
    };
    if mesh.uses_screen_height_lod() {
        return;
    }
    let whole = surface(base);
    let mut last = Arc::clone(base);
    let coarser = |shape: &Arc<MeshData>, from: f32| {
        let more = MORE.iter().filter(|_| from >= AFAR);
        more.filter_map(|more| thin_afar(shape, error(from) * more))
            .find(|thin| surface(thin) >= whole * SURFACE)
            .or_else(|| thin_afar(shape, error(from)))
            .map_or_else(|| Arc::clone(shape), Arc::new)
    };
    let mut made: Vec<(f32, Arc<MeshData>)> = Vec::new();
    for old in mesh.lod_levels() {
        if let Geometry::Custom(shape) = &old.geometry {
            let from = old.threshold.value();
            last = coarser(shape, from);
            made.push((from, Arc::clone(&last)));
        }
    }
    for from in FROM {
        if made.last().is_some_and(|(before, _)| from < before * 1.5) {
            continue;
        }
        let shape = coarser(&last, from);
        let (had, has) = (last.triangle_count(), shape.triangle_count());
        let saves = had.saturating_sub(has) * mesh.instance_count();
        if saves >= WORTH && has as f32 <= had as f32 * PART {
            made.push((from, Arc::clone(&shape)));
            last = shape;
        }
    }
    if made.is_empty() {
        return;
    }
    mesh.clear_lod_levels();
    for (from, shape) in made {
        mesh.push_lod_level(from, Geometry::Custom(shape));
    }
    mesh.frustum_culled |= is_everywhere(name);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn balls(count: usize) -> InstancedMesh {
        let ball = Geometry::custom(MeshData::unit_sphere(24, 32));
        InstancedMesh::new(ball, StandardMaterial::from_hex(0xffffff), count)
    }

    #[test]
    fn many_things_get_coarser_shapes_and_a_few_do_not() {
        let mut many = balls(200);
        level(&mut many, "new-cushions", |from| from * 0.002);
        assert!(!many.lod_levels().is_empty() && many.frustum_culled);
        let mut before = usize::MAX;
        for step in many.lod_levels() {
            let Geometry::Custom(mesh) = &step.geometry else {
                panic!("a mesh");
            };
            assert!(mesh.triangle_count() < before);
            before = mesh.triangle_count();
        }
        let mut few = balls(3);
        level(&mut few, "new-cushions", |from| from * 0.002);
        assert!(few.lod_levels().is_empty());
    }

    #[test]
    fn the_back_of_a_seat_stays_there_at_any_distance() {
        let mut back = MeshData::unit_sphere(24, 32);
        for vertex in &mut back.vertices {
            let [x, y, z] = vertex.pos;
            vertex.pos = [x * 0.25, y * 0.3, z * 0.022];
        }
        let whole = surface(&back);
        let error = |from: f32| from * 0.01;
        let thin = thin_afar(&back, error(FROM[2]) * 2.0).expect("a coarser shape");
        assert!(surface(&thin) < whole * 0.5, "it would be gone");
        let look = StandardMaterial::from_hex(0xffffff);
        let mut backs = InstancedMesh::new(Geometry::custom(back), look, 4000);
        level(&mut backs, "new-backs", error);
        for step in backs.lod_levels() {
            let Geometry::Custom(mesh) = &step.geometry else {
                panic!("a mesh");
            };
            assert!(surface(mesh) >= whole * SURFACE);
        }
    }

    #[test]
    fn a_shape_from_the_builder_keeps_its_distance() {
        let mut mesh = balls(200);
        mesh.push_lod_level(4.6, Geometry::custom(MeshData::unit_sphere(16, 24)));
        level(&mut mesh, "guests", |from| from * 0.002);
        assert_eq!(mesh.lod_levels()[0].threshold.value(), 4.6);
        assert!(
            mesh.lod_levels()
                .iter()
                .skip(1)
                .all(|l| l.threshold.value() > 6.8)
        );
    }
}
