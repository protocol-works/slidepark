//! The jetty, and what its planks turn into: the first landing of the lighthouse is still jetty, and
//! from there every plank lies a step higher than the last, round the tower and up to the gallery. The
//! posts of the jetty go up with them and get thinner until they are banisters.

mod light;
mod rail;

pub use light::girth;

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::plan::{BRIDGE, BRIDGE_SIZE, EDGE, FLOOR, JETTY, LANDINGS, MOORINGS, STAIR, TOWER};
use super::shell::Set;
use crate::interact::kit::Parts;
use crate::zone::Collider;
use light::tower;

/// Steps of one flight.
pub const STEPS: u8 = 8;
/// How wide a plank is, and the gap to the next.
const PLANK: f32 = 0.196;
const GAP: f32 = 0.012;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A plank `size` (length, thickness, width) with the grain and the nails of one board of the picture.
pub fn plank(parts: &mut Parts, size: Vec3, at: Vec3, turn: Quat, which: u32) {
    let row = (which.wrapping_mul(5) + which / 3) % 8;
    let from = (row as f32 + 0.07) / 8.0;
    let band = 0.86 / 8.0;
    let shift = f32::from((which.wrapping_mul(37) % 101) as u8) / 101.0;
    let half = size * 0.5;
    let faces = [
        (Vec3::Y, Vec3::X, half.y, half.x, half.z),
        (Vec3::NEG_Y, Vec3::X, half.y, half.x, half.z),
        (Vec3::Z, Vec3::X, half.z, half.x, half.y),
        (Vec3::NEG_Z, Vec3::X, half.z, half.x, half.y),
        (Vec3::X, Vec3::Z, half.x, half.z, half.y),
        (Vec3::NEG_X, Vec3::Z, half.x, half.z, half.y),
    ];
    for (out, along, off, long, wide) in faces {
        let across = along.cross(out);
        parts.sheet(1, 1, |a, b| {
            // `u` crossed with `v` has to come out of the plank.
            let (a, b) = (a * 2.0 - 1.0, b * 2.0 - 1.0);
            let p = out * off + along * (long * a) - across * (wide * b);
            let share = (wide / half.z).min(1.0);
            let uv = [
                shift + long * a / 1.9,
                from + band * (0.5 + 0.5 * b * share),
            ];
            (at + turn * p, uv)
        });
    }
}

/// A round post from `foot` up, as thick there as at its top, with the grain along it.
fn post(parts: &mut Parts, foot: Vec3, lean: Quat, high: f32, (r0, r1): (f32, f32)) {
    let which = (foot.x * 3.7 + foot.z * 5.3).rem_euclid(3.0);
    parts.sheet(12, 3, |u, k| {
        // The last bit of it is its worn head.
        let (y, r) = match k {
            k if k < 0.4 => (0.0, r0),
            k if k < 0.8 => (high - 0.025, r1),
            _ => (high, r1 * 0.62),
        };
        let turn = u * TAU;
        let p = v(turn.cos() * r, y, -turn.sin() * r);
        (foot + lean * p, [which + y, u * r0 * TAU])
    });
    let top = foot + lean * v(0.0, high, 0.0);
    parts.sheet(12, 1, |u, k| {
        let r = r1 * 0.62 * (1.0 - k) + 0.0005;
        let turn = u * TAU;
        let p = v(turn.cos() * r, 0.0, -turn.sin() * r);
        (top + lean * p, [which + p.x, p.z])
    });
}

/// Builds the jetty, the lighthouse and the painters' bridge.
pub fn build(set: &mut Set<'_>) {
    jetty(set);
    rock(set);
    stairs(set);
    tower(set);
    bridge(set);
}

