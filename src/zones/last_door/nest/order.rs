//! Which frames there are, what each of them has, and where it stands.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::state::{GROWS, smooth};
use super::super::{BEHIND, FAR};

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
pub(super) const DAWNS: i64 = 19;
/// Where on the wheel those colours are, and how far to either side of it: from orange over rose to violet.
const MORNING: [f32; 2] = [0.59, 0.23];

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
        return has::LIGHT | web | wheels;
    }
    if id >= RIBS {
        let fine = if id >= DAWNS { has::FINE } else { 0 };
        return has::RIBBONS | web | wheels | fine;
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

/// The colour that something on frame `id` really has that would be `around` on the wheel: in the end there are none left
/// but those of the morning.
pub(super) fn dawns(id: i64, around: f32) -> f32 {
    if id.abs() < DAWNS {
        return around;
    }
    // There and back again, so that nothing jumps where the wheel begins anew.
    let there = (around.rem_euclid(1.0) * 2.0 - 1.0).abs() * 2.0 - 1.0;
    MORNING[0] + MORNING[1] * there
}
