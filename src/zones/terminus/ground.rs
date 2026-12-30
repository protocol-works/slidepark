//! The round of setts beyond the landing, its rim, and what keeps everybody on it.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::plan::{BRINK, BUOY, END, KERB, LID, MIDDLE, ROUND, STRIP};
use super::set::Set;
use crate::interact::kit::Parts;
use crate::zone::Collider;

/// How wide a course of setts is, half of what their picture shows.
const COURSE: f32 = 0.95;
/// Where the landing lies over the round, it has to be a little higher.
const UNDER: f32 = -0.012;

pub fn build(set: &mut Set<'_>) {
    let node = {
        let mut parts = Parts::new();
        parts.add(&courses(), Mat4::IDENTITY);
        set.put(parts, set.skins.setts, "terminus-setts", 0)
    };
    set.shadowless(node);
    rim(set);
    plate(set);
    floors(set);
    fences(set);
    railing(set);
    peg(set);
}

/// How far they go on under the edge of the landing.
const LAPS: f32 = 0.03;

/// A corner of a field of setts, and where that is in their picture.
#[derive(Clone, Copy)]
struct Corner {
    at: Vec3,
    uv: Vec2,
}

/// What is left of `field` where `inside` is not negative.
fn cut(field: &[Corner], inside: impl Fn(Vec3) -> f32) -> Vec<Corner> {
    let mut left = Vec::with_capacity(field.len() + 1);
    for (k, from) in field.iter().enumerate() {
        let to = &field[(k + 1) % field.len()];
        let (a, b) = (inside(from.at), inside(to.at));
        if a >= 0.0 {
            left.push(*from);
        }
        if (a >= 0.0) != (b >= 0.0) {
            let t = a / (a - b);
            left.push(Corner {
                at: from.at.lerp(to.at, t),
                uv: from.uv.lerp(to.uv, t),
            });
        }
    }
    left
}

/// Lays `field`, trodden a little hollow here and there.
fn fan(mesh: &mut MeshData, field: &[Corner]) {
    if field.len() < 3 {
        return;
    }
    let base = mesh.vertices.len() as u16;
    for Corner { at, uv } in field {
        let lies = 0.006 * ((at.x * 1.3).sin() * (at.z * 0.9).cos() - 1.0);
        let tilt = Vec3::new(0.012 * (at.x * 1.3).cos(), 1.0, 0.009 * (at.z * 0.9).sin());
        mesh.vertices.push(Vertex::new(
            at.with_y(UNDER + lies).to_array(),
            tilt.normalize().to_array(),
            uv.to_array(),
        ));
    }
    for k in 1..field.len() as u16 - 1 {
        mesh.indices.extend([base, base + k, base + k + 1]);
    }
}

/// Setts in rings round the middle, each course laid to its own round.
fn courses() -> MeshData {
    const SECTORS: u16 = 96;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let rings = ((ROUND - 0.4) / COURSE).ceil() as u16;
    for ring in 0..rings {
        let low = f32::from(ring) * COURSE;
        let high = (low + COURSE).min(ROUND - 0.4);
        let repeats = (TAU * (low + high) * 0.5 / 1.9).round().max(1.0);
        let corner = |k: u16, r: f32| {
            let turn = f32::from(k) / f32::from(SECTORS);
            let way = Vec2::from_angle(turn * TAU);
            Corner {
                at: MIDDLE + Vec3::new(way.x, 0.0, way.y) * r,
                uv: Vec2::new(turn * repeats, r / 1.9),
            }
        };
        for k in 0..SECTORS {
            let field = [
                corner(k, low),
                corner(k + 1, low),
                corner(k + 1, high),
                corner(k, high),
            ];
            // The landing is laid over it: where both are, one would come through the other.
            let edge = STRIP.0 + LAPS;
            fan(&mut mesh, &cut(&field, |at| edge - at.x));
            let rest = cut(&field, |at| at.x - edge);
            fan(&mut mesh, &cut(&rest, |at| at.z - STRIP.2 + LAPS));
        }
    }
    mesh
}

