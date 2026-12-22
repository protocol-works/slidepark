//! Takes triangles out of a mesh that nobody would miss from where the player gets to: corners are
//! drawn together as long as the surface stays within an error the size of a pixel. What is left are
//! corners the mesh had before, so that its textures and its baked light stay where they were.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use relic::prelude::*;

/// How far the normal at a corner may lean from the triangle it belongs to: more would show as a
/// shade across a flat face, unless it was there before.
const LEAN: f32 = 0.86;
/// How far a triangle may turn when one of its corners moves.
const TURN: f32 = 0.5;
/// What is no longer than so many times the error is a dot that shows no shading.
const DOT: f32 = 5.0;
/// How far a texture may slip over the surface, in metres, for each metre of the error.
const SLIP: f32 = 4.0;
/// How much more it costs to move the open edge of a surface than the surface itself.
const RIM: f64 = 12.0;
/// Corners closer together than this are one, whatever they carry.
const SAME: f32 = 1e-5;

/// The sum of the squared distances to some planes, and how many there are, by area.
#[derive(Clone, Copy, Debug, Default)]
struct Quadric {
    a: [f64; 10],
    weight: f64,
}

impl Quadric {
    fn plane(normal: Vec3, at: Vec3, weight: f64) -> Self {
        let [x, y, z] = normal.to_array().map(f64::from);
        let d = -f64::from(normal.dot(at));
        Self {
            a: [
                x * x,
                x * y,
                x * z,
                x * d,
                y * y,
                y * z,
                y * d,
                z * z,
                z * d,
                d * d,
            ]
            .map(|term| term * weight),
            weight,
        }
    }

    fn add(&mut self, other: &Self) {
        for (a, b) in self.a.iter_mut().zip(other.a) {
            *a += b;
        }
        self.weight += other.weight;
    }

    /// How far `p` is from the planes, in metres.
    fn distance(&self, p: Vec3) -> f32 {
        let [x, y, z] = p.to_array().map(f64::from);
        let a = &self.a;
        let sum = a[0] * x * x
            + 2.0 * (a[1] * x * y + a[2] * x * z + a[3] * x)
            + a[4] * y * y
            + 2.0 * (a[5] * y * z + a[6] * y)
            + a[7] * z * z
            + 2.0 * a[8] * z
            + a[9];
        (sum.max(0.0) / self.weight.max(1e-18)).sqrt() as f32
    }
}

/// Drawing the place `from` together with the place `to`. It costs what it is off by, as a part of what
/// is allowed there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Move {
    cost: f32,
    from: u32,
    to: u32,
    /// How often either had changed when this was weighed.
    seen: u32,
}

impl Eq for Move {}

impl Ord for Move {
    /// The cheapest is the greatest.
    fn cmp(&self, other: &Self) -> Ordering {
        (other.cost.total_cmp(&self.cost))
            .then(other.from.cmp(&self.from))
            .then(other.to.cmp(&self.to))
            .then(other.seen.cmp(&self.seen))
    }
}

impl PartialOrd for Move {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// `mesh` with the triangles it does not need to stay close to what it was: within what `error` allows
/// at each point, in the units it is modelled in. `None` if that would hardly make it lighter.
pub(super) fn thin(mesh: &MeshData, error: impl Fn(Vec3) -> f32) -> Option<MeshData> {
    if mesh.indices.len() < 3 * 24 {
        return None;
    }
    let mut work = Work::new(mesh, error);
    work.run();
    let kept = work.live.iter().filter(|live| **live).count();
    (kept * 10 < mesh.triangle_count() * 9).then(|| work.finish())
}

struct Work<'a> {
    mesh: &'a MeshData,
    /// The place of each corner, and where the places are.
    place: Vec<u32>,
    at: Vec<Vec3>,
    /// By how much the surface may be off at each place.
    error: Vec<f32>,
    /// How far the textures have slipped around each place so far, in metres.
    slipped: Vec<f32>,
    triangles: Vec<[u32; 3]>,
    live: Vec<bool>,
    /// The triangles around each place.
    around: Vec<Vec<u32>>,
    quadrics: Vec<Quadric>,
    changes: Vec<u32>,
    gone: Vec<bool>,
}

