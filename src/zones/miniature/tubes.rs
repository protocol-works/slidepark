//! The two tubes of the slides: the one that comes in by the back wall, and the one behind the
//! mouth, which bends down under the floor and out of sight.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::loft::{BORE, LIP};
use super::paints::Paints;
use super::state::MOUTH;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// How sharp the way out bends, about which angle, and how far it goes on after that.
const BEND: f32 = 1.15;
const FALLS: f32 = 0.98;
/// How far it goes level first, so that its end is flush with the wall, and how far behind it.
const LEVEL_FOR: f32 = 0.32;
const BEHIND: f32 = 0.06;
const RUNS_ON: f32 = 2.6;
/// Knots along the bend, and round a tube.
const FINE: usize = 14;
const ROUND: u16 = 56;
/// How far apart the seams are.
const SECTION: f32 = 0.86;

/// The middle of the way out, from the mouth on.
pub fn way_out() -> Vec<Vec3> {
    let from = MOUTH + Vec3::X * BEHIND;
    let mut path = vec![from, from + Vec3::X * (LEVEL_FOR * 0.5)];
    let bend = from + Vec3::X * LEVEL_FOR;
    path.extend((0..=FINE).map(|k| {
        let a = FALLS * k as f32 / FINE as f32;
        bend + Vec3::new(a.sin(), a.cos() - 1.0, 0.0) * BEND
    }));
    let end = path[path.len() - 1];
    let on = Vec3::new(FALLS.cos(), -FALLS.sin(), 0.0);
    path.extend((1..=6).map(|k| end + on * (RUNS_ON * k as f32 / 6.0)));
    path
}

/// The middle of the way in, down to its lip.
pub fn way_in() -> Vec<Vec3> {
    (0..=6)
        .map(|k| LIP + Vec3::Z * 2.4 * (1.0 - k as f32 / 6.0))
        .collect()
}

/// The knots of `path`: where each is, the way it goes there, its side and its up, and how far
/// along it is.
fn knots(path: &[Vec3]) -> Vec<(Vec3, Vec3, Vec3, f32)> {
    let last = path.len().saturating_sub(1);
    let mut far = 0.0;
    (0..path.len())
        .map(|i| {
            if i > 0 {
                far += path[i].distance(path[i - 1]);
            }
            let ahead = (path[(i + 1).min(last)] - path[i.saturating_sub(1)]).normalize_or(Vec3::Z);
            let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
            (path[i], side, side.cross(ahead), far)
        })
        .collect()
}