/// Dressed stones round the edge, and the wall they lie on, down into the cloud.
fn rim(set: &mut Set<'_>) {
    const STONES: u32 = 72;
    let mut parts = Parts::new();
    for k in 0..STONES {
        let angle = |k: f32| k / STONES as f32 * TAU;
        let (a, b) = (angle(k as f32 + 0.012), angle(k as f32 + 0.988));
        let at = |a: f32, r: f32| MIDDLE + Vec3::new(a.cos(), 0.0, a.sin()) * r;
        // Not where the landing lies over the round.
        let (from, to) = (at(a, ROUND - 0.2), at(b, ROUND - 0.2));
        let over = |p: Vec3| p.x > KERB - 0.5 || p.x > STRIP.0 - 0.05 && p.z < STRIP.2 + 0.05;
        if over(from) || over(to) {
            continue;
        }
        let ring = [
            at(a, ROUND - 0.42),
            at(b, ROUND - 0.42),
            at(b, ROUND),
            at(a, ROUND),
        ];
        let top = 0.002 + 0.006 * (k as f32 * 2.7).sin();
        super::set::hewn(
            &mut parts,
            ring.map(|p| p.with_y(top)),
            ring.map(|p| p.with_y(-0.34)),
        );
    }
    border(&mut parts);
    let kerb = set.skins.kerb;
    set.put(parts, kerb, "terminus-rim", 0);
    let mut wall = Parts::new();
    wall.sheet(96, 1, |u, v| {
        let a = -u * TAU;
        let r = ROUND - 0.12 - 1.6 * v * v;
        let at = MIDDLE + Vec3::new(a.cos() * r, -0.3 - 5.0 * v, a.sin() * r);
        (at, [u * TAU * ROUND, v * 5.0])
    });
    // Nobody has washed it, and what falls through the panes does not show on it.
    let grimy = kerb.with_color_hex(0x4a4a52);
    set.lit(wall, grimy, "terminus-wall", 0);
}

/// A course of dressed stones where the setts of the round meet those of the landing, which are laid the
/// other way.
fn border(parts: &mut Parts) {
    const WIDE: f32 = 0.30;
    const LONG: f32 = 0.92;
    let (west, _, south) = STRIP;
    let reach = |off: f32| (ROUND * ROUND - off * off).max(0.0).sqrt() - 0.10;
    let along = [
        (
            Vec3::new(west, 0.0, MIDDLE.z - reach(west - MIDDLE.x)),
            Vec3::new(west, 0.0, south + WIDE * 0.5),
        ),
        (
            Vec3::new(west + WIDE * 0.5, 0.0, south),
            Vec3::new(MIDDLE.x + reach(south - MIDDLE.z), 0.0, south),
        ),
    ];
    for (from, to) in along {
        let way = (to - from).normalize_or(Vec3::Z);
        let side = way.cross(Vec3::Y) * WIDE * 0.5;
        let count = (from.distance(to) / LONG).round().max(1.0);
        let step = (to - from) / count;
        for k in 0..count as u32 {
            let at = |t: f32| from + step * (k as f32 + t);
            let top = Vec3::Y * (0.008 + 0.003 * (k as f32 * 1.9).sin());
            let ring = [
                at(0.008) - side,
                at(0.992) - side,
                at(0.992) + side,
                at(0.008) + side,
            ];
            super::set::hewn(
                parts,
                ring.map(|p| p + top),
                ring.map(|p| p - Vec3::Y * 0.2),
            );
        }
    }
}

