//! Coarser shapes for what there are many of, the farther away each of them is: seats, and those
//! who sit in them.

use std::sync::Arc;

use relic::prelude::*;

use super::super::thin::thin_afar;

/// From how far away a coarser shape may take over, in metres: the first is for the seats of 1936 only.
const FROM: [f32; 4] = [2.0, 4.0, 8.0, 16.0];
/// How many times as far away as the one before it a coarser shape has to begin.
const STEP: f32 = 1.4;
/// From how far away a shape may be off by twice as much: by what a pixel of the headset covers, and
/// not by half of it.
const AFAR: f32 = 8.0;
/// The same for a full house: nobody looks at one of a hundred guests, or at the seat below them.
const CROWDED: f32 = 4.0;
/// By how many times more it may be off there, the most first, and how much of its surface it has to
/// keep: what is off by more than the back of a seat is thick has hardly a triangle of the back left.
const MORE: [f32; 2] = [2.0, 1.25];
const SURFACE: f32 = 0.55;
/// Another shape is another draw: how many triangles it has to save if all of them were that far
/// away, and what part of the triangles it may have at most.
const WORTH: usize = 6_000;
/// The same for guests: there are a few of each kind in finer detail, and of all kinds together many.
const WORTH_OF_GUESTS: usize = 1_000;
/// Their builder has a screen in mind, with smaller pixels than the headset's: the coarser shapes may be
/// a little nearer. Much nearer, and one sees the pearls go.
const NEARER: f32 = 0.85;
/// From how many times as far away as that a guest in fine detail is made like one of a hundred.
const PLAIN: f32 = 1.5;
/// Nearer than this guests are as they were built: fingers and frills do not survive any thinning.
const WHOLE_GUESTS: f32 = 6.0;
const PART: f32 = 0.75;

/// The guests of a room, all of one kind in one mesh.
const GUESTS: &str = "guests";

/// Whether `name` is the guests, or the seats of 1936 below them.
fn is_crowd(name: &str) -> bool {
    name.starts_with("new-") || is_guest(name)
}

/// Whether `name` is some of the guests. There may be one of a kind, and still dozens together.
pub(super) fn is_guest(name: &str) -> bool {
    name == GUESTS
}

/// Whether `name` is something that is drawn as a whole although only a part of it is in sight.
fn is_everywhere(name: &str) -> bool {
    name.starts_with("light-seats") || is_crowd(name)
}

/// How large the surface of `shape` is.
fn surface(shape: &MeshData) -> f32 {
    let at = |index: u16| (shape.vertices.get(usize::from(index))).map(|v| Vec3::from(v.pos));
    (shape.indices.as_chunks::<3>().0.iter())
        .filter_map(|[a, b, c]| Some((at(*a)?, at(*b)?, at(*c)?)))
        .map(|(a, b, c)| (b - a).cross(c - a).length() * 0.5)
        .sum()
}

/// Shapes of guests, and what each is from farther away in the crowd that begins with it.
pub(super) type Known = Vec<(Arc<MeshData>, Arc<MeshData>)>;

/// The shapes of the guests in `scene` as they were built.
pub(super) fn known(scene: &Scene) -> Known {
    (scene.instanced_meshes().iter())
        .filter(|entry| {
            (scene.graph().node(entry.node)).is_some_and(|node| node.name.as_str() == GUESTS)
        })
        .filter_map(|entry| {
            let next = &entry.mesh.lod_levels().first()?.geometry;
            match (entry.mesh.geometry(), next) {
                (Geometry::Custom(near), Geometry::Custom(far)) => {
                    Some((Arc::clone(near), Arc::clone(far)))
                }
                _ => None,
            }
        })
        .collect()
}

