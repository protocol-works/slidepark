//! Trees and shrubs built the way they grow: a trunk, limbs that fork and fork again, and at
//! the end of every twig a few cards of leaves from the atlas, turned along the twig. Each
//! species has its own habit: the oak's heavy spreading limbs, the birch's leader and weeping
//! twigs, the Scots pine's bare pole under a flat head, the thorn's tangle.
//!
//! A tree is built at one of three levels of detail from the same skeleton, so a tree seen far
//! off has the silhouette it will have close to.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::hash1;
use super::habit::{Habit, habit};
use super::veg::{Atlas, card, card_shaded, empty};

/// A species.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Oak,
    Birch,
    Pine,
    Thorn,
}

impl Kind {
    pub(super) const ALL: [Kind; 4] = [Kind::Oak, Kind::Birch, Kind::Pine, Kind::Thorn];

    /// Row of the leaf atlas, and column of the bark atlas.
    pub(super) fn row(self) -> u32 {
        self as u32
    }

    /// Height range of a grown tree in metres.
    pub(super) fn height(self) -> (f32, f32) {
        match self {
            Kind::Oak => (11.0, 17.0),
            Kind::Birch => (9.0, 15.0),
            Kind::Pine => (14.0, 23.0),
            Kind::Thorn => (4.0, 7.0),
        }
    }

    /// Radius of the crown as a fraction of the height.
    pub(super) fn spread(self) -> f32 {
        match self {
            Kind::Oak => 0.46,
            Kind::Birch => 0.26,
            Kind::Pine => 0.24,
            Kind::Thorn => 0.5,
        }
    }
}

/// How much of a tree is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Detail {
    /// Trunk, limbs and branches, a spray of leaves for every twig and sections of crown
    /// behind them: holds from a few metres away.
    Near,
    /// Trunk and limbs carrying overlapping sections of crown: for the middle distance.
    Mid,
    /// A few stems with sprays of leaves on them: a bush.
    Shrub,
}

/// How bark is mapped.
#[derive(Clone, Copy, Debug)]
pub(super) enum BarkUv {
    /// The bark atlas: three columns, repeating every two metres up the stem.
    Tiling,
    /// One cell of the leaf atlas, for a tree drawn with a single material.
    Cell([f32; 4]),
}

/// The meshes of a tree standing on the origin: its wood, the sections of crown that give
/// it mass (and cast its shadow), and the sprays of leaves at the ends of its twigs.
pub(super) struct Tree {
    pub wood: MeshData,
    pub boughs: MeshData,
    pub sprays: MeshData,
}

/// Where leaves go: the end of a twig, or a place along a branch.
struct Bud {
    at: Vec3,
    dir: Vec3,
    /// A whole bough rather than a spray.
    bough: bool,
}

struct Grower<'a> {
    kind: Kind,
    habit: Habit,
    detail: Detail,
    height: f32,
    seed: u32,
    draws: u32,
    bark: BarkUv,
    wood: &'a mut MeshData,
    buds: Vec<Bud>,
}

