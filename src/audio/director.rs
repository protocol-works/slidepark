//! Turns successive [`Snapshot`]s into a [`Mix`]: one-shot cues when something happens (a
//! footstep, a pick-up, a puzzle step, a splash) and the levels of the beds and loops. Pure:
//! the same snapshots give the same mix, and nothing here touches an audio device.

use relic::prelude::Vec3;

use super::answers::{self, LAST_LOOK, OMEN, ROUND};
use super::cue::{BEDS, Cue, HALL_BED, HILLSIDE_BED, Mix, Sound};
use super::mix::{Stride, Vary, crossfade, equal_power};
use super::observe::{MAX_ITEMS, Ride, Snapshot, Where};
use super::winding::winding;
use super::zones::{self, Anchor, Timed};
use crate::game::{EBB, Ending};
use crate::zones::{Footfall, ZONES, footfalls};

mod film;
mod hall;
mod plant;
mod rides;

/// Seconds an ambience crossfade takes.
pub const BED_FADE: f32 = 2.5;
/// Level of the hillside bed heard from inside a slide's tube.
const TUBE_HILLSIDE: f32 = 0.4;
/// Most cues waiting for their time: a walk across the hall is about forty.
const MAX_PENDING: usize = 64;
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
    /// Until when the bucket on castors is still heard rolling.
    rolling: f32,
    /// How long the player has been in the plant room under the Deep End, as it is today.
    below_for: f32,
    /// An item just let go, and seconds since: was it thrown?
    released: Option<(usize, f32)>,
    pending: [Option<(f32, Cue)>; MAX_PENDING],
    /// Per zone: game time the puzzle was solved; `-inf` when it was solved before we saw it,
    /// `None` while unsolved.
    solved_at: [Option<f32>; ZONES.len()],
    splashed: bool,
    /// The steps of the hall's visitor, and the game time until which they are on their way.
    footfalls: Vec<Footfall>,
    visitor: f32,
    /// How many things in a row the rider of a slide has struck, and when the last was.
    struck: (u32, f32),
    /// The third lap.
    film: film::Film,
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
            rolling: 0.0,
            below_for: 0.0,
            released: None,
            pending: [None; MAX_PENDING],
            solved_at: [None; ZONES.len()],
            splashed: false,
            footfalls: footfalls(),
            visitor: f32::NEG_INFINITY,
            struck: (0, f32::NEG_INFINITY),
            film: film::Film::default(),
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
        self.film_bed(snap, dt);
        self.rides(&prev, snap);
        self.pass(&prev, snap);
        self.sign(&prev, snap);
        self.player(&prev, snap, dt);
        self.carrying(&prev, snap, dt);
        self.toys(&prev, snap);
        self.by_themselves(&prev, snap);
        self.goggles(&prev, snap);
        self.ending(&prev, snap);
        self.puzzle(&prev, snap);
        self.film(&prev, snap, dt);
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

    /// Plays `list`, each in its time; `used` is what the player touched.
    fn timed(&mut self, snap: &Snapshot, used: Vec3, list: &[Timed]) {
        self.sounds(snap, used, list, (1.0, 1.0));
    }

    /// The same at a gain, from something of a size ([`Cue::size`]).
    fn sounds(&mut self, snap: &Snapshot, used: Vec3, list: &[Timed], (gain, size): (f32, f32)) {
        for t in list {
            let at = match t.anchor {
                Anchor::Used => Some(used),
                Anchor::Head => None,
                Anchor::At(at) => Some(at),
                Anchor::Exit => Some(snap.exit),
                Anchor::Machine => Some(snap.machine),
                Anchor::Lamp => Some(snap.lamp),
            };
            let cue = Cue {
                at,
                ..Cue::head(t.sound)
            }
            .with_gain(t.gain * gain)
            .with_size(size)
            .with_rate(t.rate * self.vary.rate(0.03))
            .with_variant(self.vary.variant(snap_count(t.sound)));
            if t.delay <= 0.0 {
                self.mix.push(cue);
            } else {
                self.schedule(snap.time + t.delay, cue);
            }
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
        if snap.pulls > prev.pulls {
            self.pulled(prev, snap);
        }
        if zone_of(prev.place) != zone_of(snap.place) {
            // A new room: no stride or fall carries over, and items start afresh.
            self.stride = Stride::default();
            self.fall = 0.0;
            self.item_velocity = [Vec3::ZERO; MAX_ITEMS];
            self.released = None;
            // What was still to come in the old room stays there.
            self.pending = (self.pending).map(|p| p.filter(|(_, cue)| cue.at.is_none()));
            self.visitor = f32::NEG_INFINITY;
        }
    }

    /// The ambience: the zone's bed, or the hillside while riding, crossfaded.
    fn beds(&mut self, snap: &Snapshot, dt: f32) {
        let (target, outside) = match snap.place {
            Where::Nowhere => (None, 1.0),
            // Under the sea, until it goes down.
            Where::Walk { .. } if snap.flooded() => (Some(zones::bed("deep-end")), 1.0),
            Where::Title { .. } | Where::Walk { .. } => (Some(zones::bed(film::air(snap))), 1.0),
            // Between the rooms of film one hears the one and then the other, through the wall
            // (`film_bed`).
            Where::Enter { .. } if zones::filmed(snap.zone_name) => {
                (Some(zones::bed(film::air(snap))), 1.0)
            }
            // Climbing in: the room fades as the camera enters the tube.
            Where::Enter { .. } if zones::under(snap.zone_name) => (Some(HALL_BED), TUBE_HILLSIDE),
            Where::Enter { .. } => (Some(HILLSIDE_BED), TUBE_HILLSIDE),
            Where::Ride(ride) if let Some(reel) = rides::film(&ride) => {
                (Some(zones::bed(reel.heard)), 1.0)
            }
            Where::Ride(ride) if ride.under => (Some(zones::bed(ride.heard)), TUBE_HILLSIDE),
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
            let level = if i == HILLSIDE_BED || i >= HALL_BED {
                outside
            } else {
                1.0
            };
            *gain = equal_power(weight) * level;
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
        let surface = film::floor(snap)
            .unwrap_or_else(|| zones::surface(snap.zone_name, snap.pick, snap.feet));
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
                self.timed(snap, snap.feet, answers::landed(surface));
            }
            self.fall = 0.0;
        }
    }

    /// Picking up, throwing, and loose items hitting things.
    fn carrying(&mut self, prev: &Snapshot, snap: &Snapshot, dt: f32) {
        if !matches!(snap.place, Where::Walk { .. }) || zone_of(prev.place) != zone_of(snap.place) {
            return;
        }
        match (prev.carrying, snap.carrying) {
            (None, Some(_)) => self.mix.push(Cue::head(Sound::Pickup).with_gain(0.6)),
            (Some(index), None) => {
                if snap.done > prev.done {
                    // Fitted into a socket: the socket makes the sound, the seating is silent.
                    if let Some(q) = self.item_quiet.get_mut(index) {
                        *q = 1.0;
                    }
                } else {
                    // Let go: the jolt of leaving the hand is not an impact.
                    if let Some(q) = self.item_quiet.get_mut(index) {
                        *q = 0.1;
                    }
                    self.released = Some((index, 0.0));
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
            if snap.carrying == Some(i) {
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
            if *quiet <= 0.0 && snap.zone_name == "hall" {
                self.bumps(snap, i, was, velocity);
            }
            if now.name == "mop bucket" {
                self.rolls_off(snap.time, now.at, was, velocity);
            }
            let quiet = &mut self.item_quiet[i];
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

    /// Throw targets that were hit, things that fell into water, toys that were used, and what came
    /// when it was called.
    fn toys(&mut self, prev: &Snapshot, snap: &Snapshot) {
        if zone_of(snap.place).is_none() || zone_of(prev.place) != zone_of(snap.place) {
            return;
        }
        let (was, now) = (&prev.heard, &snap.heard);
        if now.strikes > was.strikes {
            let (name, at) = now.struck;
            match answers::struck(snap.zone_name, name) {
                Some(list) => self.timed(snap, at, list),
                None => {
                    let cue = Cue::at(zones::impact(name), at).with_rate(self.vary.rate(0.02));
                    self.mix.push(cue.with_gain(0.9));
                }
            }
        }
        if now.splashes > was.splashes {
            let cue = Cue::at(Sound::SplashSmall, now.splash_at)
                .with_gain(0.7)
                .with_rate(self.vary.rate(0.1))
                .with_variant(self.vary.variant(2));
            self.mix.push(cue);
        }
        if now.uses > was.uses {
            let (name, at) = now.used;
            self.timed(snap, at, answers::used(snap.zone_name, name, now.state));
            if name == "visitor counter" && snap.time > self.visitor {
                self.visit(snap.time);
            }
        }
        if now.bearings > was.bearings {
            let (bearing, at) = now.bearing;
            self.timed(snap, at, answers::borne(bearing));
        }
        if now.flows > was.flows
            && let Some(at) = now.flowing
        {
            let sound = zones::drains(snap.zone_name);
            self.mix.push(Cue::at(sound, at).with_gain(0.9));
            self.timed(snap, at, answers::drained(snap.zone_name));
        }
    }

    /// What rooms do without being asked: the bucket that tips, the tube that flickers.
    fn by_themselves(&mut self, prev: &Snapshot, snap: &Snapshot) {
        let here = zone_of(snap.place);
        if here.is_none() || zone_of(prev.place) != here {
            return;
        }
        if let (Some((_, false)), Some((at, true))) = (prev.pail, snap.pail) {
            self.timed(snap, at, answers::POURED);
        }
        if snap.zone_name == "hall" {
            self.hall(prev, snap);
        }
        self.plant(prev, snap);
    }

    /// The end of the second lap: what goes over the greenhouse, by the clock of the show.
    fn ending(&mut self, prev: &Snapshot, snap: &Snapshot) {
        let (was, now) = match (prev.ending, snap.ending) {
            (Ending::Ahead { t: was }, Ending::Ahead { t: now }) if snap.home => {
                if passes(was, now, OMEN.0, OMEN.1) {
                    let wash = Cue::head(Sound::WashPast).with_gain(0.4);
                    self.mix.push(wash.with_rate(0.7));
                }
                return;
            }
            (Ending::Sea { t: was }, Ending::Sea { t: now })
            | (Ending::Evening { t: was }, Ending::Evening { t: now })
            | (Ending::Again { t: was }, Ending::Again { t: now }) => (was, now),
            (_, Ending::Sea { t } | Ending::Evening { t } | Ending::Again { t }) => (0.0, t),
            _ => return,
        };
        // The evening goes on where the sea has ended, and afterwards she only comes by high up.
        let (after, until) = match snap.ending {
            Ending::Evening { .. } => (EBB.1, f32::MAX),
            Ending::Again { .. } => (0.0, 20.0),
            _ => (0.0, f32::MAX),
        };
        // Whoever looks again sees her come round and round; the first time is once only.
        let again = matches!(snap.ending, Ending::Again { .. });
        let due = |when: f32| {
            let (was, now) = (was + after, now + after);
            (was < when && when <= now) || (again && passes(was, now, when, ROUND))
        };
        for t in LAST_LOOK.iter().filter(|t| t.delay < until) {
            if due(t.delay) {
                let cue = Cue::head(t.sound).with_gain(t.gain).with_rate(t.rate);
                self.mix.push(cue);
            }
        }
    }

    /// Puzzle steps, the solve and the machines that run afterwards.
    fn puzzle(&mut self, prev: &Snapshot, snap: &Snapshot) {
        let zone = zone_of(snap.place);
        let same_zone = zone.is_some() && zone == zone_of(prev.place);
        // The valve wheel squeals while it turns, whoever or whatever turns it.
        let turning = match (snap.aimed, prev.aimed) {
            (Some(now), Some(before)) if same_zone && now.focus == before.focus => {
                now.hold != before.hold && now.hold > 0.0
            }
            _ => false,
        };
        if let (true, Some(now), Some(before)) = (turning, snap.aimed, prev.aimed) {
            for mark in winding(snap.zone_name, now.verb, now.focus.x) {
                if before.hold < mark.at && mark.at <= now.hold {
                    let cue = Cue::at(mark.sound, now.focus)
                        .with_gain(mark.gain)
                        .with_rate(mark.rate)
                        .with_variant(self.vary.variant(snap_count(mark.sound)));
                    self.mix.push(cue);
                }
            }
        }
        if same_zone && snap.heard.teeth > prev.heard.teeth {
            self.mix.push(
                Cue {
                    at: Some(snap.heard.tooth_at),
                    ..Cue::head(Sound::ToyClick)
                }
                .with_gain(0.5)
                .with_rate(0.72),
            );
        }
        if let Some(level) = self.mix.loop_mut(Sound::ValveSqueal) {
            level.gain = if turning { 0.8 } else { 0.0 };
            level.rate = snap.aimed.map_or(1.0, |a| 0.9 + 0.2 * a.hold);
            level.at = snap.aimed.map(|a| a.focus);
        }

        let used = prev.aimed.map_or(snap.exit, |a| a.focus);
        if same_zone && matches!(snap.place, Where::Walk { .. }) {
            if snap.done > prev.done
                && let Some(aimed) = prev.aimed
            {
                let list = zones::step(snap.zone_name, aimed.verb, aimed.kind);
                self.timed(snap, used, list);
            }
            if snap.solved && !prev.solved {
                self.timed(snap, used, zones::solved(snap.zone_name));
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
            let at = match run.anchor {
                Anchor::Machine => snap.machine,
                Anchor::Lamp => snap.lamp,
                _ => snap.exit,
            };
            if let Some(level) = self.mix.loop_mut(run.sound) {
                level.gain = run.gain;
                level.rate = 1.0;
                level.at = Some(at);
            }
        }
        self.office(snap);
        self.plant_runs(snap);
        // A tap runs until it is shut.
        if let Some(at) = snap.heard.pouring
            && same_zone
            && let Some(level) = self.mix.loop_mut(Sound::LoopWater)
            && level.gain == 0.0
        {
            level.gain = 0.35;
            level.rate = 1.25;
            level.at = Some(at);
        }
        // Water on its way up or down runs for as long as it takes.
        if let Some(at) = snap.heard.flowing
            && same_zone
            && let Some(level) = self.mix.loop_mut(Sound::LoopWater)
        {
            level.gain = level.gain.max(0.7);
            level.rate = 0.85;
            level.at = Some(at);
        }
    }
}

/// Whether `when`, and every `every` seconds after it, lies between `was` and `now`.
fn passes(was: f32, now: f32, when: f32, every: f32) -> bool {
    ((now - when) / every).floor() > ((was - when) / every).floor()
}

/// Number of variants of `sound`.
fn snap_count(sound: Sound) -> u32 {
    sound.file().1.max(1) as u32
}

#[cfg(test)]
#[path = "director_tests.rs"]
mod tests;
