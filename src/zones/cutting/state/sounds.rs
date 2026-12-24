//! What one hears of the takes while their time goes by, either way.

use relic::prelude::*;

use super::super::plan::{Bay, HUBS, WAY_OUT};
use super::super::{take, tower};
use super::Cutting;
use crate::interact::film::Acts;

/// When the diver meets the water, and when the gust comes.
const DIVES: f32 = 5.0;
const BLOWS: f32 = 7.3;
/// Over the deck.
const DECK: Vec3 = Vec3::new(1.6, 3.0, -3.5);
/// Seconds of a take per second at which its film runs as loud as it does.
const LOUD: f32 = 3.0;

/// Calls out what is heard of `room`, whose takes were at `was` and go by at `speeds`.
pub fn hear(room: &Cutting, was: [f32; 3], speeds: [f32; 3], acts: &mut Acts) {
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
            acts.cue("cutting-film", HUBS[index], 0.55 * gain);
        }
    }
    let runs = tower::water(room.t(Bay::Tower));
    if runs > 0.05 {
        // It hums on, softly, while time stands still.
        let still = if room.stands(Bay::Tower) { 0.35 } else { 1.0 };
        acts.cue("cutting-water", WAY_OUT, 0.7 * runs * still);
    }
}
