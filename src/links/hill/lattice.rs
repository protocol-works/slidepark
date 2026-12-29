//! The rusted lattice towers that carry the slides: four splayed legs, ring beams and cross
//! bracing on concrete footings, with a headstock under the flume's spine, knee braces out
//! along it, a ladder up one face of the taller ones and guy rods down to anchor blocks.
//! The mast a helix hangs from is here too.

use relic::prelude::*;

use super::super::meshkit::{Batch, hash1};
use super::super::rail::Rail;
use super::super::slides::structure::{GAUGE, Steelwork, Trestles, girder, headstock_drop, strut};
use super::terrain::ground;

/// A ladder from `foot` to `head`, standing off the face it climbs by `out`.
fn ladder(fine: &mut Batch, foot: Vec3, head: Vec3, side: Vec3, out: Vec3) {
    let (foot, head) = (foot + out * 0.16, head + out * 0.16);
    for s in [-0.2_f32, 0.2] {
        strut(fine, foot + side * s, head + side * s, 0.045);
    }
    let length = (head - foot).length();
    let rungs = (length / 0.4) as u32;
    for i in 1..rungs {
        let p = foot.lerp(head, i as f32 / rungs as f32);
        strut(fine, p - side * 0.2, p + side * 0.2, 0.028);
    }
    // Stand-offs back to the leg every few metres.
    let ties = (length / 3.0).ceil() as u32;
    for i in 0..=ties {
        let p = foot.lerp(head, i as f32 / ties as f32);
        strut(fine, p, p - out * 0.16, 0.03);
    }
}