impl<'a> Work<'a> {
    fn new(mesh: &'a MeshData, error: impl Fn(Vec3) -> f32) -> Self {
        let mut places: HashMap<[i64; 3], u32> = HashMap::with_capacity(mesh.vertices.len());
        let mut at = Vec::new();
        let place: Vec<u32> = (mesh.vertices.iter())
            .map(|vertex| {
                let key = vertex
                    .pos
                    .map(|c| (f64::from(c) / f64::from(SAME)).round() as i64);
                *places.entry(key).or_insert_with(|| {
                    at.push(Vec3::from_array(vertex.pos));
                    at.len() as u32 - 1
                })
            })
            .collect();
        let triangles: Vec<[u32; 3]> = (mesh.indices.chunks_exact(3))
            .map(|t| [u32::from(t[0]), u32::from(t[1]), u32::from(t[2])])
            .collect();
        let count = at.len();
        let mut work = Self {
            mesh,
            place,
            error: at.iter().map(|p| error(*p).max(1e-9)).collect(),
            at,
            live: vec![true; triangles.len()],
            triangles,
            slipped: vec![0.0; count],
            around: vec![Vec::new(); count],
            quadrics: vec![Quadric::default(); count],
            changes: vec![0; count],
            gone: vec![false; count],
        };
        let mut edges: HashMap<(u32, u32), (u32, u32)> = HashMap::new();
        for index in 0..work.triangles.len() {
            let places = work.places(index as u32);
            let (normal, area) = facing(places.map(|p| work.at[p as usize]));
            // Also one with a corner that is nowhere: a graphics card would not draw it either.
            if !area.is_finite() || area <= 0.0 {
                work.live[index] = false;
                continue;
            }
            let plane = Quadric::plane(normal, work.at[places[0] as usize], f64::from(area));
            for (k, p) in places.into_iter().enumerate() {
                work.around[p as usize].push(index as u32);
                work.quadrics[p as usize].add(&plane);
                let next = places[(k + 1) % 3];
                let edge = edges.entry((p.min(next), p.max(next))).or_insert((0, 0));
                *edge = (edge.0 + 1, index as u32);
            }
        }
        // An open edge has nothing beside it that would hold it in place.
        for ((a, b), (count, index)) in &edges {
            if *count != 1 {
                continue;
            }
            let (from, to) = (work.at[*a as usize], work.at[*b as usize]);
            let (normal, _) = facing(work.places(*index).map(|p| work.at[p as usize]));
            let side = (to - from).cross(normal).normalize_or_zero();
            let weight = f64::from((to - from).length_squared()) * RIM;
            let plane = Quadric::plane(side, from, weight);
            for p in [a, b] {
                work.quadrics[*p as usize].add(&plane);
            }
        }
        work
    }

    fn places(&self, triangle: u32) -> [u32; 3] {
        self.triangles[triangle as usize].map(|v| self.place[v as usize])
    }

    fn weigh(&self, from: u32, to: u32) -> Move {
        let mut both = self.quadrics[from as usize];
        both.add(&self.quadrics[to as usize]);
        Move {
            cost: both.distance(self.at[to as usize]) / self.allowed(from, to),
            from,
            to,
            seen: self.changes[from as usize] + self.changes[to as usize],
        }
    }

    fn allowed(&self, a: u32, b: u32) -> f32 {
        self.error[a as usize].min(self.error[b as usize])
    }

    /// Every place next to `p`.
    fn beside(&self, p: u32, into: &mut Vec<u32>) {
        into.clear();
        for triangle in &self.around[p as usize] {
            into.extend(self.places(*triangle).into_iter().filter(|q| *q != p));
        }
        into.sort_unstable();
        into.dedup();
    }

    fn run(&mut self) {
        let mut heap = BinaryHeap::new();
        let mut near = Vec::new();
        for p in 0..self.at.len() as u32 {
            self.beside(p, &mut near);
            heap.extend(
                (near.iter())
                    .map(|q| self.weigh(p, *q))
                    .filter(|m| m.cost <= 1.0),
            );
        }
        let mut swaps = Vec::new();
        while let Some(step) = heap.pop() {
            let (from, to) = (step.from as usize, step.to as usize);
            if self.gone[from]
                || self.gone[to]
                || self.changes[from] + self.changes[to] != step.seen
            {
                continue;
            }
            let Some(slipped) = self.may(step, &mut swaps) else {
                continue;
            };
            self.slipped[to] = slipped;
            self.join(step, &swaps);
            self.beside(step.to, &mut near);
            for q in &near {
                for next in [self.weigh(step.to, *q), self.weigh(*q, step.to)] {
                    if next.cost <= 1.0 {
                        heap.push(next);
                    }
                }
            }
        }
    }

