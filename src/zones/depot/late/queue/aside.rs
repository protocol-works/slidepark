//! How those who wait or walk by the late tram make room for the player.

use relic::prelude::*;

use super::super::super::TRACKS;
use super::{BY_THE_QUEUE, CAST, CONDUCTOR, FIRST, Queue};

/// How close to somebody who walks the player has to be to be in the way, how far ahead they look for that, and
/// how far to the side they pass.
const IN_THE_WAY: (f32, f32, f32) = (0.50, 1.0, 0.62);

/// How far from the player's feet somebody in the queue keeps theirs, in metres.
const KEEPS: f32 = 0.62;
/// The conductor stands in the open, and keeps this much more. He does not back into the queue: so far across the shed he
/// gives way, and round whoever comes at him.
const STAFF_KEEPS: f32 = 0.38;
const AISLE: f32 = 0.55;
/// How far beside somebody's look at the queue he gets out of it, how fast in metres a second, and how far from his place
/// he goes for that; and how close to the look somebody is who is looked at.
const OUT_OF_SIGHT: (f32, f32, f32) = (0.75, 1.2, 1.3);
const SEEN: f32 = 0.36;
/// Seconds somebody looks past him until he does, and those they look straight at him with something for somebody in
/// the hand, so close to it: whoever has nothing means him.
const LETS: (f32, f32, f32) = (0.5, 1.6, 0.18);
/// How fast they step round them, in metres a second.
const ROUND_THEM: f32 = 2.4;

impl Queue {
    /// Where the conductor, who is at `at`, goes so as not to stand between the player and whoever of the queue they look at.
    fn out_of_sight(&self, at: Vec3) -> Option<Vec3> {
        let (eye, look, brings) = self.looks?;
        let (clear, _, far) = OUT_OF_SIGHT;
        let home = BY_THE_QUEUE.0;
        let on = look.with_y(0.0).normalize_or_zero();
        // How far along the look somebody is, and how far beside it.
        let left = Vec3::new(on.z, 0.0, -on.x);
        let seen = |at: Vec3| ((at - eye).dot(on), (at - eye).dot(left));
        let (his, beside) = seen(home);
        let behind = (FIRST..CAST).filter(|who| self.waits(*who)).any(|who| {
            let (along, off) = seen(self.all[who].manner.feet());
            along > his && along < 5.0 && off.abs() < SEEN
        });
        if his < 0.0 || beside.abs() > clear || !behind {
            return None;
        }
        // To the side he is on already, if there is room, and not before they have looked for a moment.
        let side = seen(at).1;
        let himself = side.abs() < LETS.2;
        let after = if himself { LETS.1 } else { LETS.0 };
        if self.looked < after || (himself && !brings) {
            return Some(at);
        }
        let side = side.signum();
        [side, -side]
            .into_iter()
            .map(|side| home + left * (side * clear - beside))
            .find(|to| to.x < AISLE + 0.1 && to.distance(home) < far)
    }

    /// Where the conductor goes in `dt` seconds, who waits beside the queue while the player is at `feet`.
    pub(super) fn makes_room(&mut self, feet: Option<Vec3>, dt: f32) -> Vec3 {
        let at = self.all[CONDUCTOR].manner.feet();
        let out = self.out_of_sight(at);
        self.looked = if out.is_some() { self.looked + dt } else { 0.0 };
        let to = out.unwrap_or(BY_THE_QUEUE.0);
        let mut by = aside(at, to, feet, STAFF_KEEPS, dt);
        if feet.is_none_or(|feet| (at - feet).with_y(0.0).length() > KEEPS + STAFF_KEEPS) {
            // Nobody presses him.
            by = at + (by - at).clamp_length_max(OUT_OF_SIGHT.1 * dt);
        }
        if let Some(feet) = feet.filter(|feet| by.x > AISLE && feet.x < AISLE) {
            let (wide, x) = (KEEPS + STAFF_KEEPS, AISLE - feet.x);
            let along = (wide * wide - x * x).max(0.0).sqrt().max((by.z - feet.z).abs());
            let to = Vec3::new(AISLE, by.y, feet.z + along * if to.z > feet.z { 1.0 } else { -1.0 });
            by = at + (to - at).clamp_length_max(ROUND_THEM * dt);
            let off = (by - feet).with_y(0.0);
            if off.length() < KEEPS {
                by = (feet + off.normalize_or(Vec3::NEG_Z) * KEEPS).with_y(at.y);
            }
        }
        by
    }
}

/// Whether the player, at `feet`, stands just where somebody at `at` wants to go, who has come close enough to
/// see that.
pub(super) fn taken(at: Vec3, to: Vec3, feet: Option<Vec3>) -> bool {
    feet.is_some_and(|feet| {
        let off = |from: Vec3| (from - feet).with_y(0.0).length();
        (feet.y - to.y).abs() < 1.0 && off(to) < 0.62 && off(at) < 0.85
    })
}

/// Where somebody at `at` who wants to get to `to` goes first, if the player, at `feet`, is in the way: half a
/// metre past them, on the side where there is more room.
pub(super) fn round_them(at: Vec3, to: Vec3, feet: Option<Vec3>) -> Option<Vec3> {
    let (near, ahead, by) = IN_THE_WAY;
    let feet = feet?;
    let way = (to - at).with_y(0.0);
    let on = way.normalize_or(Vec3::NEG_Z);
    let off = (feet - at).with_y(0.0);
    let along = off.dot(on);
    if (feet.y - at.y).abs() > 1.0 || along < -0.1 || along > (way.length() + 0.25).min(ahead) {
        return None;
    }
    let beside = off - on * along;
    if beside.length() > near {
        return None;
    }
    let left = Vec3::new(on.z, 0.0, -on.x);
    let mut side = if beside.dot(left) > 0.0 { -left } else { left };
    // Not into the side of the car, nor through its seats.
    let wide = |at: Vec3| {
        if at.y < 0.3 { at.x < 1.75 } else { (at.x - TRACKS[1]).abs() < 0.85 }
    };
    if !wide(feet + side * by) {
        side = -side;
    }
    Some((feet + side * by + on * 0.25).with_y(at.y + (to.y - at.y) * 0.5 * f32::from(to.y > at.y + 0.1)))
}

/// Where somebody at `at`, whose place is `home`, goes to make room for whoever is at `feet`: they step back from them,
/// `more` than others do, and round them to where they stood, so that nobody walks through them.
pub(super) fn aside(at: Vec3, home: Vec3, feet: Option<Vec3>, more: f32, dt: f32) -> Vec3 {
    let soon = 1.0 - (-5.0 * dt).exp();
    let straight = at + (home - at) * soon;
    let Some(feet) = feet.filter(|feet| (feet.y - at.y).abs() < 1.0) else {
        return straight;
    };
    let (from, goal) = ((at - feet).with_y(0.0), (home - feet).with_y(0.0));
    let wide = KEEPS + more + 0.12;
    // How close the way home leads past them.
    let way = goal - from;
    let along = (-from.dot(way) / way.length_squared().max(1e-6)).clamp(0.0, 1.0);
    if (from + way * along).length() > wide {
        return straight;
    }
    let side = from.normalize_or(goal.normalize_or(Vec3::NEG_X));
    let turn = if goal.length() < 0.1 { 0.0 } else { side.cross(goal).y.atan2(side.dot(goal)) };
    let most = ROUND_THEM * dt / wide;
    let off = (from.length() + (wide - from.length()) * soon).max(KEEPS);
    let side = Quat::from_rotation_y(turn.clamp(-most, most)) * side;
    (feet + side * off).with_y(at.y)
}