/// One tower from the ground up to the spine under the tube `s` metres along `rail`.
/// `index` picks which towers get a ladder.
fn tower(
    work: &mut Steelwork<'_>,
    rail: &Rail,
    s: f32,
    tube_radius: f32,
    index: u32,
    taken: &dyn Fn(f32, f32) -> bool,
) {
    let (steel, fine, concrete) = (&mut *work.steel, &mut *work.fine, &mut *work.concrete);
    let tangent = rail.tangent(s);
    let along = Vec3::new(tangent.x, 0.0, tangent.z).normalize_or(Vec3::Z);
    let across = along.cross(Vec3::Y);
    let half_top = 0.62;
    // Where the underside of each stringer is, `d` metres along the rail from the tower. In a
    // banked bend the spine is rolled over, so the tower stands under where it really is and
    // packs up to each stringer separately.
    let seat = |d: f32, side: f32| {
        let (q, (_, right, up)) = (rail.position(s + d), rail.frame(s + d));
        q + right * (side * GAUGE) - up * (headstock_drop(tube_radius) - 0.06)
    };
    let reach = half_top / tangent.dot(along).abs().max(0.2);
    let seats = [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(sx, sz)| seat(sz * reach, sx));
    let middle = seats.iter().copied().sum::<Vec3>() / 4.0;
    let lowest = seats.iter().map(|p| p.y).fold(f32::MAX, f32::min);
    let top = Vec3::new(middle.x, lowest - 0.14, middle.z);
    let base_y = ground(top.x, top.z);
    let height = top.y - base_y;
    // Taller towers stand wider.
    let half_base = half_top + 0.075 * height;
    let corner = |sx: f32, sz: f32, t: f32| {
        // `t` runs from the footing (0) to the headstock (1).
        let half = half_base + (half_top - half_base) * t;
        let p = top + across * (sx * half) + along * (sz * half);
        let y = if t <= 0.0 {
            ground(p.x, p.z) - 0.35
        } else {
            base_y + height * t
        };
        Vec3::new(p.x, y, p.z)
    };
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    if corners
        .iter()
        .any(|(sx, sz)| taken(corner(*sx, *sz, 0.0).x, corner(*sx, *sz, 0.0).z))
    {
        return;
    }
    // The headstock: two cross beams, with a packing post up to each stringer.
    for sz in [-1.0_f32, 1.0] {
        let (a, b) = (corner(-1.0, sz, 1.0), corner(1.0, sz, 1.0));
        girder(
            fine,
            a - across * 0.45,
            b + across * 0.45,
            Vec3::Y,
            0.16,
            0.14,
        );
    }
    for at in seats {
        strut(fine, Vec3::new(at.x, top.y, at.z), at, 0.12);
    }
    if height < 1.2 {
        // Barely off the ground: a concrete plinth is enough.
        concrete.cuboid(
            Vec3::new(top.x, base_y + height * 0.5 - 0.25, top.z),
            Vec3::new(0.95, height * 0.5 + 0.3, 0.55),
            Quat::from_rotation_arc(Vec3::X, across),
        );
        return;
    }
    // Knee braces out along the spine, so the flume is held between towers too.
    for sz in [-1.0_f32, 1.0] {
        for sx in [-1.0_f32, 1.0] {
            let low = corner(sx, sz, 1.0 - (1.5 / height).min(0.6));
            strut(fine, low, seat(sz * 1.9, sx), 0.07);
        }
    }
    let tiers = (height / 2.3).ceil().max(1.0) as u32;
    let turn = Quat::from_rotation_arc(Vec3::X, across);
    for (i, (sx, sz)) in corners.into_iter().enumerate() {
        let foot = corner(sx, sz, 0.0);
        let foot_ground = ground(foot.x, foot.z);
        girder(steel, foot, corner(sx, sz, 1.0), across, 0.12, 0.12);
        // Deep concrete footing pier rooted well into steep slopes so no downhill corner floats,
        // topped with a bolted steel baseplate where the leg meets the pier.
        concrete.cuboid(
            Vec3::new(foot.x, foot_ground - 0.35, foot.z),
            Vec3::new(0.38, 0.65, 0.38),
            turn,
        );
        steel.cuboid(
            Vec3::new(foot.x, foot_ground + 0.31, foot.z),
            Vec3::new(0.24, 0.035, 0.24),
            turn,
        );
        let (nx, nz) = corners[(i + 1) % 4];
        for tier in 0..tiers {
            let (t0, t1) = (tier as f32 / tiers as f32, (tier + 1) as f32 / tiers as f32);
            strut(fine, corner(sx, sz, t1), corner(nx, nz, t1), 0.075);
            // Bracing zig-zags up each face, and crosses on the tall towers.
            let (a, b) = if tier % 2 == 0 {
                ((sx, sz), (nx, nz))
            } else {
                ((nx, nz), (sx, sz))
            };
            strut(fine, corner(a.0, a.1, t0), corner(b.0, b.1, t1), 0.055);
            if height > 9.0 && tier % 2 == 0 {
                strut(fine, corner(b.0, b.1, t0), corner(a.0, a.1, t1), 0.04);
            }
        }
    }
    // A ladder up the downhill face of every fifth tower.
    if index % 5 == 1 && height > 3.0 {
        let (a, b) = (corner(-1.0, 1.0, 0.0), corner(1.0, 1.0, 0.0));
        let (c, d) = (corner(-1.0, 1.0, 1.0), corner(1.0, 1.0, 1.0));
        let out = (b - a).cross(c - a).normalize_or(along);
        let out = if out.dot(along) < 0.0 { -out } else { out };
        let mid_base = (a + b) * 0.5;
        ladder(
            fine,
            Vec3::new(mid_base.x, ground(mid_base.x, mid_base.z) - 0.2, mid_base.z),
            (c + d) * 0.5,
            across,
            out,
        );
    }
    // Guy rods from the head of the tall towers down to anchor blocks either side.
    if height > 8.5 {
        for sx in [-1.0_f32, 1.0] {
            let head = corner(sx, 0.0, 1.0);
            let reach = height * (0.55 + 0.15 * hash1(index, 77));
            let at = top + across * (sx * (half_top + reach));
            if taken(at.x, at.z) {
                continue;
            }
            let g_y = ground(at.x, at.z);
            let anchor = Vec3::new(at.x, g_y + 0.35, at.z);
            strut(fine, head, anchor, 0.035);
            concrete.cuboid(
                Vec3::new(at.x, g_y - 0.25, at.z),
                Vec3::new(0.42, 0.65, 0.58),
                turn,
            );
        }
    }
}

/// Adds the towers of one slide to `work`.
pub(in super::super) fn add_towers(work: &mut Steelwork<'_>, t: &Trestles<'_>) {
    let mut at = t.range.0;
    let mut index = 0;
    while at < t.range.1 {
        let s = at;
        at += t.every;
        index += 1;
        if t.skip.iter().any(|(a, b)| s > *a && s < *b) {
            continue;
        }
        let p = t.rail.position(s);
        // A tower may not stand where another length of tube passes underneath.
        let blocked = t.avoid.iter().any(|rail| {
            rail.iter().step_by(3).any(|q| {
                let d = Vec2::new(q.x - p.x, q.z - p.z).length();
                d < 2.6 && q.y < p.y - 1.8
            })
        });
        if !blocked {
            tower(work, t.rail, s, t.tube_radius, index, t.taken);
        }
    }
}