    /// How far the textures have slipped after the move, if it leaves a surface that looks the same.
    /// Fills `swaps` with which corner of the one place becomes which of the other.
    fn may(&self, step: Move, swaps: &mut Vec<(u32, u32)>) -> Option<f32> {
        let around = &self.around[step.from as usize];
        swaps.clear();
        // The last of something small must not go: many blades of grass are a meadow.
        let only =
            |triangles: &[u32], p: u32| triangles.iter().all(|t| self.places(*t).contains(&p));
        if only(around, step.to) && only(&self.around[step.to as usize], step.from) {
            return None;
        }
        // Corners belong together that are on one triangle: a face keeps its own texture and shade.
        for triangle in around {
            let corners = self.triangles[*triangle as usize];
            let old = corners
                .iter()
                .find(|v| self.place[**v as usize] == step.from);
            let new = corners.iter().find(|v| self.place[**v as usize] == step.to);
            if let (Some(old), Some(new)) = (old, new)
                && !swaps.iter().any(|(known, _)| known == old)
            {
                swaps.push((*old, *new));
            }
        }
        let dot = DOT * self.allowed(step.from, step.to);
        let mut best = (f32::NEG_INFINITY, 0.0);
        let was = self.at[step.from as usize];
        for triangle in around {
            let corners = self.triangles[*triangle as usize];
            let places = self.places(*triangle);
            if places.contains(&step.to) {
                continue;
            }
            let Some(k) = places.iter().position(|p| *p == step.from) else {
                continue;
            };
            let Some((_, new)) = swaps.iter().find(|(old, _)| *old == corners[k]) else {
                return None;
            };
            let old_points = places.map(|p| self.at[p as usize]);
            let mut points = old_points;
            points[k] = self.at[step.to as usize];
            let ((before, _), (after, area)) = (facing(old_points), facing(points));
            if area <= 1e-12 {
                return None;
            }
            let long = |[a, b, c]: [Vec3; 3]| {
                (a.distance_squared(b)).max(b.distance_squared(c).max(c.distance_squared(a)))
            };
            // What is a few pixels large may be shaded as it likes, as long as it is there.
            if long(old_points).max(long(points)) < dot * dot {
                continue;
            }
            if before.dot(after) < TURN {
                return None;
            }
            let normal = |v: u32| Vec3::from_array(self.mesh.vertices[v as usize].normal);
            let leant = (corners.iter())
                .map(|v| normal(*v).dot(before).abs())
                .fold(1.0, f32::min);
            if normal(*new).dot(after).abs() < leant.min(LEAN) {
                return None;
            }
            let mut moved = corners;
            moved[k] = *new;
            // Where the old corner was, the texture must be the one it had.
            let inside = within(points, was);
            let worst = inside.into_iter().fold(f32::INFINITY, f32::min);
            if worst > best.0 {
                best = (worst, self.slip(moved, inside, corners[k], area));
            }
        }
        let before = self.slipped[step.from as usize].max(self.slipped[step.to as usize]);
        let slipped = before + best.1;
        (slipped <= SLIP * self.allowed(step.from, step.to)).then_some(slipped)
    }

    /// How far the textures slip, in metres, at the point `inside` the triangle `corners`, where the
    /// corner `old` was.
    fn slip(&self, corners: [u32; 3], inside: [f32; 3], old: u32, area: f32) -> f32 {
        let light = &self.mesh.lightmap_uvs;
        let sets: [&dyn Fn(u32) -> Vec2; 2] = [
            &|v| Vec2::from_array(self.mesh.vertices[v as usize].uv),
            &|v| {
                light
                    .get(v as usize)
                    .map_or(Vec2::ZERO, |uv| Vec2::from_array(*uv))
            },
        ];
        (sets.iter())
            .map(|uv| {
                let [a, b, c] = corners.map(uv);
                let dense = ((b - a).perp_dot(c - a).abs() * 0.5 / area).sqrt();
                if dense < 1e-6 {
                    return 0.0;
                }
                let now = a * inside[0] + b * inside[1] + c * inside[2];
                now.distance(uv(old)) / dense
            })
            .fold(0.0, f32::max)
    }

