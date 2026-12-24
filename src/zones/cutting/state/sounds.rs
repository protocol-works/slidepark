//! What one hears of the takes while their time goes by, either way. A splash that stands makes no sound at all.

use relic::prelude::*;

use super::super::plan::{Bay, HUBS, MIDDLE, WAY_OUT, ease};
use super::super::{gust, take, tower};
use super::{Cutting, Hold};
use crate::interact::film::Acts;

/// When the diver meets the water, and when the gust comes.
const DIVES: f32 = 5.0;
const BLOWS: f32 = 7.3;
/// Over the deck.
const DECK: Vec3 = Vec3::new(1.6, 3.0, -3.5);
/// Seconds of a take per second at which its film runs as loud as it does.
const LOUD: f32 = 3.0;
/// How loud the crown of the splash is at its highest, how much of that what springs back is, and how fast it is played
/// forwards and backwards.
const CROWN: (f32, f32) = (0.45, 0.6);
const RATES: (f32, f32) = (0.6, 0.52);
/// The notes of everything that goes up here, one after the other, and seconds of its take between them for whoever
/// rides up on the airbed.
const NOTES: [f32; 6] = [0.75, 0.842, 0.945, 1.124, 1.261, 1.5];
const CLIMBS: f32 = 1.25;
/// Seconds after the padlock: when everything flies up, when the first note goes away into the tunnel, and how long it
/// is from one to the next.
const LETS_GO: (f32, f32, f32) = (0.3, 1.0, 1.1);

/// Calls out what is heard of `room` in a tick of `dt` seconds. Its takes were at `was` and go by at `speeds`.
pub fn hear(room: &Cutting, was: [f32; 3], speeds: [f32; 3], dt: f32, acts: &mut Acts) {
    let passes = |bay: Bay, at: f32| (was[bay as usize] < at) != (room.t(bay) < at);
    if passes(Bay::Pool, DIVES) {
        acts.cue("cutting-dive", take::ENTRY, 0.9);
    }
    if passes(Bay::Deck, BLOWS) {
        acts.cue("cutting-gust", DECK, 0.8);
    }
    for (index, speed) in speeds.into_iter().enumerate() {
        let gain = (speed.abs() / LOUD).min(1.0).sqrt();
        if gain > 0.12 {
            acts.keep("cutting-film", HUBS[index], 0.55 * gain, 1.0);
        }
    }
    let runs = tower::water(room.t(Bay::Tower));
    if runs > 0.05 {
        // It hums on, softly, while time stands still.
        let still = if room.stands(Bay::Tower) { 0.35 } else { 1.0 };
        acts.keep("cutting-water", WAY_OUT, 0.7 * runs * still, 1.0);
    }
    splash(room, speeds[Bay::Pool as usize], acts);
    airbed(room, was[Bay::Deck as usize], acts);
    // What there was opens like a fan.
    let stands = Bay::ALL.iter().all(|bay| room.stands(*bay));
    if stands && room.fan > 0.0 && room.fan < 0.2 * dt {
        acts.cue("cutting-fan", MIDDLE + Vec3::Y * 5.0, 1.0);
    }
    if room.unlocked {
        lets_go(room.lets_go, dt, acts);
    }
}

/// How loud the splash is at `t` of its take, while that goes by at `speed`.
pub fn crown(t: f32, speed: f32) -> f32 {
    let high = take::crown(t).map_or(0.0, |(_, high)| high);
    let springs = CROWN.1 * take::jet(t).unwrap_or(0.0);
    CROWN.0 * high.max(springs).max(0.0) * (speed.abs() / LOUD).min(1.0).sqrt()
}

/// The splash, for as long as somebody turns its wheel, whichever way.
fn splash(room: &Cutting, speed: f32, acts: &mut Acts) {
    let gain = crown(room.t(Bay::Pool), speed);
    if gain > 0.01 {
        let rate = if speed > 0.0 { RATES.0 } else { RATES.1 };
        acts.keep("cutting-crown", take::ENTRY, gain, rate);
    }
}

/// The airbed comes down on that; and time that runs back takes it up again, with whoever lies on it.
fn airbed(room: &Cutting, was: f32, acts: &mut Acts) {
    let now = room.t(Bay::Deck);
    let at = gust::flyer(gust::CARPET, now).position;
    if was < gust::DOWN && gust::DOWN <= now {
        acts.note("late-ball", at, 0.35, 0.6);
        acts.note("late-slosh", at, 0.25, 0.9);
    }
    if room.hold != Hold::Flies {
        return;
    }
    let lifts = |from: f32| now < from && from <= was;
    if lifts(gust::DOWN - 0.15) {
        acts.note("late-breath", at, 0.4, 0.75);
    }
    for (k, note) in NOTES.into_iter().enumerate() {
        if lifts(gust::DOWN - 0.6 - CLIMBS * k as f32) {
            acts.note("late-note", at, 0.5, note);
        }
    }
}

/// The afternoon lets go: all the paper flies up, and six notes go away into the tunnel.
fn lets_go(since: f32, dt: f32, acts: &mut Acts) {
    let passes = |at: f32| since - dt < at && at <= since;
    let (up, first, next) = LETS_GO;
    if passes(up) {
        acts.note("late-paper", MIDDLE + Vec3::Y * 4.0, 0.6, 1.1);
    }
    for (k, note) in NOTES.into_iter().enumerate() {
        if passes(first + next * k as f32) {
            let far = WAY_OUT + Vec3::new(0.0, 1.0, -1.6 * k as f32);
            let fades = 1.0 - 0.5 * ease(k as f32, 0.0, 6.0);
            acts.note("late-note", far, 0.8 * fades, note);
        }
    }
    if passes(first + next * 6.0) {
        acts.note("late-chord", WAY_OUT + Vec3::Y, 0.3, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A splash that stands is silent, and one that goes by is as loud as it is high.
    #[test]
    fn it_only_sounds_while_time_goes() {
        for tick in 0..400 {
            let t = tick as f32 * 0.05;
            assert_eq!(crown(t, 0.0), 0.0);
            assert!(crown(t, 9.0) <= CROWN.0 && crown(t, 9.0) == crown(t, -9.0));
        }
        assert!(crown(take::CROWN, LOUD) > 0.44 && crown(take::SPRING, LOUD) > 0.25);
    }
}
