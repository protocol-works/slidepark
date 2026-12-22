//! Takes triangles out of a mesh that nobody would miss from where the player gets to: corners are
//! drawn together as long as the surface stays within an error the size of a pixel. What is left are
//! corners the mesh had before, so that its textures and its baked light stay where they were.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use relic::prelude::*;

/// How far the normal at a corner may lean from the triangle it belongs to: more would show as a
/// shade across a flat face, unless it was there before.
const LEAN: f32 = 0.86;
/// How closely the shading of a point has to stay what it was, as the cosine between the normals.
const SHADE: f32 = 0.98;
/// The same for what is only drawn from afar.
const SHADE_AFAR: f32 = 0.7;
/// How far a triangle may turn when one of its corners moves.
const TURN: f32 = 0.5;
/// What is no longer than so many times the error is a dot that shows no shading.
const DOT: f32 = 5.0;
/// How far a texture may slip over the surface, in metres, for each metre of the error.
const SLIP: f32 = 4.0;
/// How much more it costs to move the open edge of a surface than the surface itself.
const RIM: f64 = 12.0;
/// How closely two triangles at an edge have to point the same way to be a fold, as a cosine.
const FOLD: f32 = 0.7;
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

/// What a surface has at one point.
struct Look {
    uv: Vec2,
    light: Vec2,
    /// Of any length.
    normal: Vec3,
}

/// A triangle as it would be after a move.
struct Moved {
    /// The corner that would move.
    was: u32,
    corners: [u32; 3],
    points: [Vec3; 3],
    area: f32,
}

impl Moved {
    /// How well `p` is inside: how much there is of the corner it is farthest from, below nothing if
    /// it is outside.
    fn holds(&self, p: Vec3) -> f32 {
        within(self.points, p)
            .into_iter()
            .fold(f32::INFINITY, f32::min)
    }
}

/// `mesh` with the triangles it does not need to stay close to what it was: within what `error` allows
/// at each point, in the units it is modelled in. `None` if that would hardly make it lighter.
pub(super) fn thin(mesh: &MeshData, error: impl Fn(Vec3) -> f32) -> Option<MeshData> {
    thinned(mesh, error, SHADE)
}

/// [`thin`] for a shape that takes over at a distance, where nobody sees how a fold is shaded.
pub(super) fn thin_afar(mesh: &MeshData, error: f32) -> Option<MeshData> {
    thinned(mesh, |_| error, SHADE_AFAR)
}

fn thinned(mesh: &MeshData, error: impl Fn(Vec3) -> f32, shade: f32) -> Option<MeshData> {
    if mesh.indices.len() < 3 * 24 {
        return None;
    }
    let mut work = Work::new(mesh, error, shade);
    work.run();
    let kept = work.live.iter().filter(|live| **live).count();
    (kept * 10 < mesh.triangle_count() * 9).then(|| work.finish())
}