    fn join(&mut self, step: Move, swaps: &[(u32, u32)]) {
        let (from, to) = (step.from as usize, step.to as usize);
        for triangle in std::mem::take(&mut self.around[from]) {
            let places = self.places(triangle);
            let corners = &mut self.triangles[triangle as usize];
            if places.contains(&step.to) {
                self.live[triangle as usize] = false;
                for p in places {
                    self.around[p as usize].retain(|t| *t != triangle);
                }
                continue;
            }
            for corner in corners.iter_mut() {
                if let Some((_, new)) = swaps.iter().find(|(old, _)| old == corner) {
                    *corner = *new;
                }
            }
            self.around[to].push(triangle);
        }
        let moved = self.quadrics[from];
        self.quadrics[to].add(&moved);
        self.gone[from] = true;
        self.changes[to] += 1;
    }

    /// The mesh that is left, with only the corners it needs.
    fn finish(self) -> MeshData {
        let mut new = vec![u16::MAX; self.mesh.vertices.len()];
        let (mut vertices, mut light, mut indices) = (Vec::new(), Vec::new(), Vec::new());
        for (corners, _) in self
            .triangles
            .iter()
            .zip(&self.live)
            .filter(|(_, live)| **live)
        {
            for corner in corners {
                let at = *corner as usize;
                if new[at] == u16::MAX {
                    new[at] = vertices.len() as u16;
                    vertices.push(self.mesh.vertices[at]);
                    light.extend(self.mesh.lightmap_uvs.get(at));
                }
                indices.push(new[at]);
            }
        }
        MeshData::new(vertices, indices).with_lightmap_uvs(light)
    }
}

/// Which way a triangle faces, and its area.
fn facing([a, b, c]: [Vec3; 3]) -> (Vec3, f32) {
    let cross = (b - a).cross(c - a);
    (cross.normalize_or_zero(), cross.length() * 0.5)
}

