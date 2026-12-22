//! The reel of the room: the emblem on the roof of the tiny cinema, that looks like the wheel the
//! tram brings; then as big as it looks, on the projector, whose picture of a way out it sets going;
//! and in the end ahead of the player, down that very way.

use relic::prelude::*;

use super::booth::reel_at;
use super::loose::{REEL, WHEEL, WHEEL_R};
use super::projector::{SPINDLE, on_spindle, stood};
use super::state::{MOUTH, PROJECTOR, SHOWS, STEP_REEL, STEP_THREAD, STEP_TREE, Stage, Tram};
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::spec::Pose3;

/// Where the reel is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reel {
    /// No bigger than a button, on the tiny cinema.
    Tiny,
    /// In the loft: in a hand, or beside the projector, where it goes by itself.
    Loose,
    /// On the projector, for so many seconds.
    Threaded(f32),
    /// Rolling ahead into the way out, for so many seconds.
    Leaves(f32),
    /// Gone ahead.
    Gone,
}

/// Seconds the reel takes from the projector into the mouth.
const LEAVES: f32 = 6.5;
/// Seconds it stays where it was let go before it goes to the projector.
const IDLES: f32 = 0.7;
/// How far from its place there it may lie.
const NEAR: f32 = 1.4;
/// Seconds until it leaves whether anybody looks or not.
const LINGERS: f32 = 25.0;
/// Seconds the film waits at its beginning until somebody looks at the wall.
const TURNS: f32 = 6.0;
/// Seconds of numbers before the film itself.
pub const LEADER: f32 = 3.0;
/// How often the picture jumps on by a ring in a second.
const RUNS: f32 = 1.2;

/// Where the reel waits to be put on: beside the projector.
fn waits() -> Pose3 {
    let at = stood(Vec3::new(-0.50, 1.22, -0.30));
    Pose3::new(at, on_spindle().rotation)
}

/// Its way to the mouth: off the spindle, down to the boards, across them and over the lip.
fn leaves(k: f32) -> Pose3 {
    let r = WHEEL_R;
    let way = [
        (0.00, SPINDLE),
        (0.18, SPINDLE + Vec3::new(0.12, 0.10, -0.28)),
        (0.36, Vec3::new(2.40, r, 1.75)),
        (0.62, Vec3::new(2.52, r, 0.25)),
        (0.74, Vec3::new(2.86, r + 0.08, -0.26)),
        (0.84, MOUTH + Vec3::new(0.10, -0.55, 0.0)),
        (1.00, MOUTH + Vec3::new(1.05, -1.70, 0.0)),
    ];
    let i = way
        .partition_point(|(at, _)| *at <= k)
        .clamp(1, way.len() - 1);
    let ((a, from), (b, to)) = (way[i - 1], way[i]);
    let f = ((k - a) / (b - a)).clamp(0.0, 1.0);
    let at = from.lerp(to, f);
    let ahead = (to - from).with_y(0.0).normalize_or(Vec3::NEG_Z);
    // It rolls on its edge: its axle lies across its way.
    let face = Quat::from_rotation_arc(Vec3::Z, ahead.cross(Vec3::Y).normalize_or(Vec3::X));
    Pose3::new(at, face * Quat::from_rotation_z(-k * 26.0))
}

/// Whether the player has the picture on the wall before them.
fn on_wall(facts: &Facts<'_>) -> bool {
    (MOUTH - facts.eye).normalize_or_zero().dot(facts.look) > 0.82
}

/// How brightly the tiny reel glows at most: enough to stand out from white walls.
const GLOW: f32 = 2.4;

/// How brightly the tiny reel glows while it turns at `speed` with its double: the light comes and
/// goes slowly, and does not blink.
pub(super) fn beckons(speed: f32, time: f32) -> f32 {
    let calls = (speed / 1.2).clamp(0.0, 1.0);
    calls * GLOW * 0.5 * (1.0 + (time * 3.6).sin())
}

