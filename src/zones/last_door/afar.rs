//! The door as one sees it from the ride that ends before it: the same door and the same table in the same shallow
//! water, for the scene of the ride. In the end the two scenes are exchanged on the open sea, and nobody is to see that.

use std::fmt::Write as _;

use relic::prelude::*;

use super::door::Threshold;
use super::path::{self, Path};
use super::state::{LastDoor, smooth};
use super::{FLOOR, SKY, SUN, arrival, sea};
use crate::interact::spec::Pose3;
use crate::zone::{BuildCtx, BuildResult, Gap};

/// How high the ride is over the water, and the eye over the ride.
const HIGH: f32 = 0.84;
const EYE: f32 = 0.27;
/// How far before the place where one stands at first the ride ends, and how far before that one is in the room already.
const RISES: f32 = 1.2;
const WITHIN: f32 = 1.5;
/// How much light its white paint has of its own in the distance, against the sun: there it would be a dark one.
const GLOWS: f32 = 0.12;
/// From how near on, as a share, it throws a shadow: some fifty metres away.
const SHADOW: f32 = 0.87;
/// How far from the door the shallows end, over how many metres, and how deep it is behind them.
const SHALLOWS: f32 = 38.0;
const SHELVES: f32 = 30.0;
const DEEP: f32 = 4.5;
/// From how near on, as a share, there is any sand, and from how near on it lies where it does: before that nobody sees it
/// through the water, but from high up in the valley there is no telling which of the two is on top.
const SANDY: (f32, f32) = (0.50, 0.62);
/// How far under that it comes from.
const SUNK: f32 = 3.0;

/// Where the ride comes into the room: over open water.
pub(crate) fn landing() -> Gap {
    let lands = arrival().position.with_y(HIGH) + Vec3::Z * RISES;
    Gap::new(lands + Vec3::Z * WITHIN, Vec3::NEG_Z).with_within(WITHIN)
}

/// The sand from the door to where it is too deep to see any, with the ripples it has in the room.
fn shallows() -> MeshData {
    const ROWS: u16 = 15;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let far = |k: u16| match k {
        0 => -sea::WIDE,
        _ => SHALLOWS + SHELVES * f32::from(k - 1) / f32::from(ROWS - 1),
    };
    let low = |z: f32| -DEEP * smooth((z - SHALLOWS) / SHELVES);
    for k in 0..=ROWS {
        let z = far(k);
        let normal = Vec3::new(0.0, 1.0, -(low(z + 0.5) - low(z - 0.5))).normalize();
        for x in [-sea::WIDE, sea::WIDE] {
            let uv = [x + sea::WIDE, z + sea::WIDE];
            (mesh.vertices).push(Vertex::new([x, low(z), z], normal.to_array(), uv));
        }
        if let Some(a) = k.checked_sub(1).map(|k| k * 2) {
            mesh.indices.extend([a, a + 2, a + 1, a + 1, a + 2, a + 3]);
        }
    }
    mesh
}

/// All that is to be seen of it.
pub(crate) struct Afar {
    door: Threshold,
    paint: Vec<NodeId>,
    casts: Vec<NodeId>,
    path: Path,
    /// The sand, and where it lies in the end.
    sand: (NodeId, Vec3),
}

impl Afar {
    /// Puts the door where it stands at `at` in the scene of the ride.
    pub fn new(ctx: &mut BuildCtx<'_>, scene: &mut Scene, at: &Pose3) -> BuildResult<Self> {
        let still = LastDoor::default();
        let mut own = BuildCtx {
            assets: ctx.assets,
            dir: "last-door",
        };
        let before = scene.meshes().len();
        let (door, _) = Threshold::new(&mut own, scene)?;
        let casts = (scene.meshes().iter().skip(before))
            .filter(|entry| entry.cast_shadow)
            .map(|entry| entry.node)
            .collect();
        door.draw(scene, &still, 0.0);
        door.stand(scene, at);
        let sand = sea::sand(ctx, scene)?;
        let lies = at.position + Vec3::Y * FLOOR;
        let sand = scene.add(
            Mesh::new(Geometry::custom(shallows()), sand)
                .with_name("shallows")
                .with_position(lies)
                .with_rotation(at.rotation)
                .with_cast_shadow(false),
        );
        let path = Path::new(scene, at);
        let paint = (scene.meshes().iter())
            .map(|entry| entry.node)
            .filter(|node| {
                (scene.graph().node(*node))
                    .is_some_and(|n| matches!(n.name.as_str(), "door-leaf" | "door-frame"))
            })
            .collect();
        Ok(Self {
            door,
            paint,
            casts,
            path,
            sand: (sand, lies),
        })
    }