struct Work<'a> {
    mesh: &'a MeshData,
    /// How closely the shading has to stay what it was.
    shade: f32,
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
    fn new(mesh: &'a MeshData, error: impl Fn(Vec3) -> f32, shade: f32) -> Self {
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
        let triangles: Vec<[u32; 3]> = (mesh.indices.as_chunks::<3>().0.iter())
            .map(|t| [u32::from(t[0]), u32::from(t[1]), u32::from(t[2])])
            .collect();
        let count = at.len();
        let mut work = Self {
            mesh,
            shade,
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
        let mut edges: HashMap<(u32, u32), (u32, [u32; 2])> = HashMap::new();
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
                let (count, sides) = edges
                    .entry((p.min(next), p.max(next)))
                    .or_insert((0, [index as u32; 2]));
                *count += 1;
                sides[1] = index as u32;
            }
        }
        // An open edge has nothing beside it that would hold it in place, nor has one where cloth is
        // folded flat upon itself.
        for ((a, b), (count, sides)) in &edges {
            let (from, to) = (work.at[*a as usize], work.at[*b as usize]);
            let along = (to - from).normalize_or_zero();
            let [one, other] = sides.map(|index| {
                let middle: Vec3 = work.places(index).map(|p| work.at[p as usize]).iter().sum();
                (middle / 3.0 - from)
                    .reject_from_normalized(along)
                    .normalize_or_zero()
            });
            if *count != 1 && one.dot(other) < FOLD {
                continue;
            }
            let (normal, _) = facing(work.places(sides[0]).map(|p| work.at[p as usize]));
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
        let (mut swaps, mut moved) = (Vec::new(), Vec::new());
        while let Some(step) = heap.pop() {
            let (from, to) = (step.from as usize, step.to as usize);
            if self.gone[from]
                || self.gone[to]
                || self.changes[from] + self.changes[to] != step.seen
            {
                continue;
            }
            let Some(slipped) = self.may(step, &mut swaps, &mut moved) else {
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
    fn may(&self, step: Move, swaps: &mut Vec<(u32, u32)>, moved: &mut Vec<Moved>) -> Option<f32> {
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
        moved.clear();
        for triangle in around {
            let corners = self.triangles[*triangle as usize];
            let places = self.places(*triangle);
            if places.contains(&step.to) {
                continue;
            }
            let Some(k) = places.iter().position(|p| *p == step.from) else {
                continue;
            };
            let (_, new) = swaps.iter().find(|(old, _)| *old == corners[k])?;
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
            let leant = (corners.iter())
                .map(|v| self.normal(*v).dot(before).abs())
                .fold(1.0, f32::min);
            if self.normal(*new).dot(after).abs() < leant.min(LEAN) {
                return None;
            }
            let mut after = corners;
            after[k] = *new;
            moved.push(Moved {
                was: corners[k],
                corners: after,
                points,
                area,
            });
        }
        // Where the old corner was, the texture must be the one it had, and in the middle of every
        // triangle: along an edge it may fit although it is askew inside.
        let was = self.at[step.from as usize];
        let corner = (moved.iter())
            .max_by(|a, b| a.holds(was).total_cmp(&b.holds(was)))
            .map_or(0.0, |triangle| {
                self.slip(triangle, was, &self.look([triangle.was; 3]))
            });
        let middles = around.iter().filter_map(|triangle| {
            let corners = self.triangles[*triangle as usize];
            let places = self.places(*triangle);
            let own = corners[places.iter().position(|p| *p == step.from)?];
            let middle = places.map(|p| self.at[p as usize]).iter().sum::<Vec3>() / 3.0;
            let over = (moved.iter().filter(|triangle| triangle.was == own))
                .max_by(|a, b| a.holds(middle).total_cmp(&b.holds(middle)))
                .filter(|triangle| triangle.holds(middle) > -0.01)?;
            Some(self.slip(over, middle, &self.look(corners)))
        });
        let slips = middles.fold(corner, f32::max);
        let before = self.slipped[step.from as usize].max(self.slipped[step.to as usize]);
        let slipped = before + slips;
        (slipped <= SLIP * self.allowed(step.from, step.to)).then_some(slipped)
    }

    /// What the middle of three `corners` has: the texture, the baked light and the way it faces.
    fn look(&self, corners: [u32; 3]) -> Look {
        let middle = |uvs: [Vec2; 3]| (uvs[0] + uvs[1] + uvs[2]) / 3.0;
        Look {
            uv: middle(corners.map(|v| self.uv(v))),
            light: middle(corners.map(|v| self.light(v))),
            normal: corners.map(|v| self.normal(v)).iter().sum(),
        }
    }

    fn normal(&self, corner: u32) -> Vec3 {
        Vec3::from_array(self.mesh.vertices[corner as usize].normal)
    }

    fn uv(&self, corner: u32) -> Vec2 {
        Vec2::from_array(self.mesh.vertices[corner as usize].uv)
    }

    fn light(&self, corner: u32) -> Vec2 {
        let light = self.mesh.lightmap_uvs.get(corner as usize);
        light.map_or(Vec2::ZERO, |uv| Vec2::from_array(*uv))
    }

    /// How far the textures slip, in metres, at `p` on `triangle`, where `want` was before: too far
    /// for anything if it would be shaded differently.
    fn slip(&self, triangle: &Moved, p: Vec3, want: &Look) -> f32 {
        let inside = within(triangle.points, p);
        let [a, b, c] = triangle.corners.map(|v| self.normal(v));
        let normal = a * inside[0] + b * inside[1] + c * inside[2];
        if normal
            .normalize_or_zero()
            .dot(want.normal.normalize_or_zero())
            < self.shade
        {
            return f32::INFINITY;
        }
        let off = |[a, b, c]: [Vec2; 3], want: Vec2| {
            let dense = ((b - a).perp_dot(c - a).abs() * 0.5 / triangle.area).sqrt();
            let now = a * inside[0] + b * inside[1] + c * inside[2];
            if dense < 1e-6 {
                0.0
            } else {
                now.distance(want) / dense
            }
        };
        let own = off(triangle.corners.map(|v| self.uv(v)), want.uv);
        own.max(off(triangle.corners.map(|v| self.light(v)), want.light))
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
mod tests;