impl Stage {
    /// Whether the reel has been taken off the tiny cinema.
    pub fn taken(&self) -> bool {
        self.reel != Reel::Tiny
    }

    /// Whether the projector has its reel, or had it.
    pub fn threaded(&self) -> bool {
        matches!(self.reel, Reel::Threaded(_) | Reel::Leaves(_) | Reel::Gone)
    }

    /// Whether the player has the projector before them, or the way to the slide.
    fn seen(&self, facts: &Facts<'_>) -> bool {
        [SPINDLE, Vec3::new(2.5, 0.3, 1.0)]
            .into_iter()
            .any(|at| (at - facts.eye).normalize_or_zero().dot(facts.look) > 0.86)
    }

    /// One tick of the reel, of what turns with it, and of the picture on the wall.
    pub(super) fn wind(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        let swapped = facts.swapped.first().copied().unwrap_or_default();
        self.reel = match self.reel {
            Reel::Tiny if swapped => Reel::Loose,
            // Changed back again.
            Reel::Loose if !swapped && facts.holds(WHEEL) => Reel::Tiny,
            Reel::Loose if facts.cradled.get(PROJECTOR) == Some(&Some(REEL)) => {
                self.follows = None;
                acts.cue("reel-threads", SPINDLE, 1.0);
                Reel::Threaded(0.0)
            }
            // It goes ahead for whoever looks, and says where.
            Reel::Threaded(_)
                if film && self.mouth >= 1.0 && (self.seen(facts) || self.lingers > LINGERS) =>
            {
                acts.cue("reel-leaves", SPINDLE, 1.0);
                acts.toast = Some("The film has run out. Its reel rolls ahead, down the slide");
                Reel::Leaves(0.0)
            }
            Reel::Threaded(t) => {
                if film && t < LEADER && (t.floor() < (t + dt).floor() || t == 0.0) {
                    acts.cue("film-leader", MOUTH, 0.7);
                }
                // The numbers wait for whoever has not turned round to the wall yet.
                let waits = t < 1.0 && self.lingers < TURNS && !on_wall(facts);
                let next = if waits { (t + dt).fract() } else { t + dt };
                self.lingers = if t < 1.0 || self.mouth >= 1.0 {
                    self.lingers + dt
                } else {
                    0.0
                };
                Reel::Threaded(next)
            }
            Reel::Leaves(t) if t >= LEAVES => {
                acts.drives.push((REEL, Drive::Away));
                Reel::Gone
            }
            Reel::Leaves(t) if film => Reel::Leaves(t + dt),
            same => same,
        };
        match self.reel {
            Reel::Loose if film => self.follow(dt, facts, acts),
            Reel::Threaded(t) => {
                acts.step(STEP_THREAD);
                if film {
                    let rest = on_spindle();
                    // It gets going slowly.
                    let turned = 2.4 * (t - 0.8 * (1.0 - (-t / 0.8).exp()));
                    let turn = rest.rotation * Quat::from_rotation_z(-turned);
                    let pose = Pose3::new(rest.position, turn.normalize());
                    acts.drives.push((REEL, Drive::To(pose)));
                }
            }
            Reel::Leaves(t) if film => {
                acts.drives.push((REEL, Drive::To(leaves(t / LEAVES))));
            }
            _ => {}
        }
        self.sympathy(dt, facts, acts);
    }