/// How much of each corner of a triangle there is at `p`, over or under it.
fn within([a, b, c]: [Vec3; 3], p: Vec3) -> [f32; 3] {
    let normal = (b - a).cross(c - a);
    let whole = normal.length_squared().max(1e-20);
    let v = (c - a).cross(p - a).dot(normal) / -whole;
    let w = (b - a).cross(p - a).dot(normal) / whole;
    [1.0 - v - w, v, w]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sheet of `n` by `n` fields, a metre wide, bent by `rise`.
    fn sheet(n: u32, rise: impl Fn(f32, f32) -> f32) -> MeshData {
        let mut vertices = Vec::new();
        for j in 0..=n {
            for i in 0..=n {
                let (x, z) = (i as f32 / n as f32, j as f32 / n as f32);
                vertices.push(Vertex::new([x, rise(x, z), z], [0.0, 1.0, 0.0], [x, z]));
            }
        }
        let mut indices = Vec::new();
        for j in 0..n {
            for i in 0..n {
                let a = j * (n + 1) + i;
                let quad = [a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2];
                indices.extend(quad.map(|v| v as u16));
            }
        }
        let light = vertices.iter().map(|v| v.uv.map(|c| c * 0.5)).collect();
        MeshData::new(vertices, indices).with_lightmap_uvs(light)
    }

    fn area(mesh: &MeshData) -> f32 {
        let at = |i: u16| Vec3::from_array(mesh.vertices[usize::from(i)].pos);
        (mesh.indices.chunks_exact(3))
            .map(|t| facing([at(t[0]), at(t[1]), at(t[2])]).1)
            .sum()
    }

    #[test]
    fn a_flat_sheet_needs_two_triangles_and_keeps_its_edges_and_textures() {
        let thin = thin(&sheet(20, |_, _| 0.0), |_| 0.001).expect("lighter");
        assert!(thin.triangle_count() <= 6, "{}", thin.triangle_count());
        assert!((area(&thin) - 1.0).abs() < 1e-4);
        for (vertex, light) in thin.vertices.iter().zip(&thin.lightmap_uvs) {
            assert_eq!(vertex.uv, [vertex.pos[0], vertex.pos[2]]);
            assert_eq!(*light, vertex.uv.map(|c| c * 0.5));
        }
    }

    #[test]
    fn a_ball_stays_round_to_within_the_error() {
        let ball = MeshData::unit_sphere(48, 64);
        for error in [0.02, 0.004] {
            let thin = thin(&ball, |_| error).expect("lighter");
            assert!(thin.triangle_count() < ball.triangle_count() / 2);
            let at = |i: u16| Vec3::from_array(thin.vertices[usize::from(i)].pos);
            for t in thin.indices.chunks_exact(3) {
                let middle = (at(t[0]) + at(t[1]) + at(t[2])) / 3.0;
                assert!(middle.length() > 1.0 - 4.0 * error, "{}", middle.length());
            }
        }
    }

    #[test]
    fn a_hill_is_kept() {
        let hill = |x: f32, z: f32| 0.3 * (-((x - 0.5).powi(2) + (z - 0.5).powi(2)) * 40.0).exp();
        let thin = thin(&sheet(40, hill), |_| 0.004).expect("lighter");
        let top = thin.vertices.iter().map(|v| v.pos[1]).fold(0.0, f32::max);
        assert!(top > 0.29, "{top}");
    }

    #[test]
    fn what_is_far_away_is_coarser_than_what_is_near() {
        let waves = |x: f32, z: f32| 0.01 * ((x * 40.0).sin() + (z * 40.0).cos());
        let thin = thin(&sheet(60, waves), |p| 0.0002 + 0.01 * p.x).expect("lighter");
        let near = thin.vertices.iter().filter(|v| v.pos[0] < 0.5).count();
        assert!(
            near * 2 > thin.vertices.len() * 3 / 2,
            "{near} of {}",
            thin.vertices.len()
        );
    }

    #[test]
    fn corners_with_two_faces_keep_both() {
        // Two sheets that meet at an edge, each with its own corners there.
        let mut mesh = sheet(10, |_, _| 0.0);
        let first = mesh.vertices.len() as u16;
        let wall: Vec<_> = (mesh.vertices.iter())
            .map(|v| Vertex::new([v.pos[0], v.pos[2], 0.0], [0.0, 0.0, 1.0], v.uv))
            .collect();
        let more: Vec<u16> = mesh.indices.iter().map(|i| i + first).collect();
        let light = mesh.lightmap_uvs.clone();
        mesh.vertices.extend(wall);
        mesh.indices.extend(more);
        mesh.lightmap_uvs.extend(light);
        let thin = thin(&mesh, |_| 0.001).expect("lighter");
        assert!(thin.triangle_count() <= 12, "{}", thin.triangle_count());
        assert!((area(&thin) - 2.0).abs() < 1e-3);
        let at = |i: u16| thin.vertices[usize::from(i)];
        for t in thin.indices.chunks_exact(3) {
            let (normal, _) = facing([t[0], t[1], t[2]].map(|i| Vec3::from_array(at(i).pos)));
            for i in t {
                assert!(Vec3::from_array(at(*i).normal).dot(normal).abs() > 0.99);
            }
        }
    }

    #[test]
    fn nothing_small_is_gone_for_good() {
        // Twenty blades of grass, each two triangles on a stalk of two more.
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        for blade in 0..20 {
            let base = mesh.vertices.len() as u16;
            for k in 0..6_u16 {
                let (x, y) = (
                    blade as f32 + f32::from(k % 2) * 0.01,
                    f32::from(k / 2) * 0.1,
                );
                mesh.vertices
                    .push(Vertex::new([x, y, 0.0], [0.0, 0.0, 1.0], [x, y]));
            }
            mesh.indices
                .extend([0, 1, 2, 2, 1, 3, 2, 3, 4, 4, 3, 5].map(|i| base + i));
        }
        let thin = thin(&mesh, |_| 0.5).expect("a lighter mesh");
        for blade in 0..20 {
            let there = |v: &Vertex| (v.pos[0] - blade as f32).abs() < 0.1;
            assert!(thin.vertices.iter().any(there), "blade {blade} is gone");
        }
    }

    #[test]
    fn a_corner_that_is_nowhere_takes_nothing_else_with_it() {
        let mut mesh = sheet(16, |x, _| 0.2 * (x * 5.0).sin());
        mesh.vertices[0].pos[1] = f32::NAN;
        let thin = thin(&mesh, |_| 0.002).expect("a lighter mesh");
        let area = |mesh: &MeshData| -> f32 {
            (mesh.indices.chunks_exact(3))
                .map(|t| facing([0, 1, 2].map(|k| Vec3::from(mesh.vertices[t[k] as usize].pos))).1)
                .filter(|area| area.is_finite())
                .sum()
        };
        assert!((area(&thin) - area(&mesh)).abs() < 0.02);
    }

    #[test]
    fn what_is_light_already_is_left_alone() {
        assert!(thin(&sheet(2, |_, _| 0.0), |_| 0.01).is_none());
        assert!(
            thin(
                &sheet(20, |x, z| 0.2 * (x * 9.0).sin() * (z * 7.0).cos()),
                |_| 1e-6
            )
            .is_none()
        );
    }
}
