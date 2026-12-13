//! Turns successive [`Snapshot`]s into a [`Mix`]: one-shot cues when something happens (a
//! footstep, a pick-up, a puzzle step, a splash) and the levels of the beds and loops. Pure:
//! the same snapshots give the same mix, and nothing here touches an audio device.

use relic::prelude::Vec3;

use super::cue::{BEDS, Cue, HILLSIDE_BED, Mix, Sound};
use super::mix::{Stride, Vary, crossfade, equal_power};
use super::observe::{MAX_ITEMS, Ride, Snapshot, Where};
use super::zones::{self, Anchor, Timed};
use crate::hud_state::ZONE_COUNT;

/// Seconds an ambience crossfade takes.
pub const BED_FADE: f32 = 2.5;
/// Level of the hillside bed heard from inside a slide's tube.
const TUBE_HILLSIDE: f32 = 0.4;
/// Most cues waiting for their time.
const MAX_PENDING: usize = 12;
/// An item moving faster than this between frames was teleported, not thrown.
const TELEPORT: f32 = 2.0;

/// Sound state carried from frame to frame.
pub struct Director {
    /// What the mix is this frame.
    pub mix: Mix,
    prev: Option<Snapshot>,
    bed_weights: [f32; BEDS.len()],
    stride: Stride,
    vary: Vary,
    /// Lowest vertical speed while in the air (for the landing).
    fall: f32,
    item_velocity: [Vec3; MAX_ITEMS],
    item_quiet: [f32; MAX_ITEMS],
    /// An item just let go, and seconds since: was it thrown?
    released: Option<(usize, f32)>,
    pending: [Option<(f32, Cue)>; MAX_PENDING],
    /// Per zone: game time the puzzle was solved; `-inf` when it was solved before we saw it,
    /// `None` while unsolved.
    solved_at: [Option<f32>; ZONE_COUNT],
    splashed: bool,
}

impl Default for Director {
    fn default() -> Self {
        Self {
            mix: Mix::default(),
            prev: None,
            bed_weights: [0.0; BEDS.len()],
            stride: Stride::default(),
            vary: Vary::default(),
            fall: 0.0,
            item_velocity: [Vec3::ZERO; MAX_ITEMS],
            item_quiet: [0.0; MAX_ITEMS],
            released: None,
            pending: [None; MAX_PENDING],
            solved_at: [None; ZONE_COUNT],
            splashed: false,
        }
    }
}

/// The zone index of a place, if it is in a zone.
fn zone_of(place: Where) -> Option<usize> {
    match place {
        Where::Title { zone, .. } | Where::Walk { zone } | Where::Enter { zone } => Some(zone),
        _ => None,
    }
}

impl Director {
    /// Advances to `snap` and returns the mix for this frame.
    pub fn step(&mut self, snap: &Snapshot) -> &Mix {
        self.mix.cues.clear();
        self.mix.listener = snap.listener;
        let prev = self.prev.unwrap_or(Snapshot {
            place: Where::Nowhere,
            ..*snap
        });
        let dt = (snap.time - prev.time).clamp(0.0, 0.1);

        self.places(&prev, snap);
        self.beds(snap, dt);
        self.rides(&prev, snap);
        self.player(&prev, snap, dt);
        self.carrying(&prev, snap, dt);
        self.puzzle(&prev, snap);
        self.release_due(snap.time);

        self.prev = Some(*snap);
        &self.mix
    }

    /// Plays `cue` once game time reaches `due`.
    fn schedule(&mut self, due: f32, cue: Cue) {
        if let Some(slot) = self.pending.iter_mut().find(|p| p.is_none()) {
            *slot = Some((due, cue));
        }
    }

    fn release_due(&mut self, now: f32) {
        for slot in &mut self.pending {
            if let Some((due, cue)) = *slot
                && now >= due
            {
                *slot = None;
                if self.mix.cues.len() < super::cue::MAX_CUES {
                    self.mix.cues.push(cue);
                }
            }
        }
    }

