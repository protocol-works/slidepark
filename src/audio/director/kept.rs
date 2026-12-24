//! What goes on for as long as somebody says so: the loops and the beds that a room keeps going, each in a
//! place of its own, and the tone that rises for ever.

use super::super::cue::{BEDS, CLIMB, Cue, LATE_LOOPS, LOOPS, Listener, LoopLevel, Sound};
use super::super::mix::placed;
use super::super::voices::{Keeps, Voice};
use super::Director;
use crate::interact::film::{self, Climb};

/// One sound that is kept going.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Kept {
    /// Which voice keeps it.
    voice: usize,
    /// Where it comes from, how loud and how fast. Its sound is that of the place it is in.
    cue: film::Cue,
    size: f32,
    tail: (f32, f32),
    /// Seconds since it was last said.
    since: f32,
    /// Whether that was in this frame.
    fresh: bool,
}

impl Kept {
    /// How much of it is left, `0.0..=1.0`.
    fn left(&self) -> f32 {
        let (holds, fades) = self.tail;
        1.0 - ((self.since - holds) / fades).clamp(0.0, 1.0)
    }

    /// What `sound` is to be like for it.
    fn level(&self, sound: Sound) -> LoopLevel {
        let gain = self.cue.gain * self.left();
        // What rolls outside is faster the louder it is.
        let own = if sound == Sound::LoopRoll {
            0.8 + 0.3 * gain
        } else {
            1.0
        };
        LoopLevel {
            gain,
            rate: self.cue.rate.unwrap_or(own),
            at: Some(self.cue.at),
            size: self.size,
        }
    }
}

/// How loud something at `level` is for `listener`.
fn heard(listener: &Listener, level: &LoopLevel) -> f32 {
    let far = level
        .at
        .map_or(1.0, |at| placed(listener, at, level.size).1);
    level.gain * far
}

/// Everything that is kept going: one place for each loop, one for each bed, and one for silence.
#[derive(Clone, Copy, Debug)]
pub(super) struct Slots {
    loops: [Option<Kept>; LOOPS.len()],
    beds: [Option<Kept>; BEDS.len()],
    hush: Option<Kept>,
}

impl Default for Slots {
    fn default() -> Self {
        Self {
            loops: [None; LOOPS.len()],
            beds: [None; BEDS.len()],
            hush: None,
        }
    }
}

impl Slots {
    /// Hears that `voice`, which is number `index`, is kept going as `cue` says. Of what is said by several in one
    /// frame the loudest is heard. A `moment` is something that comes now and then: of those of one voice the last
    /// counts. Anything else is said in every tick, and has not aged when it is.
    pub fn hear(
        &mut self,
        listener: &Listener,
        (index, voice): (usize, &Voice),
        cue: film::Cue,
        moment: bool,
        dt: f32,
    ) {
        let (slot, sound) = match voice.keeps {
            None => return,
            Some(Keeps::Hush) => (Some(&mut self.hush), Sound::LoopHum),
            Some(Keeps::Loop(sound)) => {
                let place = LOOPS.iter().position(|s| *s == sound);
                (place.and_then(|k| self.loops.get_mut(k)), sound)
            }
            Some(Keeps::Bed(sound)) => {
                let place = BEDS.iter().position(|s| *s == sound);
                (place.and_then(|k| self.beds.get_mut(k)), sound)
            }
        };
        let Some(slot) = slot else {
            return;
        };
        let new = Kept {
            voice: index,
            cue,
            size: voice.size,
            tail: voice.tail,
            since: if moment { 0.0 } else { -dt },
            fresh: true,
        };
        let stays = slot.is_some_and(|old| {
            let loud = |kept: &Kept| heard(listener, &kept.level(sound));
            old.fresh && !(moment && old.voice == index) && loud(&old) > loud(&new)
        });
        if !stays {
            *slot = Some(new);
        }
    }

    /// Lets time go by, and lets go of what has faded.
    fn age(&mut self, dt: f32) {
        for slot in self
            .loops
            .iter_mut()
            .chain(&mut self.beds)
            .chain([&mut self.hush])
        {
            if let Some(kept) = slot {
                kept.since += dt;
                kept.fresh = false;
            }
        }
    }

