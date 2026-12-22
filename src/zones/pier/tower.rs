//! The jetty, and what its planks turn into: the first landing of the lighthouse is still jetty, and
//! from there every plank lies a step higher than the last, round the tower and up to the gallery. The
//! posts of the jetty go up with them and get thinner until they are banisters.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::plan::{BRIDGE, BRIDGE_SIZE, EDGE, FLOOR, GIRTH, JETTY, LANDINGS, LANTERN, MOORING, STAIR, TOWER};
use super::shell::Set;
use crate::interact::kit::Parts;
use crate::zone::Collider;

/// Steps of one flight.
const STEPS: u8 = 8;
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
            let uv = [shift + long * a / 1.9, from + band * (0.5 + 0.5 * b * share)];
            (at + turn * p, uv)
        });
    }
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
            v((x0 + x1) * 0.5 + 0.02 * (n * 3.1).cos(), -0.0225 + 0.003 * (n * 5.3).sin(), z),
            turn,
            k,
        );
    }
    let skin = set.skins.jetty;
    set.put(deck, skin, "jetty");
    let mut under = Parts::new();
    for x in [x0 + 0.25, x1 - 0.25] {
        under.cuboid(v(0.14, 0.2, EDGE - end - 0.1), v(x, -0.15, (EDGE + end) * 0.5), Quat::IDENTITY);
    }
    let mut z = EDGE - 0.6;
    let mut k = 0_u32;
    while z > end {
        for side in [x0 + 0.02, x1 - 0.02] {
            let high = 0.86 + 0.1 * (f32::from(k as u8) * 2.1).sin();
            let lean = Quat::from_rotation_z(0.03 * (z * 3.0 + side).sin());
            // At the root the posts leave room for the steps.
            let top = if k.is_multiple_of(2) { high } else { -0.05 };
            let long = top - FLOOR;
            under.turned(
                &[(0.001, 0.0), (0.085, 0.0), (0.078, long - 0.03), (0.06, long), (0.001, long + 0.005)],
                12,
                v(side, FLOOR, z),
                lean,
            );
        }
        under.cuboid(v(x1 - x0, 0.14, 0.1), v((x0 + x1) * 0.5, -0.3, z), Quat::IDENTITY);
        z -= 1.55;
        k += 1;
    }
    // Slats down to the bottom: nothing rolls under it.
    for side in [x0 + 0.06, x1 - 0.06] {
        let mut z = EDGE - 1.8;
        while z > end {
            under.cuboid(v(0.03, -FLOOR - 0.2, 0.12), v(side, (FLOOR - 0.1) * 0.5, z), Quat::IDENTITY);
            z -= 0.27;
        }
    }
    let mut x = x0 + 0.2;
    while x < x1 {
        under.cuboid(v(0.12, -FLOOR - 0.2, 0.03), v(x, (FLOOR - 0.1) * 0.5, end + 0.08), Quat::IDENTITY);
        x += 0.27;
    }
    let timber = set.skins.timber;
    set.trim(under, timber, "jetty-posts");
    set.colliders.push(Collider::aabb(v(x0, FLOOR, end), v(x1, 0.0, EDGE + 0.1)));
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
        let inward = 0.07 + 0.05 * rough + foot.max(0.0) * 0.4 + 0.10 * (b * std::f32::consts::PI).sin();
        let reach = reach - inward.max(0.0);
        let p = TOWER + v(c * reach, y, s * reach);
        (p, [a * 9.0 * 2.2, y])
    });
    let skin = set.skins.rock;
    set.put(rock, skin, "rock");
    let (lo, hi) = (TOWER - v(r - 0.02, 0.0, r - 0.02), TOWER + v(r - 0.02, 0.0, r - 0.02));
    set.colliders.push(Collider::aabb(lo.with_y(FLOOR - 0.1), hi.with_y(0.0)));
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
fn tread(flight: usize, step: u8) -> (Vec3, Vec3) {
    let (inner, outer) = STAIR;
    let mid = (inner + outer) * 0.5;
    let k = (f32::from(step) + 0.5) / f32::from(STEPS - 1);
    let y = LANDINGS[flight] + (LANDINGS[flight + 1] - LANDINGS[flight]) * f32::from(step + 1) / f32::from(STEPS);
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
                plank(&mut treads, v(wide - 0.02, 0.045, deep * 0.5 - GAP), p, turn, which);
                which += 1;
            }
            let size = (turn * v(wide, 0.0, deep)).abs();
            set.colliders.push(Collider::cuboid(at - Vec3::Y * 0.05, size.with_y(0.1)));
            // The posts of the jetty, thinner with every step.
            let climb = (flight as f32 * 7.0 + f32::from(step)) / 21.0;
            let out = Vec3::Y.cross(way) * -(wide * 0.5 - 0.05);
            let girth = 0.055 * (1.0 - climb) + 0.02 * climb;
            let high = 0.98;
            posts.turned(
                &[(0.001, -0.12), (girth, -0.12), (girth * 0.9, high - 0.03), (girth * 0.5, high), (0.001, high)],
                10,
                at + out,
                Quat::IDENTITY,
            );
        }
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
    for (index, (sx, sz)) in [(1.0_f32, 1.0_f32), (1.0, -1.0), (-1.0, -1.0)].into_iter().enumerate() {
        let y = LANDINGS[index + 1];
        let at = TOWER + v(sx * mid, y, sz * mid);
        for k in 0..5_u8 {
            let off = (f32::from(k) - 2.0) * (wide / 5.0);
            let p = at + v(0.0, -0.0225, off);
            plank(&mut treads, v(wide, 0.045, wide / 5.0 - GAP), p, Quat::IDENTITY, which);
            which += 1;
        }
        set.colliders.push(Collider::cuboid(at - Vec3::Y * 0.06, v(wide, 0.12, wide)));
        posts.cuboid(v(wide, 0.12, 0.08), at + v(0.0, -0.11, -sz * 0.45), Quat::IDENTITY)
            .cuboid(v(wide, 0.12, 0.08), at + v(0.0, -0.11, sz * 0.45), Quat::IDENTITY);
        // A strut down to the tower, so that it does not hang in the air.
        for k in [-0.35_f32, 0.35] {
            posts.rod(at + v(sx * 0.35, -0.15, k), TOWER + v(sx * 0.95, y - 1.5, sz * 0.95 + k * 0.3), 0.045, 8);
        }
    }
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
                    [w[0] + Vec3::Y * level, (w[0] + w[1]) * 0.5 + Vec3::Y * (level - sag)]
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
    for (sx, sz, landing) in [(-0.62, 1.0, 0), (1.0, 1.0, 1), (1.0, -1.0, 2), (-1.0, -1.0, 3)] {
        posts.rod(corner(sx, sz, LANDINGS[landing] - 0.1), corner(sx, sz, LANDINGS[landing] + 1.02), 0.045, 10);
    }
    // The top landing is open to the west, and closed to the south, where it ends.
    let (a, b) = (corner(-1.0, -0.58, LANDINGS[3]), corner(-0.58, -0.58, LANDINGS[3]));
    run(&[a, b]);
    for p in [a, b] {
        posts.rod(p - Vec3::Y * 0.1, p + Vec3::Y * 1.02, 0.04, 10);
    }
    let hemp = StandardMaterial::from_hex(0xa98d5e).with_roughness(0.9).with_rim(0.0);
    set.trim(rope, hemp, "flat-stair-rope");
    // Solid: along every flight, and round the landings.
    let r = STAIR.1;
    let mut wall = |a: Vec3, b: Vec3| set.colliders.push(Collider::aabb(TOWER + a, TOWER + b));
    let t = 0.05;
    let up = 1.1;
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

