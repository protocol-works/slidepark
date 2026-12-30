//! The inside of the car on the last evening. It is the car of the ride: whoever leaves in it is there before they
//! know. So over the heads it has the boards, the hoops, the cards, the straps and the lamps of that one
//! (`links/tram/car/loan.rs`), and its roof is as much higher as they need. What it has there today is taken out.

use relic::prelude::*;

use super::super::roof::WIRE_Y;
use super::super::tram::{BULKHEAD, CANT, CROWN, EAVE};
use super::super::{TRACKS, TRAM_Z};
use super::Kit;
use super::apart::cut;
use super::state::leave;
use crate::interact::kit::Parts;
use crate::links::late::night;

/// Where its windows end over the rails of the ride, and how far its walls are from the middle.
pub fn windows() -> (f32, f32) {
    (CANT - rails(), 1.07)
}

/// How high the rails of the ride are in the shed.
fn rails() -> f32 {
    leave::middle(Vec3::ZERO).y
}

/// How much higher its crown is than today's, with the thickness of the roof.
fn higher() -> f32 {
    rails() + night::SPRING + night::RISE + 0.045 - CROWN
}

/// To either side of the middle: up to where the roof is as high as over the saloon, and from where on it is as low as
/// it is today.
const SLOPES: (f32, f32) = (BULKHEAD + 0.06, 4.35);
/// The ceiling of today and all that is on it is below that.
const SKIN: f32 = 3.19;

/// Where something at `at`, round the middle of the car, is when the roof is higher: all of the roof, what stands on it, and
/// ever less of what reaches up to the wire.
pub fn raised(at: Vec3) -> Vec3 {
    let there = ((SLOPES.1 - at.z.abs()) / (SLOPES.1 - SLOPES.0)).clamp(0.0, 1.0);
    let on = ((at.y - EAVE) / (CROWN - EAVE)).clamp(0.0, 1.0);
    let off = 1.0 - ((at.y - 3.5) / (WIRE_Y - 0.1 - 3.5)).clamp(0.0, 1.0);
    at + Vec3::Y * higher() * there * on * off
}

/// What becomes of a piece of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fate {
    /// It is not there.
    Out,
    /// It is of the roof, and goes when that does.
    Roof,
    Stays,
}

/// What it is made of, as far as that matters: its wood, its canvas, or anything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Made {
    Wood,
    Canvas,
    Other,
}

/// What becomes of `piece`, which is all in the saloon or all out of it, in the coordinates of the car.
fn fate(piece: &cut::Triangle, made: Made) -> Fate {
    let (low, high) = cut::reach(piece);
    let side = low.x.abs().max(high.x.abs());
    let near = if low.x * high.x > 0.0 { low.x.abs().min(high.x.abs()) } else { 0.0 };
    let end = low.z.abs().max(high.z.abs());
    if (low.z + high.z).abs() * 0.5 > BULKHEAD {
        return Fate::Stays;
    }
    match made {
        Made::Canvas => return Fate::Roof,
        Made::Wood if low.y > CROWN => return Fate::Roof,
        _ => {}
    }
    let over = high.y < SKIN && (low.y > EAVE - 0.08 && side < 1.12 || low.y > 2.55 && side < 1.06);
    let straps = low.y > 2.2 && high.y < 2.66 && near > 0.4 && side < 0.62;
    // The posts at the ends of the benches: the others are by the doors.
    let posts = low.y > 1.2 && near > 0.6 && side < 0.66 && end > 3.54 && end < 3.62;
    if over || straps || posts { Fate::Out } else { Fate::Stays }
}

/// The car as it is then.
pub struct Saloon {
    /// What of today's is not there.
    pub gone: Vec<NodeId>,
    /// What is there instead, and stays, and what of it goes when the roof opens.
    pub stays: Vec<NodeId>,
    pub roof: Vec<NodeId>,
    /// What the boards are made of that lift off: the canvas, and the paint under it.
    pub canvas: StandardMaterial,
    pub paint: StandardMaterial,
}

/// A piece of the car round its middle.
fn moved(one: &cut::Triangle, by: Vec3) -> cut::Triangle {
    one.map(|corner| cut::Corner { at: corner.at + by, ..corner })
}

