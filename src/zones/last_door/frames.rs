//! What the frames round the last door are made of. Each is as large as a house, one metre before the point
//! they all run to in these measures; the nest makes them as large as they stand far out.
//!
//! The first are only hoops of wire with a web in them. Then they are of gold: a deep reveal of leaded glass, a moulding
//! round the hole and a thin one outside, and between those a rose of glass, scales of gold, or wrought iron. In the end
//! there is no frame any more, only ribbons of glass that wind round the way in layers, one against the other.
//! Beside them stand wheels.

use std::f32::consts::{PI, TAU};

use relic::core::{sphere_mesh, torus_mesh};
use relic::prelude::*;

use super::state::GROWS;
use crate::interact::kit::Parts;
use crate::vision::{Bloom, petal};

/// Half the opening, how deep the reveal is, and where the moulding round the hole ends.
pub(super) const HOLE: f32 = 0.36;
pub(super) const DEEP: f32 = 0.15;
pub(super) const RIM: f32 = 0.448;
/// Where the thin moulding outside begins.
pub(super) const OUTER: f32 = 0.632;

/// How finely the parts of a frame are made: for one that fills the picture, for one that fills a third of it, and
/// for all that are smaller.
pub(super) const FINE: [u32; 3] = [4, 2, 1];

/// `count` places in a ring, `out` from the middle, the first `from` of a step round.
pub(super) fn ring(count: usize, out: f32, from: f32) -> impl Iterator<Item = (f32, Vec3)> {
    (0..count).map(move |i| {
        let angle = (i as f32 + from) / count as f32 * TAU;
        (angle, Vec3::new(angle.cos(), angle.sin(), 0.0) * out)
    })
}

/// The skin of a round bar that bends: `line` lists where it goes through, which way, and how thick it is there. It is
/// open at both ends, for whatever goes on from there.
fn skin(parts: &mut Parts, line: impl Iterator<Item = (Vec3, Vec3, f32)>, sides: u16) {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let (mut far, mut was) = (0.0, None);
    for (k, (at, way, thick)) in line.enumerate() {
        let way = way.normalize_or(Vec3::Z);
        far += was.replace(at).map_or(0.0, |was| at.distance(was));
        // As it lies to the way through, so that it fits the next one.
        let out = at.with_z(0.0);
        let out = (out - way * out.dot(way)).normalize_or(way.any_orthonormal_vector());
        let across = way.cross(out);
        for side in 0..=sides {
            let turn = f32::from(side) / f32::from(sides) * TAU;
            let normal = out * turn.cos() + across * turn.sin();
            let place = at + normal * thick;
            let uv = [turn * thick, far];
            (mesh.vertices).push(Vertex::new(place.to_array(), normal.to_array(), uv));
        }
        if k > 0 {
            let above = k as u16 * (sides + 1);
            for side in 0..sides {
                let (a, b) = (above - sides - 1 + side, above + side);
                mesh.indices.extend([a, a + 1, b, b, a + 1, b + 1]);
            }
        }
    }
    parts.add(&mesh, Mat4::IDENTITY);
}

/// A hoop round Z: `out` from the middle, `thick` through.
fn hoop(parts: &mut Parts, out: f32, thick: f32, z: f32, fine: u32) {
    let mesh = torus_mesh(out, thick, 2 + fine.min(3), 28 * fine.min(3));
    parts.add(&mesh, Mat4::from_translation(Vec3::Z * z));
}