/// How thick the tower is at height `y`.
pub fn girth(y: f32) -> f32 {
    let k = (y / 5.6).clamp(0.0, 1.0);
    // A little hollow, as they are.
    GIRTH.0 + (GIRTH.1 - GIRTH.0) * (1.0 - (1.0 - k) * (1.0 - k)) * 0.9 + (GIRTH.1 - GIRTH.0) * 0.1 * k
}

fn tower(set: &mut Set<'_>) {
    let bands = 5_u8;
    let top = 5.75;
    let mut parts = [Parts::new(), Parts::new()];
    for band in 0..bands {
        let (a, b) = (top * f32::from(band) / f32::from(bands), top * f32::from(band + 1) / f32::from(bands));
        parts[usize::from(band % 2)].sheet(48, 4, |u, k| {
            let y = a + (b - a) * k;
            let r = girth(y);
            let turn = u * TAU;
            let p = TOWER + v(turn.cos() * r, y, -turn.sin() * r);
            (p, [u * 9.0, -y])
        });
    }
    let [white, red] = parts;
    let skin = set.skins.tower;
    set.put(white, skin, "tower-white");
    set.put(red, skin.with_color_hex(0xb03a2a), "tower-red");
    set.colliders.push(Collider::cylinder(TOWER.with_y(FLOOR), 1.38, 14.5));

    // The gallery and the lantern room.
    let mut iron = Parts::new();
    let base = v(TOWER.x, top, TOWER.z);
    iron.turned(
        &[(0.9, -0.3), (1.02, -0.26), (1.35, -0.06), (1.42, -0.04), (1.42, 0.03), (0.8, 0.04)],
        40,
        base,
        Quat::IDENTITY,
    );
    for k in 0..16_u8 {
        let a = f32::from(k) / 16.0 * TAU;
        let p = base + v(a.cos() * 1.36, 0.0, a.sin() * 1.36);
        iron.rod(p, p + Vec3::Y * 0.62, 0.014, 6);
    }
    iron.ring(base + Vec3::Y * 0.62, Vec3::Y, 1.36, 0.02).ring(base + Vec3::Y * 0.33, Vec3::Y, 1.36, 0.011);
    for k in 0..8_u8 {
        let a = (f32::from(k) + 0.5) / 8.0 * TAU;
        let p = base + v(a.cos() * 0.72, 0.03, a.sin() * 0.72);
        iron.cuboid(v(0.05, 1.45, 0.05), p + Vec3::Y * 0.72, Quat::from_rotation_y(-a));
    }
    iron.turned(
        &[(0.001, 1.44), (0.84, 1.44), (0.86, 1.5), (0.62, 1.68), (0.3, 1.95), (0.1, 2.1), (0.12, 2.2), (0.001, 2.32)],
        40,
        base,
        Quat::IDENTITY,
    );
    let metal = set.skins.iron.with_color_hex(0x8a8f8c);
    set.trim(iron, metal, "lantern-room");

    // Where the sea has stood: a line at every landing, washed out above and green below.
    let mut stain = Parts::new();
    let mut salt = Parts::new();
    for (index, landing) in LANDINGS.iter().enumerate() {
        let n = index as f32;
        let line = |turn: f32, k: f32| {
            let ragged = 0.02 * (turn * 4.0 + n).sin() + 0.018 * (turn * 11.0 + 2.0 * n).sin() + 0.012 * (turn * 26.0).sin();
            let y = landing + 0.62 - k * (0.08 + ragged);
            let r = girth(y) + 0.004;
            TOWER + v(turn.cos() * r, y, -turn.sin() * r)
        };
        stain.sheet(64, 1, |u, k| (line(u * TAU, 1.0 - k), [u * 9.0, k * 0.08]));
        salt.sheet(64, 1, |u, k| (line(u * TAU, 0.2 * (1.0 - k)) + Vec3::Y * 0.02, [u * 9.0, k * 0.03]));
    }
    set.trim(stain, skin.with_color_hex(0x58604a), "waterline");
    set.trim(salt, skin.with_color_hex(0xe9e6da), "flat-waterline");
    // The bar the boat is made fast to: its ring runs up and down with the sea.
    let mut bar = Parts::new();
    bar.rod(MOORING.with_y(0.05), MOORING.with_y(5.1), 0.018, 8);
    for y in [0.2_f32, 1.8, 3.4, 5.0] {
        bar.rod(MOORING.with_y(y), v(TOWER.x - 0.98, y, TOWER.z - 0.2), 0.014, 6);
    }
    let iron = set.skins.iron;
    set.trim(bar, iron, "mooring-bar");

    // The door is paint, its lantern a cut-out nailed beside it.
    let mut door = Parts::new();
    let face = |turn: f32, y: f32, off: f32| {
        let r = girth(y) + off;
        TOWER + v(turn.cos() * r, y, turn.sin() * r)
    };
    let side = std::f32::consts::PI * 0.75;
    door.sheet(10, 8, |a, b| {
        let turn = side + 0.62 - (a - 0.5) * 0.62;
        let arch = 1.0 - 0.16 * ((a - 0.5) * 2.0).powi(2);
        let y = 0.03 + 1.95 * b * arch;
        (face(turn, y, 0.012), [a * 0.9, y])
    });
    let painted = set.skins.tower.with_color_hex(0x3f5a56);
    set.trim(door, painted, "painted-door");
    let mut lantern = Parts::new();
    let out = (LANTERN - TOWER).with_y(0.0).normalize_or(Vec3::X);
    let turn = Quat::from_rotation_arc(Vec3::Z, out);
    lantern
        .cuboid(v(0.3, 0.06, 0.03), LANTERN - Vec3::Y * 0.24, turn)
        .cuboid(v(0.34, 0.05, 0.03), LANTERN + Vec3::Y * 0.2, turn)
        .cuboid(v(0.2, 0.08, 0.03), LANTERN + Vec3::Y * 0.27, turn)
        .cuboid(v(0.03, 0.4, 0.03), LANTERN + turn * v(-0.13, 0.0, 0.0), turn)
        .cuboid(v(0.03, 0.4, 0.03), LANTERN + turn * v(0.13, 0.0, 0.0), turn)
        .ring(LANTERN + Vec3::Y * 0.35, out, 0.05, 0.01)
        .rod(LANTERN - out * 0.3 + Vec3::Y * 0.4, LANTERN + Vec3::Y * 0.4, 0.013, 8);
    let mut pane = Parts::new();
    pane.cuboid(v(0.24, 0.36, 0.012), LANTERN - Vec3::Y * 0.02, turn);
    let glass = set.skins.tower.with_color_hex(0xf2cf74);
    set.trim(pane, glass, "painted-lantern");
    let iron = set.skins.iron;
    set.trim(lantern, iron, "painted-lantern");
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
    set.colliders.push(Collider::cuboid(BRIDGE - Vec3::Y * 0.07, BRIDGE_SIZE));
    let mut iron = Parts::new();
    let (hx, hz) = (BRIDGE_SIZE.x * 0.5, BRIDGE_SIZE.z * 0.5);
    for x in [-hx + 0.1, hx - 0.1] {
        iron.cuboid(v(0.09, 0.1, BRIDGE_SIZE.z), BRIDGE + v(x, -0.1, 0.0), Quat::IDENTITY);
        for z in [-hz + 0.06, hz - 0.06] {
            iron.rod(BRIDGE + v(x, -0.1, z), v(BRIDGE.x + x, 8.5, BRIDGE.z + z * 0.4), 0.014, 6);
        }
        for y in [0.5, 1.0] {
            iron.rod(BRIDGE + v(x, y, -hz), BRIDGE + v(x, y, hz), 0.016, 6);
        }
    }
    let metal = set.skins.iron;
    set.trim(iron, metal, "bridge-iron");
    for x in [-hx - 0.02, hx - 0.03] {
        let at = BRIDGE + v(x, 0.0, -hz);
        set.colliders.push(Collider::aabb(at, at + v(0.05, 1.1, BRIDGE_SIZE.z)));
    }
}