    /// How much of the air of the room is left.
    pub fn air(&self) -> f32 {
        1.0 - self
            .hush
            .map_or(0.0, |kept| (kept.cue.gain * kept.left()).clamp(0.0, 1.0))
    }
}

/// How loud and how fast voice `k` of the five is that make a tone which has climbed `octaves`: each rises
/// through five octaves, and where it begins again nobody hears it. The upper ones are softer than the lower.
pub(super) fn climbs(k: usize, octaves: f32) -> (f32, f32) {
    let voices = CLIMB.len() as f32;
    let up = (k as f32 + octaves).rem_euclid(voices);
    let bell = ((up / voices).powf(0.75) * std::f32::consts::PI).sin();
    (bell * bell, 0.25 * up.exp2())
}

impl Director {
    /// Silences the loops of the last lap, until somebody says otherwise.
    pub(super) fn quiet(&mut self) {
        for level in &mut self.mix.loops[LATE_LOOPS..] {
            level.gain = 0.0;
        }
    }

    /// Lays the tone that rises for ever over the rest.
    pub(super) fn climb(&mut self, climb: Climb) {
        if climb.gain <= 0.0 {
            return;
        }
        for (k, sound) in CLIMB.into_iter().enumerate() {
            let (gain, rate) = climbs(k, climb.octaves);
            self.set_loop(sound, climb.gain * gain, rate);
        }
    }

    /// Writes down what is kept going, once everything else has its level: whatever is louder is heard.
    pub(super) fn keep(&mut self, dt: f32) {
        let slots = &mut self.film.slots;
        slots.age(dt);
        let listener = self.mix.listener;
        for ((slot, level), sound) in slots.loops.iter_mut().zip(&mut self.mix.loops).zip(LOOPS) {
            let kept = slot.map(|kept| kept.level(sound));
            if sound == Sound::LoopRoll {
                *level = kept.unwrap_or(LoopLevel {
                    gain: 0.0,
                    rate: 0.8,
                    at: None,
                    size: 1.0,
                });
            } else if let Some(kept) =
                kept.filter(|kept| heard(&listener, kept) > heard(&listener, level))
            {
                *level = kept;
            }
            if slot.is_some_and(|kept| kept.left() <= 0.0) {
                *slot = None;
            }
        }
        let air = slots.air();
        for (slot, gain) in slots.beds.iter().zip(&mut self.mix.beds) {
            *gain = (*gain * air).max(slot.map_or(0.0, |kept| kept.cue.gain * kept.left()));
        }
    }

    /// Lets go of all of it: the room it belongs to is not there any more. What was silent of its air stays so.
    pub(super) fn let_go(&mut self) {
        let air = self.film.slots.air();
        if air < 1.0 {
            // Now, and for as long as it takes to fade.
            for level in self.bed_levels.iter_mut().chain(&mut self.mix.beds) {
                *level *= air;
            }
        }
        self.film.slots = Slots::default();
    }

    /// A one-shot of the last lap, in the head.
    pub(super) fn softly(&mut self, sound: Sound, gain: f32, rate: f32) {
        self.mix
            .push(Cue::head(sound).with_gain(gain).with_rate(rate));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nobody hears one of the five begin or end, however far the tone has climbed or sunk.
    #[test]
    fn the_tone_rises_for_ever_and_never_jumps() {
        for k in 0..CLIMB.len() {
            let (mut last, mut peak) = (climbs(k, -7.0), 0.0_f32);
            for step in 1..=14_000 {
                let now = climbs(k, -7.0 + step as f32 * 0.001);
                peak = peak.max(now.0);
                assert!((now.0 - last.0).abs() < 0.004, "{k}: {last:?} to {now:?}");
                if now.1 < last.1 {
                    assert!(now.0 < 1e-3 && last.0 < 1e-3, "{k} falls where it is heard");
                } else {
                    assert!(now.1 / last.1 < 1.001, "{k}: {last:?} to {now:?}");
                }
                last = now;
            }
            assert!(peak > 0.99);
        }
        // After an octave the whole of it is where it was.
        let chord = |octaves: f32| {
            let mut all: Vec<_> = (0..CLIMB.len()).map(|k| climbs(k, octaves)).collect();
            all.sort_by(|a, b| a.1.total_cmp(&b.1));
            all
        };
        for (a, b) in chord(0.3).into_iter().zip(chord(1.3)) {
            assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3);
        }
    }
}
