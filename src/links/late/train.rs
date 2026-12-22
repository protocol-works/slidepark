//! The car of the first lap, taken apart so that its front can go: ahead of the passenger the car
//! opens onto the same car, and that onto the same.
//!
//! Its meshes are those of `tram/car.rs`, cut across behind the front bulkhead ([`Cut`]). What is
//! behind the cut and before the rear bulkhead is one length of the saloon, and there are
//! [`LENGTHS`] more of it: they are drawn out like the parts of a telescope while the front end goes
//! ahead, so that none of them comes from nowhere, and pushed together again in the dark.

use std::f32::consts::TAU;
use std::sync::Arc;

use relic::core::Vertex;
use relic::prelude::*;

use super::line::along;
use crate::links::meshkit::{Batch, smooth, tint};
use crate::links::tram::car::{BULKHEAD, FLOOR, HALF_WIDTH, HEAD, RISE, SILL, SPRING};

/// How many more lengths of the saloon there are, and how long each is.
pub(super) const LENGTHS: usize = 7;
pub(super) const LENGTH: f32 = 2.0 * BULKHEAD;

/// Where the car is cut: just behind the posts of the front bulkhead, and just before those of the
/// rear one.
const CUT: f32 = BULKHEAD - 0.052;

/// How many lengths are drawn out, second by second.
const DRAWN: [(f32, f32); 4] = [
    (64.0, 0.0),
    (75.5, LENGTHS as f32),
    (79.5, LENGTHS as f32),
    (87.0, 0.0),
];

/// How far the train of cars bends to a side from one length to the next, radians.
const BEND: f32 = 0.034;

/// The meshes the saloon is made of. Of the others only the front end is taken.
const SALOON: [&str; 6] = [
    "tram-varnish",
    "tram-floor",
    "tram-ceiling",
    "tram-adverts",
    "tram-benches",
    "tram-brass",
];

/// A mesh between two planes across the car.
struct Cut;

impl Cut {
    /// What of `mesh` lies between `from` and `to` along the car.
    fn between(mesh: &MeshData, from: f32, to: f32) -> MeshData {
        let mut out = MeshData::new(Vec::new(), Vec::new());
        let mut known: Vec<Option<u16>> = vec![None; mesh.vertices.len()];
        for triangle in mesh.indices.as_chunks::<3>().0 {
            let corners = triangle.map(|i| mesh.vertices[usize::from(i)]);
            let within = |v: &Vertex| v.pos[2] >= from && v.pos[2] <= to;
            if corners.iter().all(within) {
                for i in triangle {
                    let slot = &mut known[usize::from(*i)];
                    let index = *slot.get_or_insert_with(|| {
                        out.vertices.push(mesh.vertices[usize::from(*i)]);
                        (out.vertices.len() - 1) as u16
                    });
                    out.indices.push(index);
                }
                continue;
            }
            let kept = Self::side(corners.to_vec(), |v| v.pos[2] - from);
            let kept = Self::side(kept, |v| to - v.pos[2]);
            if kept.len() < 3 {
                continue;
            }
            let base = out.vertices.len() as u16;
            out.vertices.extend(&kept);
            for k in 1..kept.len() as u16 - 1 {
                out.indices.extend([base, base + k, base + k + 1]);
            }
        }
        out
    }

    /// The part of a flat piece where `over` is not negative.
    fn side(piece: Vec<Vertex>, over: impl Fn(&Vertex) -> f32) -> Vec<Vertex> {
        let mut kept = Vec::with_capacity(piece.len() + 1);
        for (index, a) in piece.iter().enumerate() {
            let b = &piece[(index + 1) % piece.len()];
            let (at_a, at_b) = (over(a), over(b));
            if at_a >= 0.0 {
                kept.push(*a);
            }
            if (at_a >= 0.0) != (at_b >= 0.0) {
                let k = at_a / (at_a - at_b);
                let mix = |p: &[f32], q: &[f32], i: usize| p[i] + (q[i] - p[i]) * k;
                kept.push(Vertex::new(
                    std::array::from_fn(|i| mix(&a.pos, &b.pos, i)),
                    std::array::from_fn(|i| mix(&a.normal, &b.normal, i)),
                    std::array::from_fn(|i| mix(&a.uv, &b.uv, i)),
                ));
            }
        }
        kept
    }
}

/// One mesh of the saloon and where it hangs in a length of it.
struct Stock {
    node: NodeId,
    own: Mat4,
}

