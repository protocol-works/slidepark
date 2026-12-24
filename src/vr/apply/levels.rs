//! Coarser shapes for what there are many of, the farther away each of them is: seats, and those
//! who sit in them.

use std::sync::Arc;

use relic::prelude::*;

use super::super::thin::thin_afar;

/// From how far away a coarser shape may take over, in metres.
const FROM: [f32; 3] = [4.0, 8.0, 16.0];
/// From how far away a shape may be off by twice as much, by what a pixel of the headset covers and not
/// by half of it; and as far away as this it is off by the most that it may ever be. With more, the
/// back of a seat is thinner than what it is off by, and is gone.
const AFAR: (f32, f32) = (8.0, 20.0);
/// Another shape is another draw: how many triangles it has to save if all of them were that far
/// away, and what part of the triangles it may have at most.
const WORTH: usize = 6_000;
const PART: f32 = 0.75;

/// Whether `name` is something that is drawn as a whole although only a part of it is in sight.
fn is_everywhere(name: &str) -> bool {
    name.starts_with("light-seats") || name.starts_with("new-") || name == "guests"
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
    let mut last = Arc::clone(base);
    let coarser = |shape: &Arc<MeshData>, from: f32| {
        let as_from = if from < AFAR.0 {
            from
        } else {
            (from * 2.0).min(AFAR.1.max(from))
        };
        thin_afar(shape, error(as_from)).map_or_else(|| Arc::clone(shape), Arc::new)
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
        let look = StandardMaterial::from_hex(0xffffff);
        let mut backs = InstancedMesh::new(Geometry::custom(back), look, 4000);
        level(&mut backs, "new-backs", |from| from * 0.0015);
        assert!(!backs.lod_levels().is_empty());
        for step in backs.lod_levels() {
            let Geometry::Custom(mesh) = &step.geometry else {
                panic!("a mesh");
            };
            for axis in 0..2 {
                let used = mesh
                    .indices
                    .iter()
                    .map(|at| mesh.vertices[usize::from(*at)]);
                let most = used.map(|v| v.pos[axis].abs()).fold(0.0, f32::max);
                assert!(most > 0.2, "{most} of it is left");
            }
            assert!(mesh.triangle_count() >= 4, "{}", mesh.triangle_count());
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