fn jetty(set: &mut Set<'_>) {
    let (x0, x1, end) = JETTY;
    let mut deck = Parts::new();
    let rows = ((EDGE - end) / (PLANK + GAP)) as u32;
    let pitch = (EDGE - end) / rows as f32;
    for k in 0..rows {
        let n = k as f32;
        let z = EDGE - (n + 0.5) * pitch;
        // Nobody sawed them all alike.
        let long = x1 - x0 + 0.05 * (n * 2.3).sin();
        let turn = Quat::from_rotation_y(0.006 * (n * 1.7).sin());
        plank(
            &mut deck,
            v(long, 0.045, pitch - GAP),
            v(
                (x0 + x1) * 0.5 + 0.02 * (n * 3.1).cos(),
                -0.0225 + 0.003 * (n * 5.3).sin(),
                z,
            ),
            turn,
            k,
        );
    }
    let skin = set.skins.jetty;
    set.put(deck, skin, "jetty");
    let mut under = Parts::new();
    for x in [x0 + 0.25, x1 - 0.25] {
        under.cuboid(
            v(0.14, 0.2, EDGE - end - 0.1),
            v(x, -0.15, (EDGE + end) * 0.5),
            Quat::IDENTITY,
        );
    }
    let mut iron = Parts::new();
    let mut z = EDGE - 0.6;
    let mut k = 0_u32;
    while z > end {
        for side in [x0 + 0.02, x1 - 0.02] {
            let high = 0.86 + 0.1 * (f32::from(k as u8) * 2.1).sin();
            let lean = Quat::from_rotation_z(0.03 * (z * 3.0 + side).sin());
            // At the root the posts leave room for the steps.
            let top = if k.is_multiple_of(2) { high } else { -0.05 };
            let long = top - FLOOR;
            post(&mut under, v(side, FLOOR, z), lean, long, (0.085, 0.078));
            if k.is_multiple_of(2) {
                // Cast-iron piling hoop near the head of each tall bollard post.
                let band = v(side, FLOOR, z) + lean * v(0.0, long - 0.11, 0.0);
                iron.ring(band, lean * Vec3::Y, 0.080, 0.011);
                // Horned mooring cleat on the boat-side tall posts.
                if side > (x0 + x1) * 0.5 && z < 6.0 {
                    let cleat = v(side, FLOOR, z) + lean * v(0.095, long - 0.28, 0.0);
                    iron.cuboid(v(0.04, 0.05, 0.06), cleat, lean)
                        .rod(
                            cleat + lean * v(0.03, 0.0, -0.14),
                            cleat + lean * v(0.03, 0.0, 0.14),
                            0.014,
                            8,
                        );
                }
            }
        }
        under.cuboid(
            v(x1 - x0, 0.14, 0.1),
            v((x0 + x1) * 0.5, -0.3, z),
            Quat::IDENTITY,
        );
        // Diagonal timber cross-brace under each jetty bent down to the tank floor.
        let (a, b) = (v(x0 + 0.12, -0.32, z), v(x1 - 0.12, FLOOR + 0.14, z));
        under.rod(a, b, 0.038, 6);
        z -= 1.55;
        k += 1;
    }
    // Slats down to the tank floor (no floating gap), with a horizontal ledger rail.
    let slat_h = -FLOOR - 0.16;
    let slat_y = FLOOR + slat_h * 0.5;
    for side in [x0 + 0.06, x1 - 0.06] {
        under.cuboid(
            v(0.05, 0.07, EDGE - end - 1.7),
            v(side, FLOOR + 0.22, (EDGE - 1.7 + end) * 0.5),
            Quat::IDENTITY,
        );
        let mut z = EDGE - 1.8;
        while z > end {
            under.cuboid(v(0.03, slat_h, 0.12), v(side, slat_y, z), Quat::IDENTITY);
            z -= 0.27;
        }
    }
    let mut x = x0 + 0.2;
    while x < x1 {
        under.cuboid(
            v(0.12, slat_h, 0.03),
            v(x, slat_y, end + 0.08),
            Quat::IDENTITY,
        );
        x += 0.27;
    }
    let timber = set.skins.timber;
    set.trim(under, timber, "jetty-posts");
    let metal = set.skins.iron;
    set.trim(iron, metal, "jetty-iron");
    set.colliders
        .push(Collider::aabb(v(x0, FLOOR, end), v(x1, 0.0, EDGE + 0.1)));
}

