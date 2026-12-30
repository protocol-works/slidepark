//! What grows over Terminus: iron rods on a ring of columns, leaded glass between them, a lamp wherever
//! two of them cross. Every rod is straight; that they lean is what gives the hall its waist. From the
//! second visit on they are higher every time, and on the last they meet those that come down from the
//! Terminus overhead: then the two of them are one hall.
//!
//! The player sees it grow, so nothing of it is where it belongs from the start: it is instanced, and
//! [`Vault::show`] puts every piece where it has got to.

use std::cell::Cell;
use std::f32::consts::{PI, TAU};

use relic::glam::Mat3;
use relic::prelude::*;

use super::hall::{OUT, SPRING};
use super::plan::{MIDDLE, OVER};
use super::set::{Set, Stick, bar};
use super::state::ease;
use crate::interact::kit::Parts;

/// Rods that lean one way; as many lean the other.
const RODS: usize = 24;
/// By how much a rod is turned round from its foot to its head. With so much those from below and those
/// from above are the same lines.
const LEAN: f32 = 97.5 / 180.0 * PI;
/// Rows of crossings from the columns to the waist, the last being the waist itself.
const ROWS: usize = 7;

/// How far up the rods reach on each visit: `0.5` is the waist.
const REACH: [f32; 4] = [0.0, 0.26, 0.40, 0.5];
/// Seconds in which they get there, and what a pane or a lamp takes to open behind them.
pub const GROWS: f32 = 10.0;
const OPENS: f32 = 0.055;
/// Seconds from one wave of light in the panes to the next, and how much light there is behind them.
const WAVE: f32 = 11.0;
pub const PANES: f32 = 0.62;

/// How high it is, from one ring of columns to the other.
fn high() -> f32 {
    OVER[3] - SPRING * 2.0
}

/// Where the rod that starts at `turn` and leans `way` is at `k` of the height, from the middle of the
/// lower ring.
fn rod(turn: f32, way: f32, k: f32) -> Vec3 {
    let end = |a: f32, y: f32| Vec3::new(a.cos() * OUT, y, a.sin() * OUT);
    end(turn, 0.0).lerp(end(turn + way * LEAN, high()), k)
}

/// The rod `k`, of those that lean `way`.
fn start(k: usize, way: f32) -> f32 {
    (k as f32 + 0.25 * way) / RODS as f32 * TAU
}

/// How far up row `row` of the crossings is, and how far from the middle.
fn row(row: f32) -> (f32, f32) {
    let turned = (7.5 * row - 3.75) / 180.0 * PI;
    let k = turned.sin() / (turned.sin() + (LEAN - turned).sin());
    let out = OUT * (LEAN * 0.5).cos() / (turned - LEAN * 0.5).cos();
    (k, out)
}

/// The crossing `at` steps round from the first one in row `n`.
fn crossing(n: f32, at: f32) -> Vec3 {
    let (k, out) = row(n);
    let turn = (at + n * 0.5) / RODS as f32 * TAU;
    Vec3::new(turn.cos() * out, k * high(), turn.sin() * out)
}

/// How far up the rods are `since` seconds after visit `lit` began.
fn reach(lit: u8, since: f32) -> f32 {
    let visit = usize::from(lit).min(3);
    if visit == 0 {
        return 0.0;
    }
    // The columns have to be there first.
    let late = if visit == 1 { 4.5 } else { 0.8 };
    let from = REACH[visit - 1];
    from + (REACH[visit] - from) * ease((since - late) / (GROWS + 0.8 - late))
}

/// The row of lamps, counted from the columns, that comes on in the `dt` before `since`.
pub fn opens(lit: u8, since: f32, dt: f32) -> Option<usize> {
    let (was, is) = (reach(lit, since - dt), reach(lit, since));
    (1..=ROWS).find(|n| {
        let at = row(*n as f32).0;
        was < at && is >= at
    })
}

/// How high over the setts row `n` of the lamps is.
pub fn row_height(n: usize) -> f32 {
    SPRING + row(n as f32).0 * high()
}

/// One of the two ends the hall grows from.
struct End {
    rods: NodeId,
    lamps: NodeId,
    hoop: NodeId,
    /// The panes and their iron, row by row.
    glass: [NodeId; ROWS],
    lead: [NodeId; ROWS],
}

/// The hall.
pub struct Vault {
    ends: [End; 2],
    /// What burns in the lamps of either end.
    bulbs: [NodeId; 2],
    /// Where it had got to when its pieces were last put there.
    was: Cell<f32>,
}