/// The train of cars.
pub(super) struct Train {
    /// The front end: it goes ahead.
    front: NodeId,
    /// Every length of the saloon, this one first.
    stock: Vec<Stock>,
    /// The panes, and what they are lit with by day.
    panes: Vec<(NodeId, [[f32; 4]; 3])>,
    /// Straps and lamps of the lengths ahead.
    hung: Vec<Stock>,
    /// One light in each length ahead, by its number in the scene.
    lights: Vec<usize>,
    /// The lights of this one, with their strength by day: lamps first.
    own: Vec<(usize, f32)>,
    /// The colour of what the floor gives back.
    floor: [f32; 3],
}

/// Where a length ahead is now.
#[derive(Clone, Copy, Debug)]
pub(super) struct Berth {
    /// Its middle and the way it is turned, in the car's coordinates.
    pub at: Vec3,
    pub turn: Quat,
    /// How much of it is drawn out, `0.0..=1.0`.
    pub out: f32,
}

impl Berth {
    fn matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            Vec3::new(1.0, 1.0, self.out.max(1e-3)),
            self.turn,
            self.at,
        )
    }
}

/// Where everything ahead is at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Drawn {
    /// The lengths.
    pub berths: [Berth; LENGTHS],
    /// The front end: how it is moved from where it belongs.
    pub front: (Vec3, Quat),
    /// How many lengths are out, with a fraction.
    pub count: f32,
}

impl Drawn {
    /// How it is after `ride` seconds, while the scene's clock says `time`.
    pub(super) fn at(ride: f32, time: f32) -> Self {
        let count = along(&DRAWN, ride);
        // The bend wanders down the train, slowly, and only once there is a train.
        let sway = BEND * (count / 3.0).min(1.0);
        let bend = |k: f32| sway * (time * 0.21 - k * 0.55 + 0.6).sin();
        let mut joint = Vec3::new(0.0, 0.0, -BULKHEAD);
        let mut turn = 0.0;
        let berths = std::array::from_fn(|k| {
            let out = (count - k as f32).clamp(0.0, 1.0);
            turn += bend(k as f32) * out;
            let turned = Quat::from_rotation_y(turn);
            let half = turned * Vec3::NEG_Z * (LENGTH * 0.5 * out);
            let berth = Berth {
                at: joint + half,
                turn: turned,
                out,
            };
            joint += half * 2.0;
            berth
        });
        let turned = Quat::from_rotation_y(turn);
        Self {
            berths,
            front: (joint - turned * Vec3::new(0.0, 0.0, -BULKHEAD), turned),
            count,
        }
    }

    /// The middle of the train `ahead` metres before the passenger (or behind), how it is turned
    /// there, and how much of a train there is so far out.
    pub(super) fn along(&self, ahead: f32) -> (Vec3, Quat, f32) {
        let mut past = ahead - BULKHEAD;
        for berth in &self.berths {
            let long = LENGTH * berth.out;
            if past > 0.0 && past <= long {
                let own = berth.turn * Vec3::NEG_Z * (past - long * 0.5);
                return (berth.at + own, berth.turn, 1.0);
            }
            if past > 0.0 {
                past -= long;
            }
        }
        let (at, turn) = self.front;
        if past <= 0.0 {
            // In the passenger's own length, up to its rear end.
            let there = smooth(-BULKHEAD, -BULKHEAD + 0.8, ahead);
            return (Vec3::NEG_Z * ahead, Quat::IDENTITY, there);
        }
        let own = turn * Vec3::NEG_Z * (BULKHEAD + past);
        (at + own, turn, smooth(0.6, 0.0, past))
    }
}