/// The rock of plaster it stands on.
fn rock(set: &mut Set<'_>) {
    let r = STAIR.1 + 0.02;
    let mut rock = Parts::new();
    // Round the square, its corners broken, never further out than the boat allows.
    rock.sheet(72, 7, |a, b| {
        let turn = -a * TAU;
        let (s, c) = turn.sin_cos();
        let reach = r / c.abs().max(s.abs());
        let reach = reach.min(r * 1.27);
        let y = FLOOR + (-0.06 - FLOOR) * b;
        let rough = (turn * 9.0).sin() * (y * 7.0).cos() + (turn * 23.0 + y * 5.0).sin() * 0.6;
        let foot = 0.12 * (1.0 - b) * (turn * 5.0).cos();
        let inward =
            0.07 + 0.05 * rough + foot.max(0.0) * 0.4 + 0.10 * (b * std::f32::consts::PI).sin();
        let reach = reach - inward.max(0.0);
        let p = TOWER + v(c * reach, y, s * reach);
        (p, [a * 9.0 * 2.2, y])
    });
    let skin = set.skins.rock;
    set.put(rock, skin, "rock");
    let (lo, hi) = (
        TOWER - v(r - 0.02, 0.0, r - 0.02),
        TOWER + v(r - 0.02, 0.0, r - 0.02),
    );
    set.colliders
        .push(Collider::aabb(lo.with_y(FLOOR - 0.1), hi.with_y(0.0)));
    // Its top is planked like the jetty.
    let mut deck = Parts::new();
    let rows = (2.0 * r / (PLANK + GAP)) as u32;
    let pitch = 2.0 * r / rows as f32;
    for k in 0..rows {
        let z = TOWER.z + r - (k as f32 + 0.5) * pitch;
        plank(
            &mut deck,
            v(2.0 * r - 0.03, 0.045, pitch - GAP),
            v(TOWER.x, -0.0225, z),
            Quat::IDENTITY,
            k + 7,
        );
    }
    let skin = set.skins.jetty;
    set.put(deck, skin, "jetty");
}

/// The middle of tread `step` of flight `flight`, the way up it, and its height.
pub fn tread(flight: usize, step: u8) -> (Vec3, Vec3) {
    let (inner, outer) = STAIR;
    let mid = (inner + outer) * 0.5;
    let k = (f32::from(step) + 0.5) / f32::from(STEPS - 1);
    let y = LANDINGS[flight]
        + (LANDINGS[flight + 1] - LANDINGS[flight]) * f32::from(step + 1) / f32::from(STEPS);
    let run = -inner + 2.0 * inner * k;
    let (at, way) = match flight {
        0 => (v(run, y, mid), Vec3::X),
        1 => (v(mid, y, -run), Vec3::NEG_Z),
        _ => (v(-run, y, -mid), Vec3::NEG_X),
    };
    (TOWER + at, way)
}

/// Heading of a flight that goes along `way`.
fn heading(way: Vec3) -> Quat {
    Quat::from_rotation_y((-way.z).atan2(way.x) - FRAC_PI_2)
}

/// What one walks on up a flight from `foot`, the edge of its first tread, to `top`, that of the landing: a
/// slope over the edges of the treads, and not to be seen. From a stand with the toes against a step nobody
/// gets going.
fn slope(set: &mut Set<'_>, foot: Vec3, top: Vec3, way: Vec3) {
    let rise = LANDINGS[1] / f32::from(STEPS);
    // The first step is steep, for its slope to be no longer than the toes of whoever goes by.
    let start = foot - way * (rise * 1.2) - Vec3::Y * rise;
    for (a, b) in [(start, foot), (foot, top)] {
        let pitch = (b - a).normalize_or(way).y.asin();
        let rotation = heading(way) * Quat::from_rotation_x(pitch);
        let up = rotation * Vec3::Y;
        set.colliders.push(Collider::Box {
            center: (a + b) * 0.5 - up * 0.08,
            half_extents: v((STAIR.1 - STAIR.0) * 0.5, 0.08, (b - a).length() * 0.5),
            rotation,
        });
    }
}