/// Something turned about the axis Z: `line` lists how far out and how far along.
fn turned(parts: &mut Parts, line: &[(f32, f32)], sides: u32) {
    parts.turned(line, sides, Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
}

/// Eggs in a ring, as large as `half`: outwards, round and forwards.
fn eggs(parts: &mut Parts, count: usize, (out, z): (f32, f32), half: Vec3, fine: u32) {
    let egg = sphere_mesh(1.0, 2 + fine.min(2), 4 + fine.min(2) * 2);
    for (angle, at) in ring(count, out, 0.0) {
        parts.add(
            &egg,
            Mat4::from_scale_rotation_translation(
                half,
                Quat::from_rotation_z(angle),
                at + Vec3::Z * z,
            ),
        );
    }
}

/// All that is gilded on every frame: the case of the reveal and its ribs, the moulding round the hole with eggs in
/// its hollow and beads on its edge, and the thin one outside.
pub(super) fn moulding(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    let sides = 36 * fine;
    // The case that the glass is let into, from within and from without.
    turned(
        &mut parts,
        &[(HOLE + 0.012, -DEEP), (HOLE + 0.012, 0.0)],
        sides,
    );
    let round = [
        (HOLE + 0.012, -DEEP - 0.004),
        (HOLE - 0.006, -DEEP - 0.002),
        (HOLE - 0.010, -DEEP + 0.004),
        (HOLE - 0.004, -DEEP + 0.012),
        (HOLE + 0.012, -DEEP + 0.013),
    ];
    turned(&mut parts, &round, sides);
    let front = [
        (0.012, -0.012),
        (-0.003, -0.011),
        (-0.007, -0.004),
        (-0.005, 0.006),
        (0.002, 0.012),
        (0.010, 0.010),
        (0.014, 0.002),
        (0.0165, -0.008),
    ]
    .map(|(out, z)| (HOLE + out, z));
    turned(&mut parts, &front, sides);
    let roll = [
        (0.052, -0.005),
        (0.053, 0.006),
        (0.057, 0.017),
        (0.066, 0.024),
        (0.076, 0.022),
        (0.083, 0.012),
        (0.086, -0.004),
        (0.088, -0.03),
        (0.088, -DEEP),
        (0.012, -DEEP - 0.004),
    ]
    .map(|(out, z)| (HOLE + out, z));
    turned(&mut parts, &roll, sides);
    // Eggs in the hollow, with a dart between each two.
    eggs(
        &mut parts,
        48,
        (HOLE + 0.034, -0.014),
        Vec3::new(0.0125, 0.0155, 0.012),
        fine,
    );
    if fine > 1 {
        let dart = sphere_mesh(1.0, 3, 4);
        for (angle, at) in ring(48, HOLE + 0.036, 0.5) {
            let half = Vec3::new(0.0135, 0.0032, 0.009);
            let turn = Quat::from_rotation_z(angle);
            let place = Mat4::from_scale_rotation_translation(half, turn, at - Vec3::Z * 0.014);
            parts.add(&dart, place);
        }
        eggs(
            &mut parts,
            120,
            (HOLE + 0.0035, 0.0125),
            Vec3::new(0.0042, 0.0068, 0.0042),
            fine - 1,
        );
    }
    let thin = [
        (0.0, -0.05),
        (0.0, -0.012),
        (0.004, 0.0),
        (0.012, 0.005),
        (0.021, 0.002),
        (0.025, -0.008),
        (0.030, -0.012),
        (0.038, -0.010),
        (0.042, -0.018),
        (0.042, -0.06),
        (0.0, -0.05),
    ]
    .map(|(out, z)| (OUTER + out, z));
    turned(&mut parts, &thin, sides);
    if fine > 1 {
        // Round the hole another ring of them, and leaves that lie side by side all round outside.
        let half = Vec3::new(0.0105, 0.0125, 0.0062);
        eggs(&mut parts, 80, (HOLE + 0.069, 0.0225), half, fine - 1);
        let half = Vec3::new(0.0085, 0.0165, 0.0055);
        eggs(&mut parts, 100, (OUTER + 0.033, -0.0125), half, fine - 1);
    }
    parts.mesh()
}

/// The hollow of the moulding round the hole, in which the eggs lie.
pub(super) fn hollow(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    let line = [
        (0.0162, -0.007),
        (0.024, -0.018),
        (0.035, -0.021),
        (0.046, -0.016),
        (0.0522, -0.004),
    ]
    .map(|(out, z)| (HOLE + out, z));
    turned(&mut parts, &line, 36 * fine);
    parts.mesh()
}

/// Threads of a web over a frame, how far out their ends are, and how near they come to the middle.
const THREADS: usize = 26;
const ENDS: f32 = OUTER + 0.055;
const NEAREST: f32 = HOLE - 0.026;
/// How far before the frame it hangs.
const HANGS: f32 = 0.055;

/// The web: threads from rim to rim of a frame, each so close past the hole that together they draw a circle.
pub(super) fn web(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    let half = (NEAREST / ENDS).acos();
    for (angle, _) in ring(THREADS, ENDS, 0.0) {
        let on = |angle: f32, z: f32| Vec3::new(angle.cos(), angle.sin(), 0.0) * ENDS + Vec3::Z * z;
        let (from, to) = (
            on(angle - half, HANGS - 0.01),
            on(angle + half, HANGS + 0.01),
        );
        parts.rod(from, to, 0.0021, 3 + fine);
    }
    parts.mesh()
}

/// The drops on it: one wherever two threads cross, the larger the farther out, and how far round each is.
pub(super) fn dew() -> impl Iterator<Item = (Mat4, f32)> {
    [2_usize, 4, 6, 8].into_iter().flat_map(|apart| {
        let bend = apart as f32 * PI / THREADS as f32;
        ring(THREADS, NEAREST / bend.cos(), apart as f32 * 0.5).map(move |(angle, at)| {
            let large = 0.0052 + 0.0011 * apart as f32;
            let place = Mat4::from_translation(at + Vec3::Z * HANGS);
            (place * Mat4::from_scale(Vec3::splat(large)), angle / TAU)
        })
    })
}

/// What lies behind the glass or the gold of a frame.
pub(super) fn plate(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    let flat = [(RIM - 0.004, -0.030), (OUTER + 0.004, -0.048)];
    // Both ways, as it is seen from behind when one looks back.
    turned(&mut parts, &flat, 32 * fine);
    turned(&mut parts, &[flat[1], flat[0]], 32 * fine);
    parts.mesh()
}

/// Medallions on a frame of iron, how far out they sit and how large they are.
pub(super) const MEDALS: usize = 7;
pub(super) const MEDAL: (f32, f32) = (0.54, 0.062);

/// Wrought iron: a hoop round every medallion, and scrolls between them.
pub(super) fn scrolls(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    let half = PI / MEDALS as f32;
    let on = |angle: f32, out: f32| Vec3::new(angle.cos(), angle.sin(), 0.0) * out;
    for (angle, at) in ring(MEDALS, MEDAL.0, 0.0) {
        parts.add(
            &torus_mesh(MEDAL.1 + 0.006, 0.0075, 2 + fine, 14 * fine),
            Mat4::from_translation(at),
        );
        for out in [RIM - 0.004, OUTER + 0.004] {
            let from = MEDAL.0 + (out - MEDAL.0).signum() * (MEDAL.1 + 0.006);
            parts.rod(on(angle, from), on(angle, out), 0.0055, 3 + fine);
        }
        // Three pairs of scrolls that lean on each other half way to the next medallion.
        for (large, off, out, way) in [
            (1.0_f32, 0.066_f32, 0.505_f32, 1.0_f32),
            (0.86, 0.060, 0.586, -1.0),
            (0.42, 0.185, 0.605, 1.0),
        ] {
            for side in [-1.0_f32, 1.0] {
                let middle = angle + half + side * off;
                let eye = on(middle, out);
                let pieces = 10 * fine;
                let line: Vec<Vec3> = (0..=pieces)
                    .map(|k| {
                        let k = k as f32 / pieces as f32;
                        let wound = middle + side * way * (k * 3.3 * PI + 0.4);
                        let far = (0.004 + 0.036 * k.powf(1.5)) * large;
                        eye + Vec3::new(wound.cos(), wound.sin(), 0.0) * far
                    })
                    .collect();
                for (k, pair) in line.windows(2).enumerate() {
                    let thick = 0.0030 + 0.0026 * k as f32 / pieces as f32;
                    parts.rod(pair[0], pair[1], thick * large.sqrt(), 3 + fine);
                }
            }
        }
        let bar = [on(angle + half, RIM - 0.004), on(angle + half, OUTER)];
        parts.rod(bar[0], bar[1], 0.0055, 3 + fine);
    }
    parts.mesh()
}

/// The tubes of neon: one in the shadow of the reveal's far end, and one behind the outer edge.
pub(super) fn tubes(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    hoop(&mut parts, HOLE - 0.0125, 0.0024, -DEEP - 0.004, fine);
    hoop(&mut parts, OUTER + 0.052, 0.0030, -0.03, fine);
    parts.mesh()
}

/// A medallion one metre in radius: a small rose with a boss in its middle, as metal or as glass.
pub(super) fn medallion(metal: bool, fine: u32) -> MeshData {
    let inner = if fine > 1 { 0.2 } else { 0.42 };
    let rose = Bloom::over(
        &[Vec2::new(inner, 0.0), Vec2::new(1.0, 0.0)],
        12,
        1.9,
        0.0,
        (0.0, 0.0),
    );
    let mut parts = Parts::new();
    let mesh = petal(metal, 2 * fine.max(2));
    for (at, _) in rose.places() {
        parts.add(&mesh, at);
    }
    if metal {
        parts.add(&torus_mesh(inner, 0.04, 2 + fine, 8 * fine), Mat4::IDENTITY);
        let boss = [(0.17, 0.0), (0.15, 0.06), (0.09, 0.1), (0.0, 0.115)];
        turned(&mut parts, &boss, 6 * fine);
    }
    parts.mesh()
}

/// Hoops of wire with beads on them, each so far `out` and so `thick`.
pub(super) fn hoops(all: &[(f32, f32)], fine: u32) -> MeshData {
    let mut parts = Parts::new();
    for &(out, thick) in all {
        hoop(&mut parts, out, thick, 0.0, fine);
        let bead = Vec3::splat(thick * 1.9);
        eggs(&mut parts, 40, (out, 0.0), bead, fine.min(2));
    }
    parts.mesh()
}

/// What the first frames are, and what is left of the last ones.
pub(super) const BARE: [(f32, f32); 2] = [(ENDS, 0.0062), (NEAREST + 0.004, 0.0026)];
pub(super) const LEFT: [(f32, f32); 2] = [(0.487, 0.0036), (0.842, 0.0052)];

/// A layer of ribbons that wind round the way through, from every frame on into the next.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ribbons {
    /// How many there are.
    pub count: usize,
    /// How far out they are, and half of what each covers of the way round.
    out: f32,
    half: f32,
    /// How much farther round they are at the next frame.
    pub twist: f32,
    /// Seconds they take to go round once.
    pub round: f32,
    /// How thick the tubes along their edges are, as a share of how far out they are.
    tube: f32,
}