/// A pane between four crossings, from the lowest of them up either side. `n` is its lowest row.
fn pane(n: usize, u: f32, v: f32) -> Vec3 {
    let n = n as f32;
    let (low, high) = (crossing(n, 0.0), crossing(n + 2.0, -1.0));
    let (left, right) = (crossing(n + 1.0, -1.0), crossing(n + 1.0, 0.0));
    let at = low.lerp(right, u).lerp(left.lerp(high, u), v);
    at.with_y(at.y.max(0.03))
}

/// A lamp in its iron flower, whose petals are sheets: the nearest hangs seven metres up. The `far` one is
/// thirty metres overhead.
fn lamp(far: bool) -> (Parts, Parts) {
    let (mut iron, mut bulb) = (Parts::new(), Parts::new());
    // It looks along `+Z`, into the hall.
    let on = |a: f32, r: f32, z: f32| Vec3::new(a.cos() * r, a.sin() * r, z);
    // The petals of the far one are half as many and twice as broad.
    let (petals, broad) = if far { (4, 2.0) } else { (8, 1.0) };
    for k in 0..petals {
        let a = k as f32 / petals as f32 * TAU;
        let leaf = [
            on(a - 0.3 * broad, 0.05, 0.03),
            on(a - 0.2 * broad, 0.17, 0.05),
            on(a, 0.235, 0.09),
            on(a + 0.2 * broad, 0.17, 0.05),
        ];
        let root = on(a + 0.3 * broad, 0.05, 0.03);
        for face in [
            [leaf[0], leaf[1], leaf[2], root],
            [root, leaf[1], leaf[2], leaf[3]],
        ] {
            for turned in [false, true] {
                iron.sheet(1, 1, |u, v| {
                    let u = if turned { 1.0 - u } else { u };
                    let at = (face[0].lerp(face[1], u)).lerp(face[3].lerp(face[2], u), v);
                    (at, [u, v])
                });
            }
        }
    }
    iron.cone(Vec3::Z * -0.03, Vec3::Z * 0.045, 0.10, 0.07, 10);
    bulb.turned(
        &[
            (0.0, 0.03),
            (0.04, 0.04),
            (0.062, 0.09),
            (0.045, 0.135),
            (0.0, 0.15),
        ],
        if far { 5 } else { 8 },
        Vec3::ZERO,
        Quat::from_rotation_x(PI * 0.5),
    );
    (iron, bulb)
}

fn end(set: &mut Set<'_>, meshes: &Meshes, upper: Option<NodeId>) -> (End, NodeId) {
    let many =
        |set: &mut Set<'_>, mesh: &Geometry, skin: StandardMaterial, count: usize, name: &str| {
            let node = set.scene.add_instanced_mesh(
                InstancedMesh::new(mesh.clone(), skin, count)
                    .with_name(name)
                    .with_cast_shadow(false)
                    .with_pickable(false),
            );
            if let Some(group) = upper {
                set.scene.graph_mut().set_parent(node, Some(group));
            }
            node
        };
    let iron = set.skins.iron;
    let bulbs = many(set, &meshes.bulb, meshes.burns, RODS * ROWS, "vault-bulbs");
    let end = End {
        rods: many(set, &meshes.rod, iron, RODS * 2, "vault-rods"),
        lamps: many(set, &meshes.flower, iron, RODS * ROWS, "vault-lamps"),
        hoop: many(set, &meshes.hoop, iron, 2, "vault-hoop"),
        glass: std::array::from_fn(|n| {
            many(set, &meshes.glass[n], meshes.pane, RODS, "vault-glass")
        }),
        lead: std::array::from_fn(|n| many(set, &meshes.lead[n], iron, RODS, "vault-lead")),
    };
    (end, bulbs)
}

/// What it is made of: once for the end over the setts, and once more, coarser, for the far one.
struct Meshes {
    rod: Geometry,
    flower: Geometry,
    bulb: Geometry,
    hoop: Geometry,
    glass: [Geometry; ROWS],
    lead: [Geometry; ROWS],
    pane: StandardMaterial,
    burns: StandardMaterial,
}