    /// Shows it to somebody who has come `near` it, `0.0..=1.0`: from afar nothing is lit by the light behind it.
    pub fn show(&self, scene: &mut Scene, near: f32, time: f32) {
        self.door.dim(scene, near);
        let (sand, lies) = self.sand;
        scene.set_visible(sand, near > SANDY.0);
        if let Some(sand) = scene.transform_mut(sand) {
            let up = smooth((near - SANDY.0) / (SANDY.1 - SANDY.0));
            sand.position = lies - Vec3::Y * (SUNK * (1.0 - up));
        }
        // From further away nobody sees its shadow.
        for node in &self.casts {
            if let Some(mut node) = scene.node_mut_by_id(*node) {
                node.set_cast_shadow(near > SHADOW);
            }
        }
        for node in &self.paint {
            if let Some(paint) = scene.material_mut(*node) {
                paint.emissive = GLOWS * (1.0 - near);
            }
        }
        self.path.draw(scene, &LastDoor::default(), time);
    }
}

/// Towards the sun as one sees it where the ride comes into the room: the sky there is not endlessly far away.
pub(crate) fn sun_from_there() -> Vec3 {
    (SUN.normalize() * SKY - eye()).normalize_or(Vec3::NEG_Z)
}

/// Where the eye is then, from the door.
fn eye() -> Vec3 {
    landing().middle + Vec3::Y * EYE
}

/// The sky over the door for a scene in which that stands at `door`: `dawn_there(way, sun, time, near)` is what one
/// sees along `way` when the sun is towards `sun`, from as far beside the middle of it as [`eye`] is once one is `near`.
pub(crate) fn dawn_there(door: &Pose3) -> String {
    let mut wgsl = path::to_door(door);
    let at = eye();
    let _ = write!(
        wgsl,
        "fn on_dome(way: vec3<f32>, high: f32, near: f32) -> vec3<f32> {{
    let stands = vec3<f32>({:?}, high, {:?}) * near;
    let along = dot(way, stands);
    let far = sqrt(along * along - dot(stands, stands) + {SKY:?} * {SKY:?}) - along;
    return (stands + way * far) / {SKY:?};
}}
fn dawn_there(way: vec3<f32>, sun: vec3<f32>, time: f32, near: f32) -> vec3<f32> {{
    // A mirror looks up from under the water, but the sun stays where it is.
    let high = clamp(scene.camera_pos.y - {:?}, -{:?}, {:?});
    return sky_at_dawn(on_dome(way_to_door(way), high, near), on_dome(way_to_door(sun), {:?}, near), time);
}}
",
        at.x, at.z, door.position.y, at.y, at.y, at.y
    );
    wgsl
}

#[cfg(test)]
mod tests {
    use super::*;

    /// In the shallows it lies as it does in the room, and from there it only goes down.
    #[test]
    fn the_sand_shelves_away_from_the_door() {
        let mesh = shallows();
        let gate = landing();
        assert!(
            gate.middle.z + 15.0 < SHALLOWS,
            "one comes in over the shallows"
        );
        let mut last = 0.0;
        for vertex in &mesh.vertices {
            let [_, y, z] = vertex.pos;
            assert!(y <= last + 1e-6 && (z > SHALLOWS || y == 0.0), "{y} at {z}");
            assert_eq!(vertex.uv, [vertex.pos[0] + sea::WIDE, z + sea::WIDE]);
            assert!(vertex.normal[1] > 0.7);
            last = y;
        }
        assert_eq!(last, -DEEP);
        for face in mesh.indices.chunks(3) {
            let at = |k: usize| Vec3::from(mesh.vertices[face[k] as usize].pos);
            assert!((at(1) - at(0)).cross(at(2) - at(0)).y > 0.0);
        }
    }
}
