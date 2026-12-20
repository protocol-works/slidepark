//! The last seconds of the rides to the Landing Hall. Each has one thing there, and each time
//! somebody has just been: the hall's nine numbers along the last bend (`numbers.rs`), wet feet on
//! the ceiling (`prints.rs`), a lamp that still swings (`lantern.rs`), a hatch that stands open
//! (`hatch.rs`), and a late family on its way up (`ducklings.rs`).
//!
//! The last metres of a course are lined by the hall (see `seam.rs`), and what a ride has standing
//! there is found and hidden. Whatever has to be seen in there all the same is built [`aloft`], far
//! over the ride, and brought down by its vertex shader; it has to be out of sight again where the
//! scenes change, which is [`LEAD`] metres after the course ends.

pub(super) mod ducklings;
pub(super) mod hatch;
pub(super) mod lantern;
pub(in crate::links::under) mod numbers;
pub(super) mod prints;
mod unlit;

use relic::prelude::*;

use super::super::style;
use crate::links::join::{INSET, LEAD};
use crate::links::rail::Rail;
use crate::links::seam::SLEEVE;

/// How high over the ride things are built that are brought down by their shaders, in metres.
const ALOFT: f32 = 60.0;

/// `mesh` far over the ride.
fn aloft(mut mesh: MeshData) -> MeshData {
    for v in &mut mesh.vertices {
        v.pos[1] += ALOFT;
    }
    mesh
}

/// Brings a vertex down again, for a shader that starts with `BINDINGS_WGSL`.
const DOWN_WGSL: &str = r#"
fn brought_down(p: vec3<f32>) -> vec3<f32> { return p - vec3<f32>(0.0, 60.0, 0.0); }
"#;

/// How far from the middle of the tube along `rail` something is that lies on its wall `s` metres
/// along it, whether that is the ride's own or the lining of the hall.
fn inside(rail: &Rail, s: f32) -> f32 {
    let sleeve = rail.length() - SLEEVE;
    let lined = ((s - sleeve) / 0.04 + 0.5).clamp(0.0, 1.0);
    style().radius - INSET * lined - 0.004
}

/// The middle of the tube `s` metres along `rail`, also past its end, and the ways on and up.
fn beyond(rail: &Rail, s: f32) -> (Vec3, Vec3, Vec3) {
    let on = s.min(rail.length());
    let (along, _, up) = rail.frame(on);
    (rail.position(on) + along * (s - on), along, up)
}

/// Adds `mesh`, which is not where its vertices are.
fn put_down(scene: &mut Scene, mesh: MeshData, material: ShaderMaterial, name: &str) {
    scene.add(
        Mesh::from_shader(Geometry::custom(mesh), material)
            .with_name(name)
            .with_pickable(false)
            .with_frustum_culled(false)
            .with_cast_shadow(false),
    );
}