/// The layers: an inner one, an outer one that goes the other way, and between them a fine one that comes last.
pub(super) const RIBBONS: [Ribbons; 3] = [
    Ribbons {
        count: 10,
        out: 0.475,
        half: 0.135,
        twist: 0.62,
        round: 80.0,
        tube: 0.0085,
    },
    Ribbons {
        count: 14,
        out: 0.83,
        half: 0.088,
        twist: -0.44,
        round: -110.0,
        tube: 0.0042,
    },
    Ribbons {
        count: 20,
        out: 0.64,
        half: 0.048,
        twist: -1.0,
        round: -60.0,
        tube: 0.0052,
    },
];

/// Panes in a ribbon from one frame to the next, and how far the point of each reaches into the next, as in a feather.
pub(super) const PANES: usize = 4;
const POINTS: f32 = 0.5;
/// Beads on a ribbon from one frame to the next.
pub(super) const STRUNG: usize = 6;

/// What a ribbon is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Ribbon {
    Glass,
    /// The gilded lead round every pane.
    Lead,
    /// A tube along either edge.
    Tube,
}

impl Ribbons {
    /// Where the first pane is, `along` it (`0.0..=1.0`) and `across` it (`-1.0..=1.0`). All of it grows as it goes, as
    /// the frames do.
    fn at(&self, along: f32, across: f32) -> Vec3 {
        let far = Self::far(along, across);
        let angle = self.twist * far + self.half * across;
        let out = self.out * (1.0 - 0.05 * (1.0 - across * across).max(0.0));
        Vec3::new(angle.cos() * out, angle.sin() * out, 1.0) * GROWS.powf(far) - Vec3::Z
    }