    /// Moments of changing place: the title, boarding and leaving the tram.
    fn places(&mut self, prev: &Snapshot, snap: &Snapshot) {
        match (prev.place, snap.place) {
            (Where::Title { .. }, Where::Title { starting: true, .. })
                if !matches!(prev.place, Where::Title { starting: true, .. }) =>
            {
                self.mix.push(Cue::head(Sound::TitleWhoosh).with_gain(0.8));
            }
            (p, Where::Title { .. }) if !matches!(p, Where::Title { .. }) => {
                self.mix.push(Cue::head(Sound::TitleSting).with_gain(0.8));
            }
            (p, Where::Ride(Ride { tram: true, .. })) if !matches!(p, Where::Ride(_)) => {
                self.mix.push(Cue::head(Sound::TramDoor).with_gain(0.8));
                self.schedule(snap.time + 0.9, Cue::head(Sound::TramBell).with_gain(0.7));
            }
            (Where::Ride(Ride { tram: true, .. }), p) if !matches!(p, Where::Ride(_)) => {
                self.mix.push(Cue::head(Sound::TramDoor).with_gain(0.8));
            }
            _ => {}
        }
        if zone_of(prev.place) != zone_of(snap.place) {
            // A new room: no stride or fall carries over, and items start afresh.
            self.stride = Stride::default();
            self.fall = 0.0;
            self.item_velocity = [Vec3::ZERO; MAX_ITEMS];
            self.released = None;
        }
    }

    /// The ambience: the zone's bed, or the hillside while riding, crossfaded.
    fn beds(&mut self, snap: &Snapshot, dt: f32) {
        let (target, hillside) = match snap.place {
            Where::Nowhere => (None, 1.0),
            Where::Title { .. } | Where::Walk { .. } => (Some(zones::bed(snap.zone_name)), 1.0),
            // Climbing in: the room fades as the camera enters the tube.
            Where::Enter { .. } => (Some(HILLSIDE_BED), TUBE_HILLSIDE),
            Where::Ride(ride) => (
                Some(HILLSIDE_BED),
                if ride.tram { 1.0 } else { TUBE_HILLSIDE },
            ),
        };
        if self.prev.is_none() {
            // The first frame starts at its bed rather than fading in from nothing.
            crossfade(&mut self.bed_weights, target, 1.0, 0.0);
        }
        crossfade(&mut self.bed_weights, target, dt, BED_FADE);
        for (i, (gain, weight)) in self.mix.beds.iter_mut().zip(self.bed_weights).enumerate() {
            let level = if i == HILLSIDE_BED { hillside } else { 1.0 };
            *gain = equal_power(weight) * level;
        }
    }

    /// The ride loops, following speed, and the splash at the end of a slide.
    fn rides(&mut self, prev: &Snapshot, snap: &Snapshot) {
        let ride = match snap.place {
            Where::Ride(ride) => Some(ride),
            _ => None,
        };
        let restarted = match (prev.place, ride) {
            (Where::Ride(p), Some(r)) => r.s + 1.0 < p.s,
            _ => false,
        };
        if ride.is_none() || restarted {
            self.splashed = false;
        }
        let k = ride.map_or(0.0, |r| (r.speed / r.max_speed).clamp(0.0, 1.0));
        let slide = ride.filter(|r| !r.tram);
        let tram = ride.filter(|r| r.tram);
        // In the splash pool the rush of the flume dies away.
        let pool = slide.map_or(1.0, |r| {
            if r.splash > 0.0 {
                (r.remaining / r.splash).clamp(0.0, 1.0)
            } else {
                1.0
            }
        });
        let set = |mix: &mut Mix, sound, gain: f32, rate: f32| {
            if let Some(level) = mix.loop_mut(sound) {
                level.gain = gain;
                level.rate = rate;
                level.at = None;
            }
        };
        let on = |r: Option<Ride>| f32::from(u8::from(r.is_some()));
        set(
            &mut self.mix,
            Sound::RideFlume,
            on(slide) * (0.35 + 0.65 * k) * pool,
            0.85 + 0.3 * k,
        );
        set(
            &mut self.mix,
            Sound::RideTube,
            on(slide) * (0.3 + 0.3 * k),
            0.9 + 0.2 * k,
        );
        set(
            &mut self.mix,
            Sound::TramMotor,
            on(tram) * (0.2 + 0.6 * k),
            0.7 + 0.4 * k,
        );
        set(
            &mut self.mix,
            Sound::TramClatter,
            on(tram) * 0.9 * k.powf(0.7),
            0.6 + 0.5 * k,
        );
        if let Some(r) = slide
            && !self.splashed
            && r.splash > 0.0
            && r.remaining <= r.splash
        {
            self.splashed = true;
            let gain = (0.6 + 0.4 * k).min(1.0);
            self.mix.push(Cue::head(Sound::RideSplash).with_gain(gain));
        }
    }