/// A skin round `path`: `reach` gives how far it stands from the middle by the angle from the foot
/// and the distance along, and `arc` which part of the round it covers.
fn skin(
    path: &[Vec3],
    (from, to): (f32, f32),
    round: u16,
    reach: impl Fn(f32, f32) -> f32,
) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let knots = knots(path);
    for (at, side, up, far) in &knots {
        for i in 0..=round {
            let a = from + (to - from) * f32::from(i) / f32::from(round);
            let out = *side * a.sin() - *up * a.cos();
            let r = reach(a, *far);
            mesh.vertices.push(Vertex::new(
                (*at + out * r).to_array(),
                (-out).to_array(),
                [a * BORE, *far],
            ));
        }
    }
    let wide = round + 1;
    for j in 0..knots.len().saturating_sub(1) as u16 {
        for i in 0..round {
            let a = j * wide + i;
            let (b, c, d) = (a + 1, a + wide, a + wide + 1);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    mesh
}

/// The inside of the tube along `path`.
pub fn bore(path: &[Vec3]) -> MeshData {
    skin(path, (0.0, TAU), ROUND, |_, _| BORE)
}

/// What runs down it, a thin sheet along its foot with an edge that wanders.
pub fn water(path: &[Vec3]) -> MeshData {
    const HALF: f32 = 0.42;
    skin(path, (-HALF, HALF), 10, |a, far| {
        // It lies in the round, so that it is deepest in the middle.
        let edge = HALF - 0.05 * (1.0 + (far * 5.1).sin());
        let deep = 0.010 * (1.0 - (a / edge).powi(2)).max(-0.3);
        BORE - deep
    })
}

/// The rubber in its seams.
pub fn seams(path: &[Vec3]) -> Parts {
    let mut rubber = Parts::new();
    let knots = knots(path);
    let long = knots.last().map_or(0.0, |knot| knot.3);
    let mut next = SECTION * 0.55;
    while next < long {
        let i = knots.partition_point(|knot| knot.3 < next).max(1);
        let (a, b) = (knots[i - 1], knots[i]);
        let f = (next - a.3) / (b.3 - a.3).max(1e-4);
        let at = a.0.lerp(b.0, f);
        let ahead = (b.0 - a.0).normalize_or(Vec3::Z);
        let turn = Quat::from_rotation_arc(Vec3::Y, ahead);
        // A flat bead that stands a little into the bore.
        rubber.turned(
            &[
                (BORE + 0.002, -0.016),
                (BORE - 0.009, -0.011),
                (BORE - 0.012, 0.0),
                (BORE - 0.009, 0.011),
                (BORE + 0.002, 0.016),
            ],
            u32::from(ROUND),
            at,
            turn,
        );
        next += SECTION;
    }
    rubber
}

/// Inner radius of the lining the ride brings along, which hides the tube behind it.
const LINED: f32 = BORE - 0.055;

/// The dark in it, which thickens until nothing is to be seen: a skin before that lining, closed at
/// the end.
fn gloom(path: &[Vec3]) -> MeshData {
    let long: f32 = path.windows(2).map(|p| p[0].distance(p[1])).sum();
    let mut dark = skin(path, (0.0, TAU), ROUND, |_, _| LINED - 0.03);
    let end = path[path.len() - 1];
    let first = (dark.vertices.len() - usize::from(ROUND) - 1) as u16;
    let middle = dark.vertices.len() as u16;
    (dark.vertices).push(Vertex::new(end.to_array(), [-1.0, 0.0, 0.0], [0.0, long]));
    for i in 0..ROUND {
        dark.indices.extend([first + i, middle, first + i + 1]);
    }
    for v in &mut dark.vertices {
        v.uv = [v.uv[0], (v.uv[1] / long).min(0.998)];
    }
    dark
}

/// The dark in both, and where each begins.
pub struct Gloom([(NodeId, Vec3); 2]);

impl Gloom {
    /// Hangs it, once the light is baked.
    pub fn new(scene: &mut Scene, paints: &Paints) -> Self {
        // The way in is laid out the way one comes.
        let back: Vec<Vec3> = way_in().into_iter().rev().collect();
        Self([way_out(), back].map(|path| {
            let mesh = Mesh::new(Geometry::custom(gloom(&path)), paints.gloom)
                .with_name("gloom")
                .with_cast_shadow(false);
            (scene.add(mesh), path[0])
        }))
    }

    /// What the ride must leave where it is, with its place.
    pub fn screens(&self) -> impl Iterator<Item = (NodeId, Vec3)> {
        self.0.iter().map(|(node, _)| (*node, Vec3::ZERO))
    }

    /// Eyes get used to the dark: it lifts for a `player` who comes near.
    pub fn draw(&self, scene: &mut Scene, player: Option<Vec3>) {
        for (node, mouth) in self.0 {
            let far = player.map_or(9.0, |feet| (feet - mouth).with_y(0.0).length());
            let k = ((far - 0.7) / 1.5).clamp(0.0, 1.0);
            if let Some(paint) = scene.material_mut(node) {
                paint.opacity = k * k * (3.0 - 2.0 * k);
            }
        }
    }
}

/// Puts both into the scene, and the ring round the one that is there from the start.
pub fn raise(scene: &mut Scene, paints: &Paints) {
    let (going, coming) = (way_out(), way_in());
    let rubber = paints.stuff.matt(0x24221f).with_double_sided(true);
    let here = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    for seen in [&going, &coming] {
        scene.add(Mesh::new(Geometry::custom(bore(seen)), paints.tube).with_name("bore"));
        seams(seen).spawn(scene, rubber, "bore-seams", here);
        let wet = Mesh::new(Geometry::custom(water(seen)), paints.wet)
            .with_name("bore-water")
            .with_cast_shadow(false);
        scene.add(wet);
    }
    rim(Vec3::NEG_Z).spawn(
        scene,
        paints.stuff.paint(0xe0a81c).with_double_sided(true),
        "bore-rim",
        Pose3::new(LIP, Quat::IDENTITY),
    );
}

/// The ring round an opening in a wall at `at`, seen from where `out` points, with its bolts.
pub fn rim(out: Vec3) -> Parts {
    let mut ring = Parts::new();
    let turn = Quat::from_rotation_arc(Vec3::Y, out);
    ring.turned(
        &[
            (BORE + 0.105, 0.0),
            (BORE + 0.100, 0.012),
            (BORE + 0.030, 0.016),
            (BORE + 0.018, 0.036),
            (BORE + 0.004, 0.040),
            (BORE - 0.006, 0.030),
            (BORE - 0.004, -0.030),
            // A sleeve back over the start of the tube, which lies a little behind the wall.
            (BORE + 0.006, -BEHIND - 0.05),
        ],
        u32::from(ROUND),
        Vec3::ZERO,
        turn,
    );
    for k in 0..16 {
        let a = (k as f32 + 0.5) / 16.0 * TAU;
        let at = turn * Vec3::new(a.sin() * (BORE + 0.066), 0.014, a.cos() * (BORE + 0.066));
        ring.rod(at, at + out * 0.008, 0.011, 6);
        ring.rod(at + out * 0.008, at + out * 0.012, 0.0075, 6);
    }
    ring
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_out_falls_out_of_sight() {
        let path = way_out();
        // Level at first, or the foot of the lining stands out into the room.
        assert!(path[0].distance(MOUTH) < 0.07 && path[1].y == MOUTH.y);
        let end = path[path.len() - 1];
        assert!(end.y < -1.0, "it ends at {end}");
        // From where one stands before it, the dark end hides behind the bend.
        for eye in [Vec3::new(-1.5, 1.65, 2.3), Vec3::new(1.2, 1.65, 1.4)] {
            let way = (end - eye).normalize();
            let lip = eye + way * ((MOUTH.x - eye.x) / way.x);
            assert!(lip.distance(MOUTH) > BORE, "one sees its end from {eye}");
        }
    }

    #[test]
    fn a_tube_is_seen_from_inside() {
        let mesh = bore(&way_out());
        let at = |i: u16| Vec3::from(mesh.vertices[usize::from(i)].pos);
        for [i, j, k] in mesh.indices.as_chunks::<3>().0 {
            let (a, b, c) = (at(*i), at(*j), at(*k));
            let normal = Vec3::from(mesh.vertices[usize::from(*i)].normal);
            let face = (b - a).cross(c - a);
            assert!(face.length() < 1e-7 || face.dot(normal) > 0.0);
        }
    }
}