    /// How far that is on the way from one frame to the next.
    fn far(along: f32, across: f32) -> f32 {
        (along + POINTS * (1.0 - across.abs())) / PANES as f32
    }

    /// A round bar along it, `across` from its middle and `thick` where it begins, of `long` pieces: it ends as the one on
    /// the next pane begins.
    fn bar(&self, parts: &mut Parts, across: f32, thick: f32, (long, sides): (u32, u16)) {
        // Beyond the edge it goes on as the edge does.
        let along = |j: f32| j / long as f32 + POINTS * (across.abs() - 1.0).max(0.0);
        let line = (0..=long).map(|j| {
            let j = j as f32;
            let way = self.at(along(j + 0.05), across) - self.at(along(j - 0.05), across);
            let grown = GROWS.powf(Self::far(along(j), across));
            (self.at(along(j), across), way, thick * grown)
        });
        skin(parts, line, sides);
    }

    /// Where every pane between a frame and the next is, seen from the first one: ribbon by ribbon.
    pub fn places(&self) -> impl Iterator<Item = Mat4> {
        (0..self.count * PANES).map(|i| {
            let (ribbon, pane) = (i / PANES, (i % PANES) as f32 / PANES as f32);
            let angle = ribbon as f32 / self.count as f32 * TAU + self.twist * pane;
            Mat4::from_translation(Vec3::NEG_Z)
                * Mat4::from_scale(Vec3::splat(GROWS.powf(pane)))
                * Mat4::from_rotation_z(angle)
                * Mat4::from_translation(Vec3::Z)
        })
    }