    /// Let go, the reel goes over the heads of everything to the projector and hangs beside it.
    fn follow(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        if facts.holds(REEL) {
            (self.follows, self.idle) = (None, 0.0);
            return;
        }
        let to = waits();
        let there = (facts.items.get(REEL).filter(|item| !item.gone())).map(|item| item.pose);
        let Some(from) = self.follows else {
            let far = there.map(|pose| pose.position.distance(to.position));
            self.idle = if far.is_some_and(|far| far < NEAR) {
                0.0
            } else {
                self.idle + dt
            };
            if there.is_none() || self.idle > IDLES {
                self.follows = Some(there.unwrap_or(to));
            }
            return;
        };
        let way = to.position - from.position;
        if way.length() < 0.06 {
            (self.follows, self.idle) = (None, 0.0);
            acts.drives.push((REEL, Drive::Free(Vec3::ZERO)));
            return;
        }
        let flat = way.with_y(0.0);
        let high = to.position.y + 0.75 * (flat.length() / 1.2).min(1.0);
        let go = flat.clamp_length_max(1.5 * dt)
            + Vec3::Y * (high - from.position.y).clamp(-1.4 * dt, 1.4 * dt);
        let k = 1.0 - (-2.0 * dt).exp();
        let pose = Pose3::new(
            from.position + go,
            from.rotation.slerp(to.rotation, k).normalize(),
        );
        self.follows = Some(pose);
        acts.drives.push((REEL, Drive::To(pose)));
    }

    /// How brightly the reel on the roof of the tiny cinema glows.
    pub fn beckons(&self) -> f32 {
        beckons(self.turning.1, self.time)
    }

    /// The tiny reel turns with the wheel that looks like it: in the hand always, and on the sill
    /// when nobody has seen it for a while. The picture on the wall runs once it has its reel.
    fn sympathy(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        let shown = facts.stuck - SHOWS;
        let shows = shown > 0.0 && shown.rem_euclid(9.0) < 3.2;
        let open = facts.is_done(STEP_TREE) && !facts.is_done(STEP_REEL);
        let want = match self.reel {
            Reel::Tiny if film && facts.holds(WHEEL) => 1.2,
            Reel::Tiny if film && open && shows && self.tram == Tram::There => 2.8,
            _ => 0.0,
        };
        let (turned, speed) = &mut self.turning;
        *speed += (want - *speed) * (1.0 - (-2.5 * dt).exp());
        let before = *turned;
        *turned += *speed * dt;
        let tooth = std::f32::consts::TAU / super::loose::SPOKES as f32;
        if *speed > 0.05 {
            if (before / tooth).floor() < (*turned / tooth).floor() {
                acts.cue("reel-ticks", self.rocked.place(reel_at()), 0.5);
            }
            if self.bodies[WHEEL].is_none() {
                let on = Quat::from_rotation_z(*speed * dt);
                self.spins[WHEEL] = (self.spins[WHEEL] * on).normalize();
            }
        }
        // Without a reel the picture stands still; now and then it tries to jump on.
        let waits = facts.is_done(STEP_REEL) && !facts.is_done(STEP_THREAD);
        let runs = match self.reel {
            Reel::Threaded(t) => RUNS * ((t - LEADER) / 0.8).clamp(0.0, 1.0),
            Reel::Loose if film && waits && shows => 0.10 * (self.time * 21.0).sin(),
            _ => 0.0,
        };
        if waits && film && shown > 0.0 && shown.rem_euclid(9.0) < dt {
            acts.cue("projector-rattles", SPINDLE, 0.8);
        }
        self.runs = (self.runs + runs * dt).rem_euclid(1.0);
        // Colour comes to the picture only when it runs.
        let to = if self.threaded() {
            ((self.bloom - 0.5) / 0.4).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.tint += (to - self.tint).clamp(-dt, dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_rolls_from_the_spindle_into_the_mouth() {
        assert!(leaves(0.0).position.distance(on_spindle().position) < 1e-4);
        let mut was = leaves(0.0).position;
        for k in 1..=100 {
            let at = leaves(k as f32 / 100.0).position;
            assert!(at.distance(was) < 0.12, "it jumps at {k}");
            assert!(at.x > MOUTH.x - 0.2 || at.y >= WHEEL_R - 1e-3);
            was = at;
        }
        assert!(was.x > MOUTH.x + 0.5 && was.y < 0.0);
    }
}