impl Grower<'_> {
    fn random(&mut self) -> f32 {
        self.draws += 1;
        hash1(self.draws, self.seed)
    }

    fn spread(&mut self) -> f32 {
        self.random() * 2.0 - 1.0
    }

    /// A unit vector at `angle` from `axis`, turned `around` it.
    fn fork(axis: Vec3, angle: f32, around: f32) -> Vec3 {
        let side = axis.cross(Vec3::Y).normalize_or(Vec3::X);
        let out = Quat::from_axis_angle(axis, around) * side;
        (axis * angle.cos() + out * angle.sin()).normalize()
    }

    /// Grows a branch of `length` from `start` along `dir`, and its children. Past the last
    /// level built in wood a branch is a twig: only the leaves on it are drawn.
    fn branch(&mut self, start: Vec3, dir: Vec3, length: f32, radius: f32, level: usize) {
        let wooden = match self.detail {
            Detail::Near => 2,
            Detail::Mid | Detail::Shrub => 1,
        };
        if level > wooden {
            // In the middle distance a twig is a section of crown round its middle.
            let mid = self.detail == Detail::Mid;
            self.buds.push(Bud {
                at: if mid {
                    start + dir * length * 0.6
                } else {
                    start
                },
                dir,
                bough: mid,
            });
            return;
        }
        let steps = match (self.detail, level) {
            (Detail::Near, 1) => 4,
            (Detail::Mid, _) => 2,
            _ => 3,
        };
        let mut path = Vec::with_capacity(steps + 1);
        let (mut at, mut heading) = (start, dir);
        path.push((at, radius));
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            let wander = Vec3::new(self.spread(), self.spread(), self.spread()) * self.habit.wobble;
            heading = (heading + wander + Vec3::Y * self.habit.lift).normalize_or(dir);
            at += heading * (length / steps as f32);
            path.push((at, radius * (1.0 - 0.7 * t)));
        }
        let sides = match (self.detail, level) {
            (Detail::Near, 1) => 5,
            _ => 3,
        };
        // In the middle distance a limb carries the crown itself, section over section, and ends
        // within the last of them.
        let along: &[f32] = match (self.detail, self.habit.leader) {
            (Detail::Mid, true) => &[0.6],
            (Detail::Mid, false) => &[0.45, 0.8],
            _ => &[],
        };
        let drawn = cut(&path, along.last().map_or(1.0, |last| last - 0.08));
        tube(self.wood, &drawn, sides, self.kind, self.bark, 0.0);
        match self.detail {
            Detail::Mid => {
                for t in along {
                    let jitter = Vec3::new(self.spread(), self.spread() * 0.6, self.spread());
                    self.buds.push(Bud {
                        at: start.lerp(at, *t) + jitter * length * 0.12,
                        dir: heading,
                        bough: true,
                    });
                }
            }
            // Close to, sections of crown hang behind the sprays and give the tree its mass.
            Detail::Near => {
                for k in 0..(3 - level) {
                    let jitter = Vec3::new(self.spread(), self.spread() * 0.6, self.spread());
                    self.buds.push(Bud {
                        at: path[(steps * (k + 1) / (3 - level)).max(1)].0 + jitter * length * 0.1,
                        dir: heading,
                        bough: true,
                    });
                }
            }
            // A bush is dense to the ground.
            Detail::Shrub => {
                for t in [0.4, 0.9] {
                    self.buds.push(Bud {
                        at: start.lerp(at, t),
                        dir: heading,
                        bough: true,
                    });
                }
            }
        }
        let kids = self.habit.kids[level - 1];
        let turn = self.random() * TAU;
        for kid in 0..kids {
            let t = 0.35 + 0.65 * (kid as f32 + 0.6 * self.random()) / kids as f32;
            let f = t * steps as f32;
            let i = (f as usize).min(steps - 1);
            let (a, b) = (path[i], path[i + 1]);
            let from = a.0.lerp(b.0, f - i as f32);
            let along = (b.0 - a.0).normalize_or(dir);
            let apical = kid + 1 == kids;
            let angle = if apical {
                0.25 * self.random()
            } else {
                0.6 + 0.5 * self.random()
            };
            let around = turn + kid as f32 * 2.4;
            let child = Self::fork(along, angle, around);
            let reach = length * (0.42 + 0.22 * self.random()) * (1.15 - 0.45 * t);
            self.branch(
                if apical { at } else { from },
                child,
                reach,
                a.1 * 0.62,
                level + 1,
            );
        }
    }

    /// The trunk, and the limbs off it.
    fn trunk(&mut self) {
        let h = self.height;
        let base = self.habit.crown_base * h * (0.85 + 0.3 * self.random());
        let girth = self.habit.girth * h;
        let top = if self.habit.leader { h * 0.97 } else { base };
        let steps = if self.habit.leader { 9 } else { 5 };
        let lean = Vec3::new(self.spread(), 0.0, self.spread()) * 0.05;
        let mut path = vec![(Vec3::new(0.0, -0.85, 0.0), girth * 1.7)];
        let mut at = Vec3::ZERO;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let y = top * t;
            let sway = lean * y + Vec3::new(self.spread(), 0.0, self.spread()) * girth * 0.5;
            at = Vec3::new(sway.x, y, sway.z);
            // Flared at the root, then a slow taper; a leader runs out to nothing.
            let flare = 1.0 + 0.7 * (1.0 - (y / (girth * 6.0)).min(1.0)).powi(2);
            let taper = if self.habit.leader {
                (1.0 - t).powf(0.8).max(0.06)
            } else {
                1.0 - 0.3 * t
            };
            path.push((at, girth * flare * taper));
        }
        let sides = match self.detail {
            Detail::Near => 8,
            Detail::Mid => 6,
            Detail::Shrub => 5,
        };
        // Its tip stays within the section of crown on top.
        let tip = self.habit.leader && self.detail == Detail::Mid;
        let drawn = cut(&path, if tip { 1.0 - 1.6 / h } else { 1.0 });
        tube(self.wood, &drawn, sides, self.kind, self.bark, 0.0);
        // Fewer limbs carry a tall crown in the middle distance.
        let limbs = if self.habit.leader && self.detail == Detail::Mid {
            self.habit.limbs * 2 / 3
        } else {
            self.habit.limbs
        };
        let turn = self.random() * TAU;
        for limb in 0..limbs {
            let f = limb as f32 / (limbs - 1).max(1) as f32;
            let around = turn + limb as f32 * 2.4;
            let (from, radius, angle, reach) = if self.habit.leader {
                // Up the leader: longest low in the crown on a birch, in the head on a pine.
                let t = (base / top) + (1.0 - base / top) * (0.04 + 0.9 * f);
                let along = t * steps as f32 + 1.0;
                let i = (along as usize).min(path.len() - 2);
                let from = path[i]
                    .0
                    .lerp(path[i + 1].0, (along - i as f32).clamp(0.0, 1.0));
                let profile = match self.kind {
                    Kind::Pine => 0.55 + 0.6 * (f * 2.6).min(1.0) - 0.5 * (f - 0.6).max(0.0),
                    _ => 1.15 - 0.75 * f,
                };
                let pitch = self.habit.pitch.0
                    + (self.habit.pitch.1 - self.habit.pitch.0) * (1.0 - f) * self.random();
                (
                    from,
                    path[i].1 * 0.55,
                    pitch,
                    self.habit.limb_length * h * profile,
                )
            } else {
                // From the fork: the first limb nearly upright, the rest spreading.
                let pitch = if limb == 0 {
                    0.12
                } else {
                    self.habit.pitch.0
                        + (self.habit.pitch.1 - self.habit.pitch.0) * (0.3 + 0.7 * self.random())
                };
                let from = at - Vec3::Y * (base * 0.22 * self.random());
                (
                    from,
                    girth * (0.62 - 0.2 * f),
                    pitch,
                    self.habit.limb_length * h * (1.1 - 0.35 * pitch / 1.2),
                )
            };
            let dir = Self::fork(Vec3::Y, angle, around);
            let reach = reach * (0.85 + 0.3 * self.random());
            self.branch(from, dir, reach, radius, 1);
        }
        if self.habit.leader {
            self.buds.push(Bud {
                at: at - Vec3::Y * if self.detail == Detail::Mid { 1.2 } else { 0.4 },
                dir: Vec3::Y,
                bough: self.detail == Detail::Mid,
            });
        }
    }
}