/// The frame where one length meets the next: a round arch of carved wood with gilt in it. It is
/// `z` metres from the middle of a length, and belongs to its far end.
fn arch(wood: &mut Batch, gilt: &mut Batch, z: f32) {
    const STEPS: u32 = 72;
    const DEEP: f32 = 0.075;
    let middle = Vec3::new(0.0, 1.78, z);
    let radius = 1.06;
    let ring = |k: u32| {
        let a = k as f32 / STEPS as f32 * TAU;
        Vec3::new(a.sin(), -a.cos(), 0.0)
    };
    // Out to the walls, the floor and the ceiling, whichever comes first.
    let outer = |out: Vec3| {
        let wall = (HALF_WIDTH + 0.02) / out.x.abs().max(1e-4);
        let floor = if out.y < 0.0 {
            (middle.y - FLOOR) / -out.y
        } else {
            f32::MAX
        };
        let mut r = wall.min(floor);
        while r > radius {
            let p = middle + out * r;
            let x = (p.x / HALF_WIDTH).clamp(-1.0, 1.0);
            if p.y < SPRING || p.y < SPRING + RISE * (1.0 - x * x).sqrt() + 0.01 {
                break;
            }
            r -= 0.01;
        }
        middle + out * r.max(radius + 0.02)
    };
    for k in 0..STEPS {
        let (o0, o1) = (ring(k), ring(k + 1));
        let (a0, a1) = (middle + o0 * radius, middle + o1 * radius);
        let (b0, b1) = (outer(o0), outer(o1));
        for side in [-1.0_f32, 1.0] {
            let off = Vec3::Z * (side * DEEP);
            let uv = |p: Vec3| [p.x * 0.8, p.y * 0.8];
            wood.quad(
                [a0 + off, a1 + off, b1 + off, b0 + off],
                [uv(a0), uv(a1), uv(b1), uv(b0)],
                off,
            );
        }
        let u = k as f32 * radius * TAU / STEPS as f32;
        let step = radius * TAU / STEPS as f32;
        let deep = Vec3::Z * DEEP;
        wood.quad_n(
            [a0 - deep, a1 - deep, a1 + deep, a0 + deep],
            [[0.0, u], [0.0, u + step], [0.14, u + step], [0.14, u]],
            [-o0, -o1, -o1, -o0],
            -(o0 + o1),
        );
        // A gilt rope round the opening, a plain bead further out, and leaves between them.
        for (r, thick) in [(radius + 0.006, 0.017), (radius + 0.15, 0.009)] {
            let (p, q) = (middle + o0 * r + deep, middle + o1 * r + deep);
            if outer(o0).distance(middle) > r && outer(o1).distance(middle) > r {
                gilt.rod(p, q, thick, 6);
            }
        }
        if k % 2 == 0 && outer(o0).distance(middle) > radius + 0.14 {
            let turn = Quat::from_rotation_z(k as f32 / STEPS as f32 * TAU);
            let at = middle + o0 * (radius + 0.078) + deep;
            let leaf = turn * Quat::from_rotation_z(0.42) * Quat::from_rotation_x(0.35);
            wood.cuboid(at, Vec3::new(0.018, 0.058, 0.014), leaf);
        }
    }
    // The jambs behind it, that close the joint.
    for side in [-1.0_f32, 1.0] {
        wood.cuboid(
            Vec3::new(side * (HALF_WIDTH + 0.02), (FLOOR + SPRING) * 0.5, z),
            Vec3::new(0.05, (SPRING - FLOOR) * 0.5, DEEP * 0.8),
            Quat::IDENTITY,
        );
    }
}