/// The cast plate in the middle, with the hours on it and nothing to tell them by.
fn plate(set: &mut Set<'_>) {
    let mut parts = Parts::new();
    let at = MIDDLE + Vec3::Y * -0.012;
    super::set::plate(
        &mut parts,
        &[
            (0.0, 0.0),
            (0.94, 0.0),
            (0.94, 0.012),
            (0.88, 0.022),
            (0.84, 0.014),
            (0.3, 0.014),
            (0.27, 0.022),
            (0.0, 0.026),
        ],
        48,
        at,
    );
    for k in 0..12 {
        let turn = Quat::from_rotation_y(k as f32 / 12.0 * TAU);
        let long = if k % 3 == 0 { 0.26 } else { 0.15 };
        parts.cuboid(
            Vec3::new(0.05, 0.012, long),
            at + turn * Vec3::new(0.0, 0.017, 0.66),
            turn,
        );
        // Cast-iron perimeter rivet bosses between the hour strokes.
        let mid = Quat::from_rotation_y((k as f32 + 0.5) / 12.0 * TAU);
        super::set::stud(&mut parts, at + mid * Vec3::new(0.0, 0.018, 0.88), 0.018);
    }
    let cast = (set.skins.black)
        .with_color_hex(0x5c625e)
        .with_roughness(0.66);
    set.lit(parts, cast, "terminus-plate", 0);
    // Round it the setts leave room for a floor of dressed stone, and a star of brass is let into that.
    let mut floor = Parts::new();
    floor.sheet(72, 4, |u, v| {
        let a = u * TAU;
        let (r, y) = match (v * 4.0).round() as u32 {
            0 => (0.60, 0.004),
            1 => (1.50, 0.004),
            2 => (2.46, 0.004),
            3 => (2.50, -0.006),
            _ => (2.50, -0.06),
        };
        let way = Vec3::new(a.cos(), 0.0, a.sin()) * r;
        (at + way + Vec3::Y * y, [way.x / 1.6, way.z / 1.6])
    });
    let slate = (set.skins.stone)
        .with_color_hex(0xdcdae2)
        .with_roughness(0.8);
    set.lit(floor, slate, "terminus-star-floor", 0);
    let mut star = Parts::new();
    for k in 0..16 {
        let a = k as f32 / 16.0 * TAU;
        let (long, wide) = match k {
            k if k % 4 == 0 => (2.35, 0.20),
            k if k % 2 == 0 => (1.72, 0.15),
            _ => (1.25, 0.085),
        };
        let way = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-way.z, 0.0, way.x) * wide;
        let y = Vec3::Y * (0.0052 + 0.0007 * (k % 4) as f32);
        let root = at + way * 0.34 + y;
        let ring = [
            at + way * 0.16 + y,
            root + side,
            at + way * long + y,
            root - side,
        ];
        super::set::hewn(&mut star, ring, ring.map(|p| p - Vec3::Y * 0.02));
    }
    for (r, thick) in [(1.02, 0.018), (2.05, 0.016), (2.2, 0.010)] {
        star.add(
            &relic::core::torus_mesh(r, thick, 6, 72),
            Mat4::from_scale_rotation_translation(
                Vec3::new(1.0, 0.25, 1.0),
                Quat::IDENTITY,
                at + Vec3::Y * 0.007,
            ) * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2),
        );
    }
    // Trodden for as long as the setts have been, burnished warm along its ridges.
    let worn = (set.skins.brass)
        .with_color_hex(0xc8ae78)
        .with_metallic(0.72)
        .with_roughness(0.44);
    set.lit(star, worn, "terminus-star", 0);
}

/// The floors one walks on.
fn floors(set: &mut Set<'_>) {
    let (west, north, south) = STRIP;
    let strip = Vec3::new(KERB - west, 0.5, south - north);
    let mid = Vec3::new((KERB + west) * 0.5, -0.25, (north + south) * 0.5);
    set.solid(mid, strip, 0.0);
    // The round, as slabs that reach at least as far as it does.
    const SLABS: i32 = 24;
    let deep = ROUND * 2.0 / SLABS as f32;
    for k in 0..SLABS {
        let near = (k as f32 * deep - ROUND)
            .abs()
            .min(((k + 1) as f32 * deep - ROUND).abs());
        let half = (ROUND * ROUND - near * near).max(0.0).sqrt();
        let z = MIDDLE.z - ROUND + (k as f32 + 0.5) * deep;
        let (low, high) = (MIDDLE.x - half, (MIDDLE.x + half).min(KERB));
        set.solid(
            Vec3::new((low + high) * 0.5, -0.25 + super::ground::UNDER, z),
            Vec3::new(high - low, 0.5, deep),
            0.0,
        );
    }
}

