//! Which frames there are, what each of them has, and where it stands.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::state::{GROWS, smooth};
use super::super::{BEHIND, FAR};
use crate::neon::hue;
use crate::vision::{chance, pane_colour};

/// Frames there are at a time, and how many of them the player has behind them.
pub(super) const FRAMES: usize = 17;
pub(super) const PAST: i64 = 3;
/// Seconds a frame takes to go round once.
pub(super) const ROUND: f32 = 110.0;
/// How far off the way through the middles of the frames wind, as a share of their size, how far round it each is from
/// the next, and in how many seconds the whole of it turns.
pub(super) const WINDS: f32 = 0.115;
pub(super) const COILS: f32 = 0.6;
pub(super) const WRITHES: f32 = 90.0;
/// How far the frames lean out of their plane, in radians, from which one on and over how many more: how they stand comes
/// out of the depth, like the light.
pub(super) const LEANS: f32 = 0.15;
pub(super) const LEANT: [f32; 2] = [4.0, 4.0];
/// From which frame on they are of gold, from which on there are only ribbons, from which on nothing of those but their
/// light, and from which on they are back, more of them than ever and in the colours of a morning.
pub(super) const GOLD: i64 = 3;
pub(super) const RIBS: i64 = 9;
pub(super) const LIGHT: i64 = 14;
pub(super) const DAWNS: i64 = 24;
/// Those colours, in linear light: gold, coral, rose and lilac, as deep as they are in a sky, or they are only beige. And over
/// how many frames the rose goes out of them, and how much of it, so that it is the lighter the nearer the door is.
const MORNING: [Vec3; 4] = [
    Vec3::new(1.0, 0.46, 0.05),
    Vec3::new(1.0, 0.17, 0.07),
    Vec3::new(1.0, 0.10, 0.34),
    Vec3::new(0.52, 0.20, 1.0),
];
const PALES: [f32; 2] = [6.0, 0.4];
/// How bright the first of them are, how much brighter each is than the last one, and how bright they get: never as
/// bright as the door.
const BRIGHTENS: [f32; 3] = [0.74, 0.07, 1.05];

/// What a frame can have.
pub(super) mod has {
    /// Only hoops of wire.
    pub const HOOPS: u16 = 1;
    /// A web in them.
    pub const WEB: u16 = 1 << 1;
    /// A reveal and mouldings of gold, and between those one of the next three.
    pub const GOLD: u16 = 1 << 2;
    pub const ROSE: u16 = 1 << 3;
    pub const SCALES: u16 = 1 << 4;
    pub const IRON: u16 = 1 << 5;
    pub const RIBBONS: u16 = 1 << 6;
    pub const WHEELS: u16 = 1 << 7;
    /// More of them, and finer.
    pub const FINE: u16 = 1 << 8;
    /// Only the tubes along their edges, and beads of glass strung between those.
    pub const LIGHT: u16 = 1 << 9;
}

/// The number of the frame in place `slot` once `passed` have gone by.
pub(super) fn frame_in(slot: usize, passed: f32) -> i64 {
    let first = passed.floor() as i64 - PAST;
    first + (slot as i64 - first).rem_euclid(FRAMES as i64)
}

/// What frame `id` has. The first ones either way are bare hoops with a web in them, then they are of gold and glass, and
/// then the gold falls away and all of it winds; and then even that is gone but for its light, before it all comes back.
pub(super) fn has(id: i64) -> u16 {
    let id = id.abs();
    let web = if id % 3 == 2 { has::WEB } else { 0 };
    let wheels = if id > 6 && id % 2 == 1 {
        has::WHEELS
    } else {
        0
    };
    if id < GOLD {
        return has::HOOPS | has::WEB;
    }
    if (LIGHT..DAWNS).contains(&id) {
        return has::LIGHT;
    }
    // Round the door there is no web either: right before one's eyes its wires are as thick as a finger.
    if id >= DAWNS {
        return has::RIBBONS | wheels | has::FINE;
    }
    if id >= RIBS {
        return has::RIBBONS | web | wheels;
    }
    let kind = match (id, id % 3) {
        (GOLD, _) | (_, 2) => has::IRON | has::WEB,
        (4, _) | (_, 1) => has::SCALES,
        _ => has::ROSE,
    };
    has::GOLD | kind | wheels
}