fn stairs(set: &mut Set<'_>) {
    let (inner, outer) = STAIR;
    let wide = outer - inner;
    let deep = 2.0 * inner / f32::from(STEPS - 1);
    let mut treads = Parts::new();
    let mut posts = Parts::new();
    let mut which = 40;
    for flight in 0..3_usize {
        for step in 0..STEPS - 1 {
            let (at, way) = tread(flight, step);
            let turn = heading(way);
            // Two planks to a tread, across the flight.
            for side in [-1.0_f32, 1.0] {
                let p = at + way * (side * deep * 0.25) - Vec3::Y * 0.0225;
                plank(
                    &mut treads,
                    v(wide - 0.02, 0.045, deep * 0.5 - GAP),
                    p,
                    turn,
                    which,
                );
                which += 1;
            }
            let size = (turn * v(wide, 0.0, deep)).abs();
            set.colliders
                .push(Collider::cuboid(at - Vec3::Y * 0.05, size.with_y(0.1)));
            // The posts of the jetty, thinner with every step.
            let climb = (flight as f32 * 7.0 + f32::from(step)) / 21.0;
            let out = Vec3::Y.cross(way) * -(wide * 0.5 - 0.05);
            let girth = 0.055 * (1.0 - climb) + 0.02 * climb;
            let high = 0.98;
            let foot = at + out - Vec3::Y * 0.12;
            let thick = (girth, girth * 0.92);
            post(&mut posts, foot, Quat::IDENTITY, high + 0.12, thick);
        }
        let ((first, way), (last, _)) = (tread(flight, 0), tread(flight, STEPS - 2));
        let top = (last + way * (deep * 0.5)).with_y(LANDINGS[flight + 1]);
        slope(set, first - way * (deep * 0.5), top, way);
        // Stringers under both ends of the treads.
        let (a, way) = tread(flight, 0);
        let (b, _) = tread(flight, STEPS - 2);
        for side in [-1.0_f32, 1.0] {
            let off = Vec3::Y.cross(way) * (side * (wide * 0.5 - 0.09)) - Vec3::Y * 0.17;
            let (a, b) = (a + off - way * deep * 0.6, b + off + way * deep * 0.6);
            let along = (b - a).normalize_or(Vec3::X);
            let rise = along.y.asin();
            let turn = heading(way) * Quat::from_rotation_x(rise);
            posts.cuboid(v(0.06, 0.2, (b - a).length()), (a + b) * 0.5, turn);
        }
    }
    // The landings: jetty again, a square of it at every corner.
    let mid = (inner + outer) * 0.5;
    for (index, (sx, sz)) in [(1.0_f32, 1.0_f32), (1.0, -1.0), (-1.0, -1.0)]
        .into_iter()
        .enumerate()
    {
        let y = LANDINGS[index + 1];
        let at = TOWER + v(sx * mid, y, sz * mid);
        for k in 0..5_u8 {
            let off = (f32::from(k) - 2.0) * (wide / 5.0);
            let p = at + v(0.0, -0.0225, off);
            plank(
                &mut treads,
                v(wide, 0.045, wide / 5.0 - GAP),
                p,
                Quat::IDENTITY,
                which,
            );
            which += 1;
        }
        set.colliders
            .push(Collider::cuboid(at - Vec3::Y * 0.06, v(wide, 0.12, wide)));
        posts
            .cuboid(
                v(wide, 0.12, 0.08),
                at + v(0.0, -0.11, -sz * 0.45),
                Quat::IDENTITY,
            )
            .cuboid(
                v(wide, 0.12, 0.08),
                at + v(0.0, -0.11, sz * 0.45),
                Quat::IDENTITY,
            );
        // A strut down to the tower, so that it does not hang in the air.
        for k in [-0.35_f32, 0.35] {
            let (a, b) = (
                TOWER + v(sx * 0.95, y - 1.5, sz * 0.95 + k * 0.3),
                at + v(sx * 0.35, -0.12, k),
            );
            let lean = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y));
            post(&mut posts, a, lean, (b - a).length(), (0.045, 0.045));
        }
    }
    rail::shafts(set, &mut treads);
    rail::mouth(set);
    let skin = set.skins.jetty;
    set.put(treads, skin, "jetty");
    rails(set, &mut posts);
    let timber = set.skins.timber;
    set.trim(posts, timber, "stair-posts");
}