/// Gives `mesh`, called `name`, coarser shapes: `error` is how far a surface may be off from how
/// far away. The shapes it has already stay, but thinned.
/// `known` is what other guests have.
pub(super) fn level(
    mesh: &mut InstancedMesh,
    name: &str,
    known: &Known,
    error: impl Fn(f32) -> f32,
) {
    let Geometry::Custom(base) = mesh.geometry() else {
        return;
    };
    if mesh.uses_screen_height_lod() {
        return;
    }
    let whole = surface(base);
    let afar = if is_crowd(name) { CROWDED } else { AFAR };
    let worth = if is_guest(name) {
        WORTH_OF_GUESTS
    } else {
        WORTH
    };
    let mut last = Arc::clone(base);
    let coarser = |shape: &Arc<MeshData>, from: f32| {
        if is_guest(name) && from < WHOLE_GUESTS {
            return Arc::clone(shape);
        }
        let more = MORE.iter().filter(|_| from >= afar);
        more.filter_map(|more| thin_afar(shape, error(from) * more))
            .find(|thin| surface(thin) >= whole * SURFACE)
            .or_else(|| thin_afar(shape, error(from)))
            .map_or_else(|| Arc::clone(shape), Arc::new)
    };
    let nearer = if is_crowd(name) { NEARER } else { 1.0 };
    let mut old: Vec<(f32, Arc<MeshData>)> = (mesh.lod_levels().iter())
        .filter_map(|level| match &level.geometry {
            Geometry::Custom(shape) => Some((level.threshold.value() * nearer, Arc::clone(shape))),
            _ => None,
        })
        .collect();
    if let (GUESTS, Some((from, shape))) = (name, old.last())
        && let Some((_, plain)) = known.iter().find(|(near, _)| near == shape)
    {
        old.push((from * PLAIN, Arc::clone(plain)));
    }
    // Those of its builder stay, and what comes between them has to be worth it.
    let clear = |from: f32| {
        (old.iter()).all(|(own, _)| from * STEP <= *own || from >= own * STEP)
            && (if is_guest(name) {
                from >= WHOLE_GUESTS
            } else {
                is_crowd(name) || from > FROM[0]
            })
    };
    let new = FROM.iter().filter(|from| clear(**from));
    let mut steps: Vec<(f32, Option<&Arc<MeshData>>)> = new.map(|from| (*from, None)).collect();
    steps.extend(old.iter().map(|(from, shape)| (*from, Some(shape))));
    steps.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut made: Vec<(f32, Arc<MeshData>)> = Vec::new();
    for (from, own) in steps {
        if let Some(own) = own {
            last = coarser(own, from);
            made.push((from, Arc::clone(&last)));
            continue;
        }
        let shape = coarser(&last, from);
        let (had, has) = (last.triangle_count(), shape.triangle_count());
        let saves = had.saturating_sub(has) * mesh.instance_count();
        if saves >= worth && has as f32 <= had as f32 * PART {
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
        level(&mut many, "new-cushions", &Known::new(), |from| {
            from * 0.002
        });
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
        level(&mut few, "new-cushions", &Known::new(), |from| from * 0.002);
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
        level(&mut backs, "new-backs", &Known::new(), error);
        for step in backs.lod_levels() {
            let Geometry::Custom(mesh) = &step.geometry else {
                panic!("a mesh");
            };
            assert!(surface(mesh) >= whole * SURFACE);
        }
    }

    #[test]
    fn a_shape_from_the_builder_stays_and_a_guest_of_a_crowd_is_plain_from_afar() {
        let shape = |step: u32| MeshData::unit_sphere(16 - 4 * step, 24 - 6 * step);
        let mut crowd = balls(200);
        crowd.set_geometry(Geometry::custom(shape(0)));
        crowd.push_lod_level(4.2, Geometry::custom(shape(1)));
        let mut few = balls(3);
        few.push_lod_level(4.6, Geometry::custom(shape(0)));
        let mut scene = Scene::new();
        scene.add_instanced_mesh(crowd.with_name(GUESTS));
        let known = known(&scene);
        level(&mut few, GUESTS, &known, |_| 1e-6);
        let steps: Vec<(f32, usize)> = (few.lod_levels().iter())
            .map(|step| match &step.geometry {
                Geometry::Custom(mesh) => (step.threshold.value(), mesh.triangle_count()),
                _ => panic!("a mesh"),
            })
            .collect();
        let near = 4.6 * NEARER;
        assert_eq!(
            steps,
            [
                (near, shape(0).triangle_count()),
                (near * PLAIN, shape(1).triangle_count())
            ]
        );
        let mut tree = balls(200);
        tree.push_lod_level(4.6, Geometry::custom(shape(0)));
        level(&mut tree, "birches", &known, |from| from * 0.002);
        assert_eq!(tree.lod_levels()[0].threshold.value(), 4.6);
    }
}