    /// Footsteps, jumping and landing.
    fn player(&mut self, prev: &Snapshot, snap: &Snapshot, dt: f32) {
        let Where::Walk { .. } = snap.place else {
            self.stride = Stride::default();
            return;
        };
        if !matches!(prev.place, Where::Walk { .. }) {
            // Just arrived (or the title just ended): no jump or landing from the switch.
            self.fall = 0.0;
            return;
        }
        let surface = zones::surface(snap.zone_name, snap.feet.y);
        let speed = Vec3::new(snap.velocity.x, 0.0, snap.velocity.z).length();
        if self.stride.advance(dt, speed, snap.grounded) {
            let count = snap_count(surface.step());
            let gain = (0.5 + 0.12 * speed / 2.8).min(0.75);
            let cue = Cue::head(surface.step())
                .with_gain(gain)
                .with_rate(self.vary.rate(0.06))
                .with_variant(self.vary.variant(count));
            self.mix.push(cue);
        }
        if prev.grounded && !snap.grounded && snap.velocity.y > 2.0 {
            self.mix.push(Cue::head(Sound::Jump).with_gain(0.6));
        }
        if !snap.grounded {
            self.fall = self.fall.min(snap.velocity.y);
        } else if !prev.grounded {
            if self.fall < -3.0 {
                let gain = (-self.fall / 9.0).clamp(0.35, 1.0);
                self.mix.push(
                    Cue::head(surface.land())
                        .with_gain(gain)
                        .with_rate(self.vary.rate(0.04)),
                );
            }
            self.fall = 0.0;
        }
    }

    /// Picking up, throwing, and loose items hitting things.
    fn carrying(&mut self, prev: &Snapshot, snap: &Snapshot, dt: f32) {
        if !matches!(snap.place, Where::Walk { .. }) || zone_of(prev.place) != zone_of(snap.place) {
            return;
        }
        let index_of = |name: &str| {
            snap.items
                .iter()
                .position(|i| i.is_some_and(|i| i.name == name))
        };
        match (prev.carrying, snap.carrying) {
            (None, Some(_)) => self.mix.push(Cue::head(Sound::Pickup).with_gain(0.6)),
            (Some(name), None) => {
                let index = index_of(name);
                if snap.done > prev.done {
                    // Fitted into a socket: the socket makes the sound, the seating is silent.
                    if let Some(q) = index.and_then(|i| self.item_quiet.get_mut(i)) {
                        *q = 1.0;
                    }
                } else {
                    // Let go: the jolt of leaving the hand is not an impact.
                    if let Some(q) = index.and_then(|i| self.item_quiet.get_mut(i)) {
                        *q = 0.1;
                    }
                    self.released = index.map(|i| (i, 0.0));
                }
            }
            _ => {}
        }
        for (i, (now, before)) in snap.items.iter().zip(&prev.items).enumerate() {
            let quiet = &mut self.item_quiet[i];
            *quiet = (*quiet - dt).max(0.0);
            let (Some(now), Some(before)) = (now, before) else {
                continue;
            };
            if dt <= 0.0 {
                continue;
            }
            let moved = now.at - before.at;
            if moved.length() > TELEPORT {
                self.item_velocity[i] = Vec3::ZERO;
                continue;
            }
            let velocity = moved / dt;
            let was = self.item_velocity[i];
            self.item_velocity[i] = velocity;
            if snap.carrying == Some(now.name) {
                continue;
            }
            if let Some((item, age)) = &mut self.released
                && *item == i
            {
                *age += dt;
                if velocity.length() > 3.0 {
                    self.mix.push(Cue::head(Sound::Throw).with_gain(0.6));
                    self.released = None;
                } else if *age > 0.15 {
                    self.released = None;
                }
            }
            let (before_speed, after_speed) = (was.length(), velocity.length());
            let jolt = (velocity - was).length();
            if *quiet <= 0.0 && before_speed > 1.2 && jolt > 1.5 && after_speed < before_speed * 0.7
            {
                *quiet = 0.15;
                let sound = zones::impact(now.name);
                let gain = (before_speed / 6.0).clamp(0.15, 1.0);
                let cue = Cue::at(sound, now.at)
                    .with_gain(gain)
                    .with_rate(self.vary.rate(0.05))
                    .with_variant(self.vary.variant(2));
                self.mix.push(cue);
            }
        }
    }