/// Nobody falls or swims off: there is nothing to be seen of what holds them beyond the railing.
fn fences(set: &mut Set<'_>) {
    const HIGH: f32 = LID + 3.0;
    let tall = |set: &mut Set<'_>, at: Vec3, size: Vec3, yaw: f32| {
        set.solid(at + Vec3::Y * (HIGH * 0.5 - 1.0), size.with_y(HIGH), yaw);
    };
    let (west, _, south) = STRIP;
    const SIDES: u32 = 48;
    for k in 0..SIDES {
        let a = (k as f32 + 0.5) / SIDES as f32 * TAU;
        let way = Vec3::new(a.cos(), 0.0, a.sin());
        let at = MIDDLE + way * (BRINK + 0.2);
        let over_strip = at.x > west - 0.2 && at.z < south + 0.2;
        if over_strip {
            continue;
        }
        let long = TAU * (BRINK + 0.4) / SIDES as f32 + 0.1;
        tall(
            set,
            at,
            Vec3::new(long, 0.0, 0.4),
            std::f32::consts::FRAC_PI_2 - a,
        );
    }
    // Along the landing: its far side beyond the round, its two ends, and the kerb where no tram is.
    let end = MIDDLE.z - (BRINK * BRINK - (west - MIDDLE.x).powi(2)).max(0.0).sqrt();
    tall(
        set,
        Vec3::new(west + 0.05, 0.0, (END + end) * 0.5 - 0.2),
        Vec3::new(0.4, 0.0, end - END),
        0.0,
    );
    let middle = (west + KERB) * 0.5;
    tall(
        set,
        Vec3::new(middle, 0.0, END - 0.1),
        Vec3::new(7.4, 0.0, 0.4),
        0.0,
    );
    tall(
        set,
        Vec3::new(-1.6, 0.0, south + 0.2),
        Vec3::new(2.6, 0.0, 0.4),
        0.0,
    );
    for (from, to) in [(END, -5.35), (5.42, south)] {
        tall(
            set,
            Vec3::new(KERB + 0.35, 0.0, (from + to) * 0.5),
            Vec3::new(0.4, 0.0, to - from),
            0.0,
        );
    }
    // And over the tram, and over everything.
    tall(
        set,
        Vec3::new(1.4, 0.0, 0.0),
        Vec3::new(0.4, 0.0, 14.0),
        0.0,
    );
    set.solids.push(Collider::aabb(
        Vec3::new(-29.0, LID, -19.0),
        Vec3::new(3.0, LID + 0.5, 23.0),
    ));
}

/// Where there is no railing: round the arches, the tower and the clock, and where one comes in.
fn free(at: Vec3) -> bool {
    let near = |to: Vec3, by: f32| at.with_y(0.0).distance(to.with_y(0.0)) < by;
    (0..3).any(|k| near(super::plan::arch(k), 2.9))
        || near(super::plan::TOWER, 2.5)
        || near(super::plan::CLOCK, 2.6)
        || near(super::plan::arrival().position * 1.0, 2.6)
}