impl Meshes {
    fn new(set: &Set<'_>, far: bool) -> Self {
        let mut rod = Parts::new();
        // Two bars side by side.
        for side in [-0.075, 0.075] {
            rod.stick(
                Vec3::X * side,
                Vec3::X * side + Vec3::Y,
                0.034,
                if far { 4 } else { 6 },
            );
        }
        rod.cuboid(Vec3::new(0.11, 1.0, 0.02), Vec3::Y * 0.5, Quat::IDENTITY);
        let (flower, bulb) = lamp(far);
        let mut hoop = Parts::new();
        let lies = Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2);
        hoop.add(
            &relic::core::torus_mesh(1.0, 0.009, if far { 5 } else { 8 }, 96),
            lies,
        );
        let glass = std::array::from_fn(|n| {
            let mut parts = Parts::new();
            // Four pictures, one after the other, row by row.
            let (i, j) = ((n % 2) as f32, (n / 2 % 2) as f32);
            let fine = if far { 3 } else { 6 };
            parts.sheet(fine, fine, |u, v| {
                (pane_at(n, u, v), [(u + i) * 0.5, (v + j) * 0.5])
            });
            Geometry::custom(parts.mesh())
        });
        let lead = std::array::from_fn(|n| Geometry::custom(tracery(n, far).mesh()));
        Self {
            rod: Geometry::custom(rod.mesh()),
            flower: Geometry::custom(flower.mesh()),
            bulb: Geometry::custom(bulb.mesh()),
            hoop: Geometry::custom(hoop.mesh()),
            glass,
            lead,
            pane: set.skins.leaded,
            burns: StandardMaterial::from_hex(0xffc27a)
                .with_emissive(3.4)
                .with_rim(0.0),
        }
    }
}

/// The middle of the first pane that begins in row `n`, which its mesh is built round.
fn heart(n: usize) -> Vec3 {
    pane(n, 0.5, 0.5)
}

fn pane_at(n: usize, u: f32, v: f32) -> Vec3 {
    pane(n, u, v) - heart(n)
}

/// The iron a pane is set in: it stands out from the lead of the picture.
fn tracery(n: usize, far: bool) -> Parts {
    let mut parts = Parts::new();
    let inward = -heart(n).with_y(0.0).normalize_or(Vec3::X) * 0.02;
    let on = |u: f32, v: f32| pane_at(n, u, v) + inward;
    let (low, high) = (0.075, 0.925);
    let frame = [
        (low, low),
        (high, low),
        (high, high),
        (low, high),
        (low, low),
    ];
    for pair in frame.windows(2) {
        let ((a, b), (c, d)) = (pair[0], pair[1]);
        let at = |t: f32| on(a + (c - a) * t, b + (d - b) * t);
        if far {
            parts.stick(at(0.0), at(1.0), 0.020, 3);
            continue;
        }
        bar(&mut parts, &[at(0.0), at(0.5), at(1.0)], 0.018, 5);
        // Stays that hold the glass.
        parts.stick(at(0.5), on(0.5, 0.5).lerp(at(0.5), 0.86), 0.010, 4);
    }
    parts
}

impl Vault {
    /// Builds it over the columns and, in `overhead`, over those of the other Terminus.
    pub fn new(set: &mut Set<'_>) -> Self {
        let [(low, a), (top, b)] = [None, Some(set.overhead)].map(|upper| {
            let meshes = Meshes::new(set, upper.is_some());
            end(set, &meshes, upper)
        });
        Self {
            ends: [low, top],
            bulbs: [a, b],
            was: Cell::new(-1.0),
        }
    }

    /// The hall as a visit finds it, coarser and at rest, for whoever sees it from far off.
    pub fn distant(set: &mut Set<'_>, group: NodeId, visit: usize) {
        let meshes = Meshes::new(set, true);
        let (end, bulbs) = end(set, &meshes, Some(group));
        end.show(set.scene, bulbs, reach(visit.min(3) as u8, 0.0));
    }

    /// Where the hall has got to `since` seconds after visit `lit` began.
    pub fn show(&self, scene: &mut Scene, lit: u8, since: f32, time: f32) {
        let reach = reach(lit, since);
        for (top, end) in self.ends.iter().enumerate() {
            end.breathe(scene, top == 1, time);
        }
        if self.was.replace(reach) == reach {
            return;
        }
        for (end, bulbs) in self.ends.iter().zip(self.bulbs) {
            end.show(scene, bulbs, reach);
        }
    }
}

impl End {
    /// Row after row the light behind the panes is a little more and a little less, slowly, all the way up.
    fn breathe(&self, scene: &mut Scene, top: bool, time: f32) {
        for (n, node) in self.glass.iter().enumerate() {
            let up = 0.5 * n as f32 / ROWS as f32;
            let up = if top { 1.0 - up } else { up };
            let wave = ((time / WAVE - up) * TAU).sin();
            if let Some(panes) = scene.instanced_mesh_mut(*node) {
                panes.material.emissive = PANES * (1.0 + 0.24 * wave);
            }
        }
    }