/// Ropes from post to post, and what stops one falling off: everywhere but where the boat lies.
fn rails(set: &mut Set<'_>, posts: &mut Parts) {
    let out = STAIR.1 - 0.05;
    let mut rope = Parts::new();
    let mut run = |line: &[Vec3]| {
        for level in [0.93, 0.5] {
            let points: Vec<Vec3> = line
                .windows(2)
                .flat_map(|w| {
                    let sag = (w[1] - w[0]).length() * 0.03;
                    [
                        w[0] + Vec3::Y * level,
                        (w[0] + w[1]) * 0.5 + Vec3::Y * (level - sag),
                    ]
                })
                .chain(line.last().map(|p| *p + Vec3::Y * level))
                .collect();
            rope.bent(&points, 0.014, 6);
        }
    };
    let edge = |flight: usize, step: u8| {
        let (at, way) = tread(flight, step);
        at + Vec3::Y.cross(way) * -(STAIR.1 - STAIR.0) * 0.5 + Vec3::Y.cross(way) * 0.05
    };
    let corner = |sx: f32, sz: f32, y: f32| TOWER + v(sx * out, y, sz * out);
    let mut line = vec![corner(-0.62, 1.0, LANDINGS[0])];
    for flight in 0..3_usize {
        line.extend((0..STEPS - 1).map(|step| edge(flight, step)));
        let (sx, sz) = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)][flight];
        line.push(corner(sx, sz, LANDINGS[flight + 1]));
    }
    run(&line);
    for (sx, sz, landing) in [
        (-0.62, 1.0, 0),
        (1.0, 1.0, 1),
        (1.0, -1.0, 2),
        (-1.0, -1.0, 3),
    ] {
        let foot = corner(sx, sz, LANDINGS[landing] - 0.1);
        post(posts, foot, Quat::IDENTITY, 1.12, (0.047, 0.044));
    }
    for line in rail::inside(set, posts) {
        run(&line);
    }
    // The top landing is open to the west, and closed to the south, where it ends.
    let (a, b) = (
        corner(-1.0, -0.58, LANDINGS[3]),
        corner(-0.58, -0.58, LANDINGS[3]),
    );
    run(&[a, b]);
    for p in [a, b] {
        post(
            posts,
            p - Vec3::Y * 0.1,
            Quat::IDENTITY,
            1.12,
            (0.042, 0.039),
        );
    }
    // A short one at its foot for the boat, with the rope's last turns still round it.
    let foot = MOORINGS[0].with_y(-0.1);
    post(posts, foot, Quat::IDENTITY, 0.62, (0.062, 0.058));
    for (k, at) in MOORINGS.into_iter().enumerate() {
        let wide = if k == 0 { 0.068 } else { 0.052 };
        for turn in 0..3_u8 {
            let y = 0.026 * (f32::from(turn) - 1.0);
            rope.ring(at + Vec3::Y * y, Vec3::Y, wide, 0.013);
        }
    }
    let hemp = StandardMaterial::from_hex(0xa98d5e)
        .with_roughness(0.9)
        .with_rim(0.0);
    set.trim(rope, hemp, "flat-stair-rope");
    // Solid: along every flight, and round the landings.
    let r = STAIR.1;
    let mut wall = |a: Vec3, b: Vec3| set.colliders.push(Collider::aabb(TOWER + a, TOWER + b));
    let t = 0.05;
    // No higher than the rope: what comes to lie on it does lie on it.
    let up = 0.97;
    for step in 0..4_u8 {
        let k = f32::from(step);
        let (z0, z1) = (-1.5 + 0.75 * k, -1.5 + 0.75 * (k + 1.0));
        let (y0, y1) = (0.35 * k, 0.35 * (k + 1.0) + up);
        wall(v(z0, y0, r - t), v(z1, y1, r));
        wall(v(r - t, y0 + 1.4, -z1), v(r, y1 + 1.4, -z0));
        wall(v(-z1, y0 + 2.8, -r), v(-z0, y1 + 2.8, -r + t));
    }
    wall(v(1.5, 1.4, r - t), v(r, 1.4 + up, r));
    wall(v(r - t, 1.4, 1.5), v(r, 1.4 + up, r));
    wall(v(r - t, 2.8, -r), v(r, 2.8 + up, -1.5));
    wall(v(1.5, 2.8, -r), v(r, 2.8 + up, -r + t));
    wall(v(-r, 4.2, -r), v(-1.5, 4.2 + up, -r + t));
    wall(v(-r, 4.2, -1.5), v(-1.45, 4.2 + up, -1.5 + t));
}