/// The first share `t` of the length of `path`, run out to a point; all of it as it is for `1.0`.
fn cut(path: &[(Vec3, f32)], t: f32) -> Vec<(Vec3, f32)> {
    let whole: f32 = path.windows(2).map(|w| w[0].0.distance(w[1].0)).sum();
    let mut left = if t < 1.0 { whole * t } else { f32::MAX };
    let mut out = Vec::with_capacity(path.len());
    out.extend(path.first());
    for pair in path.windows(2) {
        let step = pair[0].0.distance(pair[1].0);
        if step >= left {
            let end = pair[0].0.lerp(pair[1].0, left / step.max(1e-4));
            out.push((end, pair[1].1 * 0.3));
            break;
        }
        left -= step;
        out.push(pair[1]);
    }
    out
}

/// A tapering tube along `path` (points with radii), `sides` round.
fn tube(
    mesh: &mut MeshData,
    path: &[(Vec3, f32)],
    sides: u32,
    kind: Kind,
    bark: BarkUv,
    mut along: f32,
) {
    if mesh.vertices.len() + path.len() * (sides as usize + 1) > 65_000 {
        return;
    }
    let first = mesh.vertices.len() as u16;
    let column = match kind {
        Kind::Birch => 1.0,
        Kind::Pine => 2.0,
        _ => 0.0,
    };
    for (i, (p, radius)) in path.iter().enumerate() {
        let (before, after) = (
            path[i.saturating_sub(1)].0,
            path[(i + 1).min(path.len() - 1)].0,
        );
        let tangent = (after - before).normalize_or(Vec3::Y);
        let side = tangent.cross(Vec3::X).normalize_or(Vec3::Z);
        let over = side.cross(tangent);
        if i > 0 {
            along += (*p - path[i - 1].0).length();
        }
        for s in 0..=sides {
            let f = s as f32 / sides as f32;
            let a = f * TAU;
            let n = side * a.cos() + over * a.sin();
            // Mirrored round the stem, so the pattern meets itself without a seam.
            let mirrored = 1.0 - (2.0 * f - 1.0).abs();
            let uv = match bark {
                BarkUv::Tiling => [(column + 0.04 + 0.92 * mirrored) / 3.0, along * 0.5],
                BarkUv::Cell([u0, v0, u1, v1]) => {
                    let wrap = 1.0 - (2.0 * (along * 0.3).fract() - 1.0).abs();
                    [
                        u0 + (u1 - u0) * (0.1 + 0.8 * mirrored),
                        v0 + (v1 - v0) * (0.1 + 0.8 * wrap),
                    ]
                }
            };
            mesh.vertices
                .push(Vertex::new((*p + n * *radius).to_array(), n.to_array(), uv));
        }
    }
    let stride = sides as u16 + 1;
    for ring in 0..path.len() as u16 - 1 {
        for s in 0..sides as u16 {
            let a = first + ring * stride + s;
            let (b, c, d) = (a + 1, a + stride, a + stride + 1);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
}

/// A log lying along `path`, for felled timber: bark from the atlas' oak column.
pub(super) fn log(mesh: &mut MeshData, path: &[(Vec3, f32)], sides: u32, kind: Kind) {
    tube(mesh, path, sides, kind, BarkUv::Tiling, 0.0);
}

/// Builds one tree `height` metres tall.
pub(super) fn build(
    kind: Kind,
    height: f32,
    seed: u32,
    detail: Detail,
    bark: BarkUv,
    atlas: &Atlas,
) -> Tree {
    let mut wood = empty();
    let mut grower = Grower {
        kind,
        habit: habit(kind),
        detail,
        height,
        seed: seed.wrapping_mul(977).wrapping_add(kind as u32 * 131),
        draws: 0,
        bark,
        wood: &mut wood,
        buds: Vec::new(),
    };
    grower.trunk();
    let (habit, buds) = (habit(kind), std::mem::take(&mut grower.buds));
    let mut draws = grower.draws;
    let seed = grower.seed;
    let mut random = move || {
        draws += 1;
        hash1(draws, seed ^ 0x5a5a)
    };

    // The crown the leaves are shaded as: an ellipsoid round the buds.
    let (mut low, mut high) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for bud in &buds {
        low = low.min(bud.at);
        high = high.max(bud.at);
    }
    let centre = (low + high) * 0.5 - Vec3::Y * (high.y - low.y) * 0.12;
    let extent = ((high - low) * 0.5).max(Vec3::splat(0.5));
    // Leaves deep in the crown see neither sun nor sky: their shading is turned to the
    // ground, which the hemisphere light keeps dark. Leaves on its skin face outward and
    // upward; the sun behind a crown comes through them by the atlas's translucency.
    let shade = |p: Vec3| {
        let from = (p - centre) / extent;
        let skin = from.length().min(1.0);
        let out = from.normalize_or(Vec3::Y);
        (out * 0.85 + Vec3::Y * (0.75 * skin - 0.45)).normalize_or(Vec3::Y)
    };

    if detail == Detail::Mid {
        // Wood within the crown stands in its shade, which nothing else gives it out there.
        for v in &mut wood.vertices {
            let p = Vec3::from(v.pos);
            let inside = 1.0 - ((p - centre) / extent).length();
            let k = (inside * 4.0 + 0.6).clamp(0.0, 1.0);
            let n = Vec3::from(v.normal).lerp(shade(p), k);
            v.normal = n.normalize_or(Vec3::Y).to_array();
        }
    }

    let (mut boughs, mut sprays) = (empty(), empty());
    for bud in &buds {
        if boughs.vertices.len().max(sprays.vertices.len()) > 64_000 {
            break;
        }
        if bud.bough {
            // A section of crown is a mass of leaves seen from outside: upright, facing any
            // way, smaller where it only fills in behind sprays.
            let size = habit.bough
                * (0.8 + 0.4 * random())
                * match detail {
                    Detail::Near => 0.85,
                    Detail::Mid => 1.0,
                    Detail::Shrub => 0.62,
                };
            // Two cards across each other, so that the crown is as full from the side as
            // from above or below.
            let crossed = if detail == Detail::Shrub { 1 } else { 2 };
            let face = random() * TAU;
            for k in 0..crossed {
                let lean = Vec3::new(random() - 0.5, 0.0, random() - 0.5) * 1.1;
                let up = (Vec3::Y + bud.dir * 0.4 + lean).normalize() * size;
                let turn = face + k as f32 * 1.57;
                let half = Vec3::new(turn.cos(), 0.0, turn.sin()) * size * 0.5;
                card_shaded(
                    &mut boughs,
                    bud.at - up * 0.5,
                    half,
                    up,
                    shade,
                    atlas.cell(3, kind.row()),
                );
            }
            continue;
        }
        // A twig: sprays growing along it and fanning from it; on a weeping tree they hang.
        for k in 0..2 {
            let size = habit.spray * (0.8 + 0.4 * random());
            let hang = Vec3::NEG_Y * habit.weep * (0.5 + 0.7 * random());
            let off = Vec3::new(random() - 0.5, random() - 0.35, random() - 0.5);
            let grow =
                (bud.dir + off * if k == 0 { 0.35 } else { 1.1 } + hang).normalize_or(bud.dir);
            let roll = random() * TAU;
            let side = grow.cross(Vec3::Y).normalize_or(Vec3::X);
            let half = Quat::from_axis_angle(grow, roll) * side * size * 0.5;
            card(
                &mut sprays,
                bud.at,
                half,
                grow * size,
                shade(bud.at + grow * size * 0.6),
                atlas.cell((random() * 3.0) as u32, kind.row()),
            );
        }
    }
    Tree {
        wood,
        boughs,
        sprays,
    }
}

/// Every part of a tree as one mesh, for a tree drawn with the leaf atlas alone.
pub(super) fn merged(tree: Tree) -> MeshData {
    let Tree {
        mut wood,
        boughs,
        sprays,
    } = tree;
    for part in [boughs, sprays] {
        let first = wood.vertices.len() as u16;
        wood.vertices.extend(part.vertices);
        wood.indices.extend(part.indices.iter().map(|i| first + i));
    }
    wood
}

/// Three crossed cards one unit tall and `aspect` wide showing the cell `uv` of the far atlas,
/// shaded as a soft rounded crown so distant trees read as atmospheric foliage rather than flat
/// faceted cutouts.
pub(super) fn far_cards(aspect: f32, uv: [f32; 4]) -> MeshData {
    let mut mesh = empty();
    for plane in 0..3 {
        let angle = plane as f32 * (std::f32::consts::PI / 3.0) + 0.25;
        let across = Vec3::new(angle.cos(), 0.0, angle.sin());
        // Split down the middle with soft upward-biased normals to avoid a hard vertical crease.
        for (side, (u0, u1)) in [
            (-1.0, (uv[0], 0.5 * (uv[0] + uv[2]))),
            (1.0, (0.5 * (uv[0] + uv[2]), uv[2])),
        ] {
            let half = across * aspect * 0.25;
            let normal = (across * side * 0.42 + Vec3::Y * 0.9).normalize();
            card(
                &mut mesh,
                across * side * aspect * 0.25,
                half,
                Vec3::Y,
                normal,
                [u0, uv[1], u1, uv[3]],
            );
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_atlas() -> Atlas {
        // Only the cell layout matters here.
        let mut scene = crate::zone::blank_scene(0);
        let id = scene.add_texture(Texture2D::solid_rgba8([255; 4], true));
        super::super::veg::test_atlas(id, (5, 4))
    }

    #[test]
    fn every_species_grows_to_its_height_with_leaves_above_the_ground() {
        let atlas = test_atlas();
        for kind in Kind::ALL {
            for detail in [Detail::Near, Detail::Mid] {
                let tree = merged_leaves(build(kind, 12.0, 7, detail, BarkUv::Tiling, &atlas));
                let heights = || tree.vertices.iter().map(|v| v.pos[1]);
                let (top, low) = (
                    heights().fold(f32::MIN, f32::max),
                    heights().fold(f32::MAX, f32::min),
                );
                assert!(top > 9.0 && top < 17.5, "{kind:?} {detail:?} top {top}");
                assert!(low > 0.2, "{kind:?} {detail:?} leaves at {low}");
                for v in &tree.vertices {
                    assert!(Vec3::from(v.normal).is_normalized(), "{:?}", v.normal);
                }
            }
        }
    }

    fn merged_leaves(tree: Tree) -> MeshData {
        assert!(!tree.wood.indices.is_empty());
        merged(Tree {
            wood: empty(),
            ..tree
        })
    }

    #[test]
    fn a_near_tree_has_several_times_the_leaves_of_a_middle_distance_one() {
        let atlas = test_atlas();
        let tris = |detail| {
            let tree = build(Kind::Oak, 14.0, 3, detail, BarkUv::Tiling, &atlas);
            (
                (tree.boughs.indices.len() + tree.sprays.indices.len()) / 3,
                tree.wood.indices.len() / 3,
            )
        };
        let (near, mid) = (tris(Detail::Near), tris(Detail::Mid));
        assert!(near.0 > 3 * mid.0, "{near:?} {mid:?}");
        assert!(mid.0 + mid.1 < 760, "{mid:?}");
        assert!(near.0 + near.1 < 2600, "{near:?}");
    }
}