/// Adds the mast a helix hangs from: a lattice column at the centre of the stretch of `rail`
/// between `range.0` and `range.1` metres, with an arm out under the tube at each of `joints`
/// (metres along the rail), a tie rod from the mast head down to the end of each arm, and a
/// ladder to a railed platform at the top.
pub(in super::super) fn add_mast(
    work: &mut Steelwork<'_>,
    rail: &Rail,
    range: (f32, f32),
    joints: &[f32],
    tube_radius: f32,
) {
    let (steel, fine, concrete) = (&mut *work.steel, &mut *work.fine, &mut *work.concrete);
    let samples: Vec<Vec3> = (0..=40)
        .map(|i| rail.position(range.0 + (range.1 - range.0) * i as f32 / 40.0))
        .collect();
    let lo = samples.iter().fold(Vec3::MAX, |a, p| a.min(*p));
    let hi = samples.iter().fold(Vec3::MIN, |a, p| a.max(*p));
    let mean = (lo + hi) * 0.5;
    let top_y = hi.y + 5.2;
    let base_y = ground(mean.x, mean.z);
    let half = 0.75;
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let corner =
        |(sx, sz): (f32, f32), y: f32| Vec3::new(mean.x + sx * half, y, mean.z + sz * half);
    let tiers = ((top_y - base_y) / 2.2).ceil().max(1.0) as u32;
    for (i, c) in corners.into_iter().enumerate() {
        let foot_ground = ground(mean.x + c.0 * half, mean.z + c.1 * half);
        let foot_y = foot_ground - 0.35;
        girder(
            steel,
            corner(c, foot_y),
            corner(c, top_y),
            Vec3::X,
            0.15,
            0.15,
        );
        concrete.cuboid(
            corner(c, foot_ground - 0.35),
            Vec3::new(0.52, 0.65, 0.52),
            Quat::IDENTITY,
        );
        steel.cuboid(
            corner(c, foot_ground + 0.31),
            Vec3::new(0.32, 0.04, 0.32),
            Quat::IDENTITY,
        );
        let next = corners[(i + 1) % 4];
        for tier in 0..tiers {
            let y = |t: u32| base_y + (top_y - base_y) * t as f32 / tiers as f32;
            strut(
                fine,
                corner(c, y(tier + 1)),
                corner(next, y(tier + 1)),
                0.08,
            );
            let (a, b) = if tier % 2 == 0 { (c, next) } else { (next, c) };
            strut(fine, corner(a, y(tier)), corner(b, y(tier + 1)), 0.06);
            strut(fine, corner(b, y(tier)), corner(a, y(tier + 1)), 0.04);
        }
    }
    // The head: a railed platform, and a ladder up the north face to it.
    let deck = top_y - 1.1;
    steel.cuboid(
        Vec3::new(mean.x, deck, mean.z),
        Vec3::new(1.25, 0.04, 1.25),
        Quat::IDENTITY,
    );
    for (i, c) in corners.into_iter().enumerate() {
        let next = corners[(i + 1) % 4];
        let post = |c: (f32, f32), y: f32| Vec3::new(mean.x + c.0 * 1.2, y, mean.z + c.1 * 1.2);
        strut(fine, post(c, deck), post(c, deck + 1.05), 0.05);
        for h in [0.55, 1.05] {
            strut(fine, post(c, deck + h), post(next, deck + h), 0.04);
        }
    }
    let ladder_y = ground(mean.x, mean.z - half) - 0.2;
    ladder(
        fine,
        Vec3::new(mean.x, ladder_y, mean.z - half),
        Vec3::new(mean.x, deck, mean.z - half),
        Vec3::X,
        Vec3::NEG_Z,
    );
    // Arms out under the tube, each hung from the mast head by a tie rod.
    let head = Vec3::new(mean.x, top_y - 0.15, mean.z);
    for &s in joints {
        if s < range.0 || s > range.1 {
            continue;
        }
        let (p, (tangent, _, up)) = (rail.position(s), rail.frame(s));
        let out = Vec3::new(p.x - mean.x, 0.0, p.z - mean.z);
        let reach = out.length();
        if reach < 2.0 {
            continue;
        }
        let dir = out / reach;
        let under = p - up * headstock_drop(tube_radius) + tangent * 0.12;
        let root = Vec3::new(mean.x, under.y, mean.z) + dir * half;
        let tip = under + dir * (tube_radius + 0.55);
        girder(steel, root, tip, Vec3::Y, 0.12, 0.18);
        strut(fine, root - Vec3::Y * 1.6, under - dir * 0.5, 0.07);
        // The rod comes down inside the helix and meets the arm short of the tube.
        let eye = under - dir * (tube_radius + 0.4) + Vec3::Y * 0.1;
        strut(fine, head + dir * 0.3, eye, 0.035);
    }
    // A finial and a lamp bracket, long dead.
    strut(
        fine,
        Vec3::new(mean.x, top_y, mean.z),
        Vec3::new(mean.x, top_y + 2.4, mean.z),
        0.06,
    );
}