/// The bridge the painters of the sky stood on, on its ropes.
fn bridge(set: &mut Set<'_>) {
    let mut deck = Parts::new();
    let rows = 6_u8;
    for k in 0..rows {
        let pitch = BRIDGE_SIZE.z / f32::from(rows);
        let z = BRIDGE.z + (f32::from(k) + 0.5) * pitch - BRIDGE_SIZE.z * 0.5;
        plank(
            &mut deck,
            v(BRIDGE_SIZE.x, 0.05, pitch - GAP),
            v(BRIDGE.x, BRIDGE.y - 0.025, z),
            Quat::IDENTITY,
            u32::from(k) + 90,
        );
    }
    let skin = set.skins.jetty;
    set.trim(deck, skin, "bridge");
    set.colliders
        .push(Collider::cuboid(BRIDGE - Vec3::Y * 0.07, BRIDGE_SIZE));
    let mut iron = Parts::new();
    let (hx, hz) = (BRIDGE_SIZE.x * 0.5, BRIDGE_SIZE.z * 0.5);
    for x in [-hx + 0.1, hx - 0.1] {
        iron.cuboid(
            v(0.09, 0.1, BRIDGE_SIZE.z),
            BRIDGE + v(x, -0.1, 0.0),
            Quat::IDENTITY,
        );
        for z in [-hz + 0.06, hz - 0.06] {
            let bot = BRIDGE + v(x, -0.1, z);
            let top = v(BRIDGE.x + x, 8.5, BRIDGE.z + z * 0.4);
            iron.rod(bot, top, 0.014, 6);
            // Iron corner stanchion post & rigging turnbuckle sleeve.
            iron.rod(bot, BRIDGE + v(x, 1.04, z), 0.020, 8);
            let tb = bot.lerp(top, 0.34);
            iron.rod(tb - Vec3::Y * 0.14, tb + Vec3::Y * 0.14, 0.028, 8);
        }
        for y in [0.5, 1.0] {
            iron.rod(BRIDGE + v(x, y, -hz), BRIDGE + v(x, y, hz), 0.016, 6);
        }
        // Diagonal side sway-brace between stanchions.
        iron.rod(
            BRIDGE + v(x, 0.02, -hz + 0.06),
            BRIDGE + v(x, 0.98, hz - 0.06),
            0.011,
            6,
        );
    }
    // Under-deck transverse iron tie-straps.
    for z in [-hz + 0.08, hz - 0.08] {
        iron.cuboid(
            v(BRIDGE_SIZE.x - 0.12, 0.05, 0.06),
            BRIDGE + v(0.0, -0.11, z),
            Quat::IDENTITY,
        );
    }
    let metal = set.skins.iron;
    set.trim(iron, metal, "bridge-iron");
    for x in [-hx - 0.02, hx - 0.03] {
        let at = BRIDGE + v(x, 0.0, -hz);
        set.colliders
            .push(Collider::aabb(at, at + v(0.05, 1.1, BRIDGE_SIZE.z)));
    }
}