impl Train {
    /// Takes the car whose body is `body` apart. `lights` are the numbers of the lights it has.
    pub(super) fn new(scene: &mut Scene, body: NodeId, lights: std::ops::Range<usize>) -> Self {
        let front = scene.add_group_to(body, "late-front", Transform::default());
        let parent = |scene: &Scene, node: NodeId| scene.graph().node(node).and_then(|n| n.parent);
        let name = |scene: &Scene, node: NodeId| {
            (scene.graph().node(node)).map_or_else(String::new, |n| n.name.clone())
        };
        // Of the car itself, and of what hangs in it.
        struct Piece {
            node: NodeId,
            name: String,
            shape: Geometry,
            look: StandardMaterial,
            shader: Option<ShaderMaterial>,
            own: Mat4,
            shadow: bool,
        }
        let pieces: Vec<Piece> = (scene.meshes().iter())
            .filter_map(|mesh| {
                let up = parent(scene, mesh.node)?;
                let hung = parent(scene, up) == Some(body);
                if up != body && !hung {
                    return None;
                }
                let of = |node| scene.graph().node(node).map(|n| n.transform);
                let mut own = of(mesh.node)?.local_matrix();
                if hung {
                    own = Mat4::from_translation(of(up)?.position) * own;
                }
                Some(Piece {
                    node: mesh.node,
                    name: name(scene, mesh.node),
                    shape: mesh.geometry.clone(),
                    look: mesh.material,
                    shader: mesh.shader.clone(),
                    own,
                    shadow: mesh.cast_shadow,
                })
            })
            .collect();
        let (mut stock, mut hung, mut panes) = (Vec::new(), Vec::new(), Vec::new());
        let row = |scene: &mut Scene, shape: Geometry, look, count, name: &str, shadow| {
            scene.add_instanced_mesh_to(
                body,
                InstancedMesh::new(shape, look, count)
                    .with_name(name)
                    .with_cast_shadow(shadow)
                    .with_pickable(false)
                    .with_frustum_culled(false),
            )
        };
        for piece in pieces {
            let Geometry::Custom(mesh) = &piece.shape else {
                // The lamps.
                let node = row(scene, piece.shape, piece.look, LENGTHS, &piece.name, false);
                hung.push(Stock {
                    node,
                    own: piece.own,
                });
                continue;
            };
            if piece.name == "tram-strap" {
                let node = row(scene, piece.shape, piece.look, LENGTHS, &piece.name, false);
                hung.push(Stock {
                    node,
                    own: piece.own,
                });
                continue;
            }
            let saloon = SALOON.contains(&piece.name.as_str());
            let part = |from: f32, to: f32| {
                let cut = Cut::between(mesh, from, to);
                (!cut.is_empty()).then(|| Geometry::custom(cut))
            };
            if let Some(shape) = part(-100.0, -CUT) {
                let mut ahead = Mesh::new(shape, piece.look)
                    .with_name(&piece.name)
                    .with_cast_shadow(piece.shadow);
                if let Some(shader) = &piece.shader {
                    ahead = ahead.with_shader(shader.clone()).with_pickable(false);
                }
                let node = scene.add_mesh_to(front, ahead);
                if let Some(shader) = &piece.shader {
                    panes.push((node, std::array::from_fn(|k| shader.uniforms[k + 1])));
                }
            }
            if let Some(shader) = &piece.shader {
                let day = std::array::from_fn(|k| shader.uniforms[k + 1]);
                panes.push((piece.node, day));
            }
            if saloon && let Some(shape) = part(-CUT, CUT) {
                let node = row(
                    scene,
                    shape,
                    piece.look,
                    LENGTHS + 1,
                    &piece.name,
                    piece.shadow,
                );
                stock.push(Stock {
                    node,
                    own: Mat4::IDENTITY,
                });
            }
            let rest = part(if saloon { CUT } else { -CUT }, 100.0);
            match (rest, scene.mesh_mut(piece.node)) {
                (Some(rest), Some(mesh)) => mesh.geometry = rest,
                _ => {
                    scene.set_visible(piece.node, false);
                }
            }
        }
        // The arches between them, in the wood and the brass of the car.
        let (mut wood, mut gilt) = (Batch::new(), Batch::new());
        arch(&mut wood, &mut gilt, -BULKHEAD);
        let look = |name: &str| {
            (scene.instanced_meshes().iter())
                .find(|m| m.mesh.name == name)
                .map(|m| m.mesh.material)
        };
        let (varnish, brass) = (look("tram-varnish"), look("tram-brass"));
        for (batch, look) in [(wood, varnish), (gilt, brass)] {
            for mesh in batch.finish() {
                let look = look.unwrap_or_default();
                let node = row(
                    scene,
                    Geometry::Custom(Arc::new(mesh)),
                    look,
                    LENGTHS,
                    "late-arch",
                    false,
                );
                hung.push(Stock {
                    node,
                    own: Mat4::IDENTITY,
                });
            }
        }
        let floor = (scene.point_lights().get(lights.start + 3)).map_or([1.0; 3], |l| l.color);
        let own = lights
            .filter_map(|index| Some((index, scene.point_lights().get(index)?.intensity)))
            .collect();
        let ahead = (0..LENGTHS)
            .map(|_| scene.add_point_light(PointLight::new(Vec3::ZERO, 0xffb870, 0.0, 6.5)))
            .collect();
        Self {
            front,
            stock,
            panes,
            hung,
            lights: ahead,
            own,
            floor,
        }
    }