    /// Puzzle steps, the solve and the machines that run afterwards.
    fn puzzle(&mut self, prev: &Snapshot, snap: &Snapshot) {
        let zone = zone_of(snap.place);
        let same_zone = zone.is_some() && zone == zone_of(prev.place);
        // The valve wheel squeals while it turns.
        let turning = match (snap.aimed, prev.aimed) {
            (Some(now), Some(before)) if same_zone => now.hold > before.hold && now.hold > 0.0,
            _ => false,
        };
        if let Some(level) = self.mix.loop_mut(Sound::ValveSqueal) {
            level.gain = if turning { 0.8 } else { 0.0 };
            level.rate = snap.aimed.map_or(1.0, |a| 0.9 + 0.2 * a.hold);
            level.at = snap.aimed.map(|a| a.focus);
        }

        let used = prev.aimed.map_or(snap.exit, |a| a.focus);
        let anchor = |a: Anchor| match a {
            Anchor::Used => used,
            Anchor::Exit => snap.exit,
            Anchor::Machine => snap.machine,
            Anchor::Lamp => snap.lamp,
        };
        let timed = |director: &mut Self, list: &[Timed]| {
            for t in list {
                let cue = Cue::at(t.sound, anchor(t.anchor)).with_gain(t.gain);
                if t.delay <= 0.0 {
                    director.mix.push(cue);
                } else {
                    director.schedule(snap.time + t.delay, cue);
                }
            }
        };
        if same_zone && matches!(snap.place, Where::Walk { .. }) && snap.done > prev.done {
            if let Some(aimed) = prev.aimed {
                timed(self, zones::step(snap.zone_name, aimed.verb, aimed.kind));
            }
            if snap.solved && !prev.solved {
                timed(self, zones::solved(snap.zone_name));
            }
        }

        // The machine that runs once the puzzle is solved.
        for (i, slot) in self.solved_at.iter_mut().enumerate() {
            if Some(i) != zone {
                continue;
            }
            *slot = match (*slot, snap.solved) {
                (_, false) => None,
                (None, true) if same_zone && !prev.solved => Some(snap.time),
                (None, true) => Some(f32::NEG_INFINITY),
                (Some(at), true) => Some(at),
            };
        }
        for sound in [Sound::LoopProjector, Sound::LoopWater, Sound::LoopHum] {
            if let Some(level) = self.mix.loop_mut(sound) {
                level.gain = 0.0;
            }
        }
        let running = zone
            .and_then(|z| self.solved_at.get(z).copied().flatten())
            .and_then(|at| zones::running(snap.zone_name).map(|r| (at, r)));
        if let Some((at, run)) = running
            && snap.time - at >= run.delay
            && !matches!(snap.place, Where::Ride(_))
        {
            let at = anchor(run.anchor);
            if let Some(level) = self.mix.loop_mut(run.sound) {
                level.gain = run.gain;
                level.rate = 1.0;
                level.at = Some(at);
            }
        }
    }
}

/// Number of variants of `sound`.
fn snap_count(sound: Sound) -> u32 {
    sound.file().1.max(1) as u32
}

#[cfg(test)]
#[path = "director_tests.rs"]
mod tests;
