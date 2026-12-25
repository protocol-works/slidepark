//! What is over the heads in this car, for the one in the depot: on the last evening that one is this one, and
//! whoever leaves in it is in the ride before they know. Its windows are its own, and end a little lower.

use relic::core::{Vertex, sphere_mesh};
use relic::prelude::*;

use super::super::super::meshkit::Batch;
use super::fittings::{self, LAMPS, STRAP_RAIL, STRAP_X, leather, opal};
use super::parts::{board, lunette};
use super::{BULKHEAD, Batches, HALF_WIDTH, HEAD, Looks, RISE, SPRING, overhead};
use crate::zone::{BuildCtx, BuildResult};

/// One mesh of it, round the middle of the car on the track, and what that is made of.
pub(crate) struct Piece {
    pub shape: MeshData,
    pub look: StandardMaterial,
    pub name: &'static str,
}

/// All of it.
pub(crate) struct Overhead {
    /// The boards of the ceiling, which can go.
    pub ceiling: Vec<Piece>,
    /// The hoops, the cards, the brass, the straps and the lamps.
    pub rest: Vec<Piece>,
}

/// Adds `mesh`, stretched like that, `at` its place to `all`.
fn hang(all: &mut MeshData, mesh: &MeshData, at: Vec3, stretch: Vec3) {
    let base = all.vertices.len() as u16;
    all.indices.extend(mesh.indices.iter().map(|i| base + i));
    all.vertices.extend(mesh.vertices.iter().map(|vertex| {
        let to = at + Vec3::from(vertex.pos) * stretch;
        Vertex::new(to.to_array(), vertex.normal, vertex.uv)
    }));
}

/// Builds it for a car whose windows end at `closes` over the rails, between walls that are `wide` from its middle.
/// `cord` are the bell cord and its eyes, and what the cord is made of.
pub(in crate::links) fn build(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    (closes, wide): (f32, f32),
    (cord, eyes, cloth): (Batch, Batch, StandardMaterial),
) -> BuildResult<Overhead> {
    let mut b = Batches::default();
    overhead(&mut b, BULKHEAD);
    fittings::brass(&mut b);
    for side in [-1.0_f32, 1.0] {
        // From the windows up to where the ceiling begins.
        board(
            &mut b.varnish,
            Vec3::new(side * (wide - 0.018), (closes + SPRING) * 0.5, 0.0),
            Vec3::new(0.018, (SPRING - closes) * 0.5 + 0.012, BULKHEAD),
            2,
        );
        let z = side * (BULKHEAD - 0.012);
        board(
            &mut b.varnish,
            Vec3::new(0.0, (closes + HEAD + 0.10) * 0.5, z),
            Vec3::new(HALF_WIDTH, (HEAD + 0.10 - closes) * 0.5, 0.030),
            0,
        );
        lunette(&mut b.varnish, z, HEAD + 0.08, 0.05);
    }
    let looks = Looks::new(scene, ctx)?;
    let mut straps = MeshData::new(Vec::new(), Vec::new());
    for (side, x) in [-STRAP_X, STRAP_X].into_iter().enumerate() {
        let mut some = Batch::new();
        fittings::straps(&mut some, side, 0);
        fittings::straps(&mut some, side, 1);
        for mesh in some.finish() {
            hang(&mut straps, &mesh, Vec3::new(x, STRAP_RAIL, 0.0), Vec3::ONE);
        }
    }
    let lamps = |radius: f32, stretch: Vec3, (stacks, slices): (u32, u32)| {
        let mut all = MeshData::new(Vec::new(), Vec::new());
        for z in LAMPS {
            let at = Vec3::new(0.0, SPRING + RISE - 0.225, z);
            hang(&mut all, &sphere_mesh(radius, stacks, slices), at, stretch);
        }
        vec![all]
    };
    let [globe, filament] = opal();
    let leather = leather(scene, ctx)?;
    // The poles on the platforms are the other car's.
    let poles = (b.poles.finish().into_iter())
        .map(|mut mesh| {
            let within = |i: &u16| mesh.vertices[usize::from(*i)].pos[2].abs() < BULKHEAD - 0.05;
            let kept = (mesh.indices.as_chunks::<3>().0.iter())
                .filter(|three| three.iter().all(within))
                .flatten()
                .copied()
                .collect();
            mesh.indices = kept;
            mesh
        })
        .collect();
    let all = |shapes: Vec<MeshData>, look: StandardMaterial, name: &'static str| {
        shapes.into_iter().map(move |shape| Piece { shape, look, name })
    };
    Ok(Overhead {
        ceiling: all(b.ceiling.finish(), looks.ceiling, "tram-ceiling").collect(),
        rest: all(b.varnish.finish(), looks.varnish, "tram-varnish")
            .chain(all(b.adverts.finish(), looks.adverts, "tram-adverts"))
            .chain(all(poles, looks.poles, "tram-brass"))
            .chain(all(b.rails.finish(), looks.rails, "tram-brass"))
            .chain(all(eyes.finish(), looks.poles, "tram-brass"))
            .chain(all(vec![straps], leather, "tram-strap"))
            .chain(all(cord.finish(), cloth, "bell-cord"))
            .chain(all(lamps(0.045, Vec3::new(0.8, 1.2, 0.8), (8, 12)), filament, "tram-lamp-filament"))
            .chain(all(lamps(0.085, Vec3::ONE, (16, 24)), globe, "tram-lamp"))
            .collect(),
    })
}