    /// Puts everything where `drawn` has it. `lamps` is how bright the lamps are, `sun` how much is
    /// left of the light the sun throws up from the floor, `wet` how much of it comes from water, and
    /// `body` where the car is in the world.
    pub(super) fn draw(
        &self,
        scene: &mut Scene,
        drawn: &Drawn,
        body: Mat4,
        (lamps, sun, wet): (f32, f32, f32),
    ) {
        if let Some(front) = scene.transform_mut(self.front) {
            (front.position, front.rotation) = drawn.front;
        }
        let out = drawn.count.ceil() as usize;
        for stock in &self.stock {
            if let Some(mesh) = scene.instanced_mesh_mut(stock.node) {
                mesh.set_instance_count(out + 1);
                mesh.refit_matrices(|index, matrix| {
                    *matrix = match index.checked_sub(1).and_then(|k| drawn.berths.get(k)) {
                        Some(berth) => berth.matrix() * stock.own,
                        None => stock.own,
                    };
                });
            }
        }
        for stock in &self.hung {
            scene.set_visible(stock.node, out > 0);
            if let Some(mesh) = scene.instanced_mesh_mut(stock.node) {
                mesh.set_instance_count(out.max(1));
                mesh.refit_matrices(|index, matrix| {
                    if let Some(berth) = drawn.berths.get(index) {
                        *matrix = berth.matrix() * stock.own;
                    }
                });
            }
        }
        let lights = scene.point_lights_mut();
        for (berth, index) in drawn.berths.iter().zip(&self.lights) {
            if let Some(light) = lights.get_mut(*index) {
                light.position = body.transform_point3(berth.at + Vec3::Y * 2.2);
                light.intensity = 1.1 * lamps * berth.out * berth.out;
            }
        }
        // Three lamps, and then what the floor gives back.
        for (k, (index, strength)) in self.own.iter().enumerate() {
            if let Some(light) = lights.get_mut(*index) {
                light.intensity = strength * if k < 3 { lamps } else { sun.max(0.17 * wet) };
                if k >= 3 {
                    // The lamps come back up from the water.
                    let dry = Vec3::from(self.floor);
                    light.color = dry.lerp(Vec3::new(0.42, 0.88, 0.76), wet).to_array();
                }
            }
        }
        // Dirt glows against the sun, and there is less and less of that.
        for (node, day) in &self.panes {
            if let Some(shader) = scene.shader_mut(*node) {
                for (slot, day) in day.iter().enumerate() {
                    let left = if slot == 0 {
                        sun * sun
                    } else {
                        0.10 + 0.9 * sun
                    };
                    shader.uniforms[slot + 1] =
                        [day[0] * left, day[1] * left, day[2] * left, day[3]];
                }
            }
        }
    }
}

/// The colour of lamplight, linear.
pub(super) fn lamplight() -> [f32; 3] {
    tint(0xffc27e, 1.0)
}

/// How high the windows reach, for whoever mirrors them.
pub(super) const WINDOWS: (f32, f32) = (SILL, HEAD);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_mesh_loses_nothing() {
        let area = |mesh: &MeshData| {
            (mesh.indices.as_chunks::<3>().0.iter())
                .map(|t| {
                    let [a, b, c] = t.map(|i| Vec3::from(mesh.vertices[usize::from(i)].pos));
                    (b - a).cross(c - a).length() * 0.5
                })
                .sum::<f32>()
        };
        let mut batch = Batch::new();
        batch.cuboid(
            Vec3::ZERO,
            Vec3::new(1.0, 0.5, 3.0),
            Quat::from_rotation_y(0.4),
        );
        let whole = batch.finish().remove(0);
        let parts = [(-9.0, -1.1), (-1.1, 0.7), (0.7, 9.0)]
            .map(|(from, to)| Cut::between(&whole, from, to));
        let sum: f32 = parts.iter().map(area).sum();
        assert!((sum - area(&whole)).abs() < 1e-3);
        for (part, (from, to)) in parts.iter().zip([(-9.0, -1.1), (-1.1, 0.7), (0.7, 9.0)]) {
            assert!(!part.is_empty());
            let inside = |v: &Vertex| (from - 1e-4..=to + 1e-4).contains(&v.pos[2]);
            assert!(part.vertices.iter().all(inside));
        }
    }

    /// The lengths follow one another without a gap, and the front end after the last.
    #[test]
    fn the_train_hangs_together() {
        for ride in [60.0, 66.0, 70.3, 77.0, 83.0, 90.0] {
            let drawn = Drawn::at(ride, ride);
            let mut joint = Vec3::NEG_Z * BULKHEAD;
            for berth in drawn.berths.iter().filter(|berth| berth.out > 0.0) {
                let half = berth.turn * Vec3::NEG_Z * (LENGTH * 0.5 * berth.out);
                assert!((berth.at - half).distance(joint) < 1e-3);
                joint = berth.at + half;
            }
            let (at, turn) = drawn.front;
            assert!((at + turn * (Vec3::NEG_Z * BULKHEAD)).distance(joint) < 1e-3);
            // Whatever goes through all of it goes without a jump.
            let mut last = drawn.along(-3.0).0;
            for step in 1..700 {
                let next = drawn.along(-3.0 + 0.1 * step as f32).0;
                assert!(next.distance(last) < 0.2, "{ride} {step}");
                last = next;
            }
        }
        assert!(Drawn::at(60.0, 9.0).front.0.length() < 1e-3);
        assert!(Drawn::at(90.0, 9.0).front.0.length() < 1e-3);
    }
}