    fn show(&self, scene: &mut Scene, bulbs: NodeId, reach: f32) {
        let there = reach > 0.0;
        let foot = MIDDLE + Vec3::Y * SPRING;
        let singles = [self.rods, self.lamps, self.hoop, bulbs];
        for node in singles.iter().chain(&self.glass).chain(&self.lead) {
            scene.set_visible(*node, there);
        }
        if !there {
            return;
        }
        if let Some(rods) = scene.instanced_mesh_mut(self.rods) {
            rods.refit_matrices(|index, matrix| {
                let way = if index % 2 == 0 { 1.0 } else { -1.0 };
                let turn = start(index / 2, way);
                let (a, b) = (rod(turn, way, 0.0), rod(turn, way, reach));
                let along = b - a;
                let up = along.normalize_or(Vec3::Y);
                let out = (a + b).with_y(0.0).normalize_or(Vec3::X);
                let side = up.cross(out).normalize_or(Vec3::X);
                let turn = Mat3::from_cols(side, up, side.cross(up));
                // Those that lean one way lie on those that lean the other.
                *matrix = Mat4::from_translation(foot + a - out * 0.05 * way)
                    * Mat4::from_mat3(turn)
                    * Mat4::from_scale(Vec3::new(1.0, along.length(), 1.0));
            });
        }
        let opens = |k: f32| ease((reach - k) / OPENS + 0.02);
        for node in [self.lamps, bulbs] {
            if let Some(lamps) = scene.instanced_mesh_mut(node) {
                lamps.refit_matrices(|index, matrix| {
                    let n = (index / RODS + 1) as f32;
                    let at = crossing(n, (index % RODS) as f32);
                    let into = -at.with_y(0.0).normalize_or(Vec3::X);
                    let size = opens(row(n).0) * (0.75 + 0.25 * at.with_y(0.0).length() / OUT);
                    *matrix = Mat4::from_scale_rotation_translation(
                        Vec3::splat(size.max(1e-4)),
                        Quat::from_rotation_arc(Vec3::Z, into),
                        foot + at + into * 0.13,
                    );
                });
            }
        }
        if let Some(hoops) = scene.instanced_mesh_mut(self.hoop) {
            hoops.refit_matrices(|index, matrix| {
                // One on the columns, and one that goes up with the ends of the rods.
                let k = if index == 0 { 0.0 } else { reach };
                let at = rod(0.0, 1.0, k);
                let out = at.with_y(0.0).length();
                *matrix = Mat4::from_scale_rotation_translation(
                    Vec3::new(out, 9.0, out),
                    Quat::IDENTITY,
                    foot + Vec3::Y * at.y,
                );
            });
        }
        for n in 0..ROWS {
            // A pane opens from its middle, once there is iron all round it.
            let grown = opens(row(n as f32 + 1.35).0);
            let middle = heart(n);
            for node in [self.glass[n], self.lead[n]] {
                scene.set_visible(node, grown > 0.0);
                let glass = node == self.glass[n];
                // Every other pane is the other way round, so that nobody sees one picture 24 times.
                let across = middle.with_y(0.0).normalize_or(Vec3::X).cross(Vec3::Y);
                let other = Mat3::from_cols(
                    Vec3::X - across * (2.0 * across.x),
                    Vec3::Y,
                    Vec3::Z - across * (2.0 * across.z),
                );
                if let Some(panes) = scene.instanced_mesh_mut(node) {
                    panes.refit_matrices(|index, matrix| {
                        let turn = Quat::from_rotation_y(-(index as f32) / RODS as f32 * TAU);
                        *matrix = Mat4::from_scale_rotation_translation(
                            Vec3::splat(grown.max(1e-4)),
                            turn,
                            foot + turn * middle,
                        );
                        if glass && index % 2 == 1 {
                            *matrix *= Mat4::from_mat3(other);
                        }
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rods that lean either way cross where the lamps are, and those from above are those from below.
    #[test]
    fn everything_meets() {
        for n in 1..=ROWS {
            let at = crossing(n as f32, 3.0);
            let near = |way: f32| {
                (0..RODS)
                    .map(|k| rod(start(k, way), way, row(n as f32).0).distance(at))
                    .fold(f32::MAX, f32::min)
            };
            assert!(near(1.0) < 0.01 && near(-1.0) < 0.01, "row {n}");
        }
        let (k, _) = row(ROWS as f32);
        assert!((k - 0.5).abs() < 1e-4, "the last row is the waist: {k}");
        for way in [-1.0, 1.0] {
            let mine = rod(start(5, way), way, 0.5);
            let theirs = |k: usize, way: f32| {
                let at = rod(start(k, way), way, 0.5);
                Vec3::new(at.x, high() - at.y, -at.z)
            };
            let near = (0..RODS)
                .flat_map(|k| [theirs(k, 1.0), theirs(k, -1.0)])
                .map(|at| at.distance(mine))
                .fold(f32::MAX, f32::min);
            assert!(near < 0.01, "they miss each other by {near}");
        }
    }
}