    /// Beads strung along the middle of every one of them, seen from a frame, every third one a large one, and how far
    /// along the way from one frame to the next each is.
    pub fn beads(&self) -> impl Iterator<Item = (Mat4, f32)> {
        (0..self.count * STRUNG).map(|i| {
            let (ribbon, far) = (i / STRUNG, (i % STRUNG) as f32 / STRUNG as f32);
            let angle = ribbon as f32 / self.count as f32 * TAU + self.twist * far;
            let at = Vec3::new(angle.cos() * self.out, angle.sin() * self.out, 1.0);
            let large = if i % 3 == 0 { 0.0125 } else { 0.0068 };
            let grown = GROWS.powf(far);
            let place = Mat4::from_translation(at * grown - Vec3::Z);
            (place * Mat4::from_scale(Vec3::splat(large * grown)), far)
        })
    }

    /// The first pane.
    pub fn mesh(&self, of: Ribbon, fine: u32) -> MeshData {
        // Right before one's eyes the lead has to bend with the glass.
        let (wide, long) = (2 * fine.min(2), fine.min(3) + 1);
        let across = |i: u32| i as f32 / wide as f32 * 2.0 - 1.0;
        let sides = 3 + (fine / 2) as u16;
        let mut parts = Parts::new();
        match of {
            Ribbon::Glass => return self.pane(wide, long),
            Ribbon::Lead => {
                let thick = 0.011 * self.out;
                let line = (0..=wide).map(|i| {
                    let way = self.at(0.0, across((i + 1).min(wide)))
                        - self.at(0.0, across(i.saturating_sub(1)));
                    (self.at(0.0, across(i)), way, thick * 0.75)
                });
                skin(&mut parts, line, sides);
                for (side, thick) in [
                    (-1.0, thick),
                    (-0.5, thick * 0.35),
                    (0.0, thick * 0.5),
                    (0.5, thick * 0.35),
                    (1.0, thick),
                ] {
                    self.bar(&mut parts, side, thick, (long, sides));
                }
            }
            Ribbon::Tube => {
                for side in [-1.13_f32, 1.13] {
                    self.bar(&mut parts, side, self.tube * self.out, (long, sides));
                }
            }
        }
        parts.mesh()
    }