/// How far before the point they run to frame `id` stands, if they are all the way open.
pub(super) fn stands(id: i64, passed: f32) -> f32 {
    (FAR + BEHIND) * GROWS.powf(passed - id as f32)
}

/// How large the nest is when it is `open` so far.
pub(super) fn size(open: f32) -> f32 {
    (-(1.0 - smooth(open)) * 7.5).exp()
}

/// Which way round frame `id` has turned.
pub(super) fn turned(id: i64, turns: f32) -> f32 {
    let way = if id.rem_euclid(2) == 0 { 1.0 } else { -1.0 };
    way * turns * TAU / ROUND + id as f32 * 0.41
}

/// How far round ribbons are at frame `id` that are `twist` farther at each, and go round once in `seconds`.
pub(super) fn wound(id: i64, (twist, seconds): (f32, f32), turns: f32) -> f32 {
    (-id as f32 * twist - turns * TAU / seconds) % TAU
}

/// How frame `id` leans.
pub(super) fn leans(id: i64, turns: f32) -> Quat {
    let around = id as f32 * COILS + turns * TAU / WRITHES;
    let axis = Vec3::new(around.cos(), around.sin(), 0.0);
    let far = smooth((id.abs() as f32 - LEANT[0]) / LEANT[1]);
    Quat::from_axis_angle(axis, LEANS * far)
}

/// How far the middle of frame `id` is off the way through, as a share of its size: the wilder it is, the farther.
pub(super) fn winds(id: i64, turns: f32, heat: f32) -> Vec3 {
    let around = id as f32 * COILS + turns * TAU / WRITHES;
    // Less up and down, for the water halves them.
    Vec3::new(around.cos(), around.sin() * 0.5, 0.0) * WINDS * heat
}

/// The colour of frame `id`: each a step further round the wheel.
pub(super) fn tint(id: i64) -> f32 {
    id as f32 * 0.115
}

/// The colour of something on frame `id` that is `around` on the wheel: in the end there are none left but those of the
/// morning. Panes of glass have a number, for no two of them are the same.
pub(super) fn colour(id: i64, around: f32, pane: Option<u32>) -> [f32; 3] {
    if id.abs() < DAWNS {
        let [r, g, b, _] = hue(around);
        return pane.map_or([r, g, b], |n| pane_colour(around, n));
    }
    let off = pane.map_or(0.0, |n| chance(n ^ 0x55aa) * 0.12 - 0.06);
    // There and back again, so that nothing jumps where the wheel begins anew.
    let there = 1.0 - ((around + off).rem_euclid(1.0) * 2.0 - 1.0).abs();
    let late = smooth((id.abs() - DAWNS) as f32 / PALES[0]);
    let at = there * (1.0 - PALES[1] * late) * (MORNING.len() - 1) as f32;
    let first = (at as usize).min(MORNING.len() - 2);
    let tone = MORNING[first].lerp(MORNING[first + 1], at - first as f32);
    (tone * pane.map_or(1.0, |n| 0.55 + 0.45 * chance(n))).to_array()
}

/// How bright the light of frame `id` is beside that of the others.
pub(super) fn bright(id: i64) -> f32 {
    let id = id.abs();
    if id >= DAWNS {
        return (BRIGHTENS[0] + BRIGHTENS[1] * (id - DAWNS) as f32).min(BRIGHTENS[2]);
    }
    // There is nothing else.
    if id >= LIGHT { 1.45 } else { 1.0 }
}