impl Saloon {
    /// Fits out the car whose meshes are at `car`, of which those at `lid` have the ceiling, the planks on the roof, and
    /// its canvas.
    pub fn new(scene: &mut Scene, kit: &Kit, car: &[NodeId], lid: &[Vec<NodeId>; 3]) -> Self {
        let middle = Vec3::new(TRACKS[1], 0.0, TRAM_Z);
        let look = |scene: &Scene, node: NodeId| {
            let mesh = scene.meshes().iter().find(|mesh| mesh.node == node)?;
            Some((mesh.material, mesh.cast_shadow, mesh.reflect_in_mirrors))
        };
        let canvas = lid[2].first().and_then(|node| look(scene, *node)).map(|(look, ..)| look).unwrap_or_default();
        let paint = kit.overhead.ceiling.first().map_or(canvas, |piece| piece.look);
        let mut fitted = Self { gone: Vec::new(), stays: Vec::new(), roof: Vec::new(), canvas, paint };
        let add = |scene: &mut Scene, shape: MeshData, (look, casts, mirrored), name: &str, all: &mut Vec<NodeId>| {
            let mesh = Mesh::new(Geometry::custom(shape), look)
                .with_name(name)
                .with_cast_shadow(casts)
                .with_reflect_in_mirrors(mirrored)
                .with_pickable(false);
            let node = scene.add(mesh);
            scene.set_visible(node, false);
            all.push(node);
        };
        for node in car {
            let made = match node {
                node if lid[1].contains(node) => Made::Wood,
                node if lid[2].contains(node) => Made::Canvas,
                _ => Made::Other,
            };
            let (mut stays, mut roof, mut other) = (Vec::new(), Vec::new(), false);
            for one in cut::triangles(scene, *node) {
                let one = moved(&one, -middle);
                let (low, high) = cut::reach(&one);
                if high.y < 2.2 && fate(&one, made) != Fate::Out {
                    stays.push(moved(&one, middle));
                    continue;
                }
                let ends = [-1.0e3, -SLOPES.1, -SLOPES.0, -BULKHEAD, BULKHEAD, SLOPES.0, SLOPES.1, 1.0e3];
                let whole = high.y < 2.5 || ends.windows(2).any(|part| low.z >= part[0] && high.z <= part[1]);
                let parts = if whole {
                    vec![one]
                } else {
                    (ends.windows(2)).flat_map(|part| cut::between_floor_cuts(&one, [-1.0e3, 1.0e3, part[0], part[1]])).collect()
                };
                for part in parts {
                    let up = part.map(|corner| cut::Corner { at: raised(corner.at), ..corner });
                    other |= (up[0].at, up[1].at, up[2].at) != (part[0].at, part[1].at, part[2].at);
                    match fate(&part, made) {
                        Fate::Out => other = true,
                        Fate::Roof => roof.push(moved(&up, middle)),
                        Fate::Stays => stays.push(moved(&up, middle)),
                    }
                }
            }
            if !other && roof.is_empty() {
                continue;
            }
            let Some(own) = look(scene, *node) else { continue };
            fitted.gone.push(*node);
            for mesh in cut::meshes(&stays) {
                add(scene, mesh, own, "late-car", &mut fitted.stays);
            }
            for mesh in cut::meshes(&roof) {
                add(scene, mesh, own, "late-car-roof", &mut fitted.roof);
            }
        }
        // That of the ride, a little shorter.
        let place = Mat4::from_scale_rotation_translation(
            Vec3::new(1.0, 1.0, BULKHEAD / night::HALF),
            Quat::IDENTITY,
            leave::middle(Vec3::ZERO),
        );
        let fit = |scene: &mut Scene, piece: &night::Piece, all: &mut Vec<NodeId>| {
            let mut shape = Parts::new();
            shape.add(&piece.shape, place);
            add(scene, shape.mesh(), (piece.look, false, false), piece.name, all);
        };
        for piece in &kit.overhead.ceiling {
            fit(scene, piece, &mut fitted.roof);
        }
        for piece in &kit.overhead.rest {
            fit(scene, piece, &mut fitted.stays);
        }
        fitted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_roof_is_higher_over_the_saloon_and_nowhere_else() {
        let crown = raised(Vec3::new(0.0, CROWN, 1.0)).y;
        assert!((crown - rails() - night::SPRING - night::RISE - 0.045).abs() < 1e-4, "{crown}");
        assert!(crown > CROWN + 0.1 && crown < CROWN + 0.25);
        for at in [Vec3::new(1.1, EAVE, 0.0), Vec3::new(0.0, CROWN, 4.4), Vec3::new(0.3, WIRE_Y, 0.1)] {
            assert_eq!(raised(at), at);
        }
    }

    #[test]
    fn what_is_over_the_heads_today_is_taken_out() {
        let at = |x: f32, y: f32, z: f32| {
            let corner = |dx: f32, dz: f32| cut::Corner {
                at: Vec3::new(x + dx, y, z + dz),
                out: Vec3::Y,
                uv: Vec2::ZERO,
                lit: Vec2::ZERO,
            };
            [corner(0.0, 0.0), corner(0.004, 0.0), corner(0.0, 0.004)]
        };
        for (piece, made, fated) in [
            (at(0.0, 3.0, 1.5), Made::Other, Fate::Out),
            (at(0.5, 2.6, -2.0), Made::Other, Fate::Out),
            (at(-0.5, 2.3, 2.0), Made::Other, Fate::Out),
            (at(0.63, 2.0, 3.58), Made::Other, Fate::Out),
            (at(0.3, 3.27, 2.0), Made::Wood, Fate::Roof),
            (at(0.5, 3.05, 2.0), Made::Canvas, Fate::Roof),
            (at(0.5, 3.05, 4.0), Made::Canvas, Fate::Stays),
            (at(1.07, 2.7, 1.0), Made::Other, Fate::Stays),
            (at(0.5, 3.36, 0.0), Made::Other, Fate::Stays),
            (at(0.7, 1.23, 0.0), Made::Other, Fate::Stays),
        ] {
            assert_eq!(fate(&piece, made), fated, "{piece:?}");
        }
    }
}