    /// The glass of it, which faces the way through.
    fn pane(&self, wide: u32, long: u32) -> MeshData {
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        for j in 0..=long {
            for i in 0..=wide {
                let (along, across) = (j as f32 / long as f32, i as f32 / wide as f32 * 2.0 - 1.0);
                let step = 0.02;
                // One half of it at a time, for there is a fold along the middle.
                let inwards = if across > 0.0 {
                    across - step
                } else {
                    across + step
                };
                let way = self.at(along + step, across) - self.at(along - step, across);
                let side = (self.at(along, across) - self.at(along, inwards)) * across.signum();
                let normal = side.cross(way);
                let at = self.at(along, across);
                let normal = if normal.dot(at.with_z(0.0)) > 0.0 {
                    -normal
                } else {
                    normal
                };
                // It is darker along its edges, as all of the glass is.
                let v = (along * 2.0 - 1.0) * 0.6;
                let uv = [(across * (1.0 - v * v) + 1.0) * 0.5, (v + 1.0) * 0.5];
                let normal = normal.normalize_or(Vec3::Z);
                (mesh.vertices).push(Vertex::new(at.to_array(), normal.to_array(), uv));
            }
        }
        let row = wide + 1;
        for j in 0..long {
            for i in 0..wide {
                let a = j * row + i;
                let (b, c, d) = (a + 1, a + row + 1, a + row);
                mesh.indices.extend([a, d, c, a, c, b].map(|i| i as u16));
            }
        }
        mesh
    }
}

/// The rows of petals of a wheel one metre in radius: how far in and out each goes, and how many it has.
pub(super) const ROWS: [(f32, f32, u32); 3] =
    [(0.26, 0.50, 12), (0.50, 0.74, 18), (0.74, 0.98, 24)];

/// Row `row` of a wheel, as the lead round its panes or as the panes.
pub(super) fn row(row: usize, lead: bool, fine: u32) -> MeshData {
    let (from, to, folds) = ROWS[row % ROWS.len()];
    let bloom = Bloom::over(
        &[Vec2::new(from, 0.0), Vec2::new(to, 0.0)],
        folds,
        1.25,
        row as f32 * 0.5,
        (0.0, 0.0),
    );
    let mut parts = Parts::new();
    let mesh = petal(lead, 4 * fine);
    for (at, _) in bloom.places() {
        parts.add(&mesh, at);
    }
    parts.mesh()
}

/// The gold of a wheel: its hoops, and the lattice of rods that stands off it, before and behind.
pub(super) fn wheel(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    for (out, thick) in [(0.26, 0.012), (0.50, 0.008), (0.74, 0.008), (1.0, 0.022)] {
        hoop(&mut parts, out, thick, 0.0, fine + 1);
    }
    hoop(&mut parts, 1.13, 0.010, 0.05, fine + 1);
    for (_, at) in ring(24, 1.13, 0.0) {
        parts.rod(
            at + Vec3::Z * 0.05,
            at.normalize_or(Vec3::X),
            0.006,
            3 + fine,
        );
    }
    // Two families of rods that cross each other.
    for way in [-1.0_f32, 1.0] {
        for (angle, at) in ring(15, 1.13, 0.0) {
            let over = angle + way * 2.2;
            let to = Vec3::new(over.cos(), over.sin(), 0.0) * 1.13;
            let off = Vec3::Z * (0.05 + 0.012 * way);
            parts.rod(at + off, to + off, 0.0045, 3 + fine);
        }
    }
    let boss = [(0.24, 0.0), (0.21, 0.07), (0.12, 0.13), (0.0, 0.15)];
    turned(&mut parts, &boss, 8 * fine);
    parts.mesh()
}