/// An iron railing with chains round the edge.
fn railing(set: &mut Set<'_>) {
    const POSTS: u32 = 60;
    let mut parts = Parts::new();
    let foot = |k: u32| {
        let a = k as f32 / POSTS as f32 * TAU;
        MIDDLE + Vec3::new(a.cos(), 0.0, a.sin()) * (ROUND - 0.2)
    };
    let (west, _, south) = STRIP;
    let stands =
        |at: Vec3| !(free(at) || at.x > west - 0.1 && at.z < south + 0.1 || at.x > KERB - 0.3);
    let mut line = |a: Vec3, b: Option<Vec3>| {
        parts.turned(
            &[
                (0.0, 0.0),
                (0.07, 0.0),
                (0.06, 0.05),
                (0.032, 0.09),
                (0.026, 0.9),
                (0.042, 0.92),
                (0.042, 0.95),
                (0.03, 0.97),
                (0.036, 1.02),
                (0.0, 1.05),
            ],
            10,
            a,
            Quat::IDENTITY,
        );
        for y in [0.5, 0.88] {
            if let Some(b) = b {
                let hang: Vec<Vec3> = (0..=8)
                    .map(|i| {
                        let t = i as f32 / 8.0;
                        a.lerp(b, t) + Vec3::Y * (y - 0.32 * t * (1.0 - t))
                    })
                    .collect();
                super::set::bar(&mut parts, &hang, 0.011, 5);
            }
        }
    };
    for k in 0..POSTS {
        let (a, b) = (foot(k), foot(k + 1));
        if stands(a) {
            line(a, stands(b).then_some(b));
        }
    }
    // And round the end of the landing behind the tram, from the rim of the round to the kerb.
    let meets = MIDDLE.z - ((ROUND - 0.2).powi(2) - (west - MIDDLE.x).powi(2)).sqrt();
    let ends = [
        Vec3::new(west + 0.16, 0.0, meets + 0.1),
        Vec3::new(west + 0.16, 0.0, END),
        Vec3::new(KERB - 0.26, 0.0, END),
        Vec3::new(KERB - 0.26, 0.0, -5.9),
    ];
    for (k, pair) in ends.windows(2).enumerate() {
        let count = (pair[0].distance(pair[1]) / 1.3).round().max(1.0);
        let at = |n: f32| pair[0].lerp(pair[1], n / count);
        for n in 0..count as u32 {
            line(at(n as f32), Some(at(n as f32 + 1.0)));
        }
        if k + 2 == ends.len() {
            line(pair[1], None);
        }
    }
    let black = set.skins.black;
    set.lit(parts, black, "terminus-railing", 0);
}

/// The post the lifebuoy hangs on, by a peg through it and with a rest under it, and a cleat its line
/// would be wound round.
fn peg(set: &mut Set<'_>) {
    /// How high the rest is, right under the ring.
    const REST: f32 = 1.004;
    let mut parts = Parts::new();
    parts.turned(
        &[
            (0.0, 0.0),
            (0.15, 0.0),
            (0.15, 0.025),
            (0.07, 0.05),
            (0.045, 0.16),
            (0.030, 0.20),
            (0.026, 1.70),
            (0.044, 1.72),
            (0.044, 1.75),
            (0.030, 1.77),
            (0.046, 1.82),
            (0.030, 1.87),
            (0.0, 1.89),
        ],
        14,
        BUOY,
        Quat::IDENTITY,
    );
    for (y, up) in [(1.560, 0.05), (REST, 0.02)] {
        let at = |x: f32, y: f32| BUOY + Vec3::new(x, y, 0.0);
        let out = super::props::OUT;
        let tip = [
            at(0.0, y),
            at(out + 0.06, y),
            at(out + 0.085, y + 0.012 + up),
        ];
        super::set::bar(&mut parts, &tip, 0.011, 8);
        parts.ring(at(0.0, y), Vec3::Y, 0.030, 0.010);
    }
    super::set::bar(
        &mut parts,
        &[
            BUOY + Vec3::new(0.06, 0.92, -0.10),
            BUOY + Vec3::new(0.035, 0.90, 0.0),
            BUOY + Vec3::new(0.06, 0.92, 0.10),
        ],
        0.009,
        8,
    );
    // Four anchor bolts securing the cast base flange to the setts.
    for k in 0..4 {
        let a = (k as f32 + 0.5) * std::f32::consts::FRAC_PI_2;
        super::set::stud(
            &mut parts,
            BUOY + Vec3::new(a.cos() * 0.115, 0.028, a.sin() * 0.115),
            0.014,
        );
    }
    let black = set.skins.black;
    set.lit(parts, black, "terminus-peg", 0);
    set.solid(BUOY + Vec3::Y * 0.95, Vec3::new(0.07, 1.9, 0.07), 0.0);
    // What the ring stands on, a little wider than the rest looks.
    set.solid(
        BUOY + Vec3::new(super::props::OUT, REST - 0.02, 0.0),
        Vec3::new(0.20, 0.06, 0.34),
        0.0,
    );
}
