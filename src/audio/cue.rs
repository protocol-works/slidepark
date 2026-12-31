//! What the director hands to the output, as plain data: [`Cue`]s, and the levels of the beds and
//! loops. No audio-library types.

use relic::prelude::Vec3;

pub use super::sound::Sound;
use super::zones::Room;

/// The ambience beds, in the order of [`Mix::beds`].
pub const BEDS: [Sound; 14] = [
    Sound::AmbObservatory,
    Sound::AmbGreenhouse,
    Sound::AmbCinema,
    Sound::AmbDepot,
    Sound::AmbHillside,
    Sound::AmbHall,
    Sound::AmbWhale,
    Sound::AmbCistern,
    Sound::AmbDeepEnd,
    Sound::AmbSea,
    Sound::AmbFilm,
    Sound::AmbHigh,
    Sound::AmbBath,
    Sound::AmbShallows,
];

/// The bed of the hillside, which the rides use.
pub const HILLSIDE_BED: usize = 4;

/// The bed of 1936, which lies over that of the room.
pub const FILM_BED: usize = 10;

/// The bed of the Landing Hall, which the rides under the hill use.
pub const HALL_BED: usize = 5;

/// The bed of the Deep End, which is that of all deep water.
pub const DEEP_BED: usize = 8;

/// The bed over the clouds, that of the bath and that of the shallows, all of the last lap.
pub const HIGH_BED: usize = 11;
/// See [`HIGH_BED`].
pub const BATH_BED: usize = 12;
/// See [`HIGH_BED`].
pub const SHALLOWS_BED: usize = 13;

/// The continuous sounds whose level and rate the director sets every frame, in the order of
/// [`Mix::loops`].
pub const LOOPS: [Sound; 24] = [
    Sound::RideFlume,
    Sound::RideTube,
    Sound::TramMotor,
    Sound::TramClatter,
    Sound::ValveSqueal,
    Sound::LoopProjector,
    Sound::LoopWater,
    Sound::LoopHum,
    Sound::LoopStatic,
    Sound::LoopGloves,
    Sound::LoopApplause,
    Sound::LoopGate,
    Sound::LoopRoll,
    Sound::LoopWaltz,
    // From here on those of the last lap: silent, unless somebody says in every frame how loud.
    Sound::LoopGlass,
    Sound::LoopRobes,
    Sound::SummerSong,
    Sound::SummerThin,
    Sound::ToneGlass,
    Sound::ToneGlass1,
    Sound::ToneGlass2,
    Sound::ToneGlass3,
    Sound::ToneGlass4,
    Sound::ToneGlass5,
];

/// Where those of the last lap begin in [`LOOPS`].
pub const LATE_LOOPS: usize = 14;

/// The five voices of the tone that rises for ever.
pub const CLIMB: [Sound; 5] = [
    Sound::ToneGlass1,
    Sound::ToneGlass2,
    Sound::ToneGlass3,
    Sound::ToneGlass4,
    Sound::ToneGlass5,
];

/// One sound to start now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    /// What to play.
    pub sound: Sound,
    /// Where it comes from, in the active scene's coordinates; `None` plays it in the head
    /// (the player's own body, the title).
    pub at: Option<Vec3>,
    /// Linear gain, `0.0..=1.0` before distance.
    pub gain: f32,
    /// Playback rate (pitch), `1.0` is as recorded.
    pub rate: f32,
    /// Which variant to play when the sound has several: any number, taken modulo the count.
    pub variant: u32,
    /// How many times as far as something in the hand it carries: `1.0` for that, more for a sea.
    pub size: f32,
}

impl Cue {
    /// `sound` in the head at full level.
    pub fn head(sound: Sound) -> Self {
        Self {
            sound,
            at: None,
            gain: 1.0,
            rate: 1.0,
            variant: 0,
            size: 1.0,
        }
    }

    /// `sound` from `at` at full level.
    pub fn at(sound: Sound, at: Vec3) -> Self {
        Self {
            at: Some(at),
            ..Self::head(sound)
        }
    }

    /// With linear gain `gain`.
    pub fn with_gain(mut self, gain: f32) -> Self {
        self.gain = gain;
        self
    }

    /// With playback rate `rate`.
    pub fn with_rate(mut self, rate: f32) -> Self {
        self.rate = rate;
        self
    }

    /// With variant `variant`.
    pub fn with_variant(mut self, variant: u32) -> Self {
        self.variant = variant;
        self
    }

    /// Carrying `size` times as far.
    pub fn with_size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

/// The level of one continuous sound.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LoopLevel {
    /// Linear gain before distance; `0.0` is silent.
    pub gain: f32,
    /// Playback rate.
    pub rate: f32,
    /// Where it comes from, or `None` for in the head.
    pub at: Option<Vec3>,
    /// See [`Cue::size`].
    pub size: f32,
}

/// Where the listener is: the camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listener {
    /// Ear position.
    pub eye: Vec3,
    /// Unit view direction.
    pub forward: Vec3,
    /// Which way the head is up.
    pub up: Vec3,
}

impl Default for Listener {
    fn default() -> Self {
        Self {
            eye: Vec3::ZERO,
            forward: Vec3::NEG_Z,
            up: Vec3::Y,
        }
    }
}

/// Everything the output needs for one frame: the cues to start and the target levels of
/// the beds and loops. The director owns one and refills it in place.
#[derive(Clone, Debug, PartialEq)]
pub struct Mix {
    /// Sounds to start this frame (cleared by the director at the start of each frame).
    pub cues: Vec<Cue>,
    /// Gain of each of [`BEDS`].
    pub beds: [f32; BEDS.len()],
    /// Level of each of [`LOOPS`].
    pub loops: [LoopLevel; LOOPS.len()],
    /// The listener.
    pub listener: Listener,
    /// How the place the listener is in echoes.
    pub room: Room,
}

impl Default for Mix {
    fn default() -> Self {
        Self {
            cues: Vec::with_capacity(MAX_CUES),
            beds: [0.0; BEDS.len()],
            loops: [LoopLevel {
                gain: 0.0,
                rate: 1.0,
                at: None,
                size: 1.0,
            }; LOOPS.len()],
            listener: Listener::default(),
            room: Room::OPEN,
        }
    }
}

/// Most cues started in one frame; more are dropped (the queue never grows).
pub const MAX_CUES: usize = 16;

impl Mix {
    /// Queues `cue`, unless the frame already has [`MAX_CUES`].
    pub fn push(&mut self, cue: Cue) {
        if self.cues.len() < MAX_CUES {
            self.cues.push(cue);
        }
    }

    /// The level slot of `sound`, if it is one of [`LOOPS`].
    pub fn loop_mut(&mut self, sound: Sound) -> Option<&mut LoopLevel> {
        let index = LOOPS.iter().position(|s| *s == sound)?;
        self.loops.get_mut(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sound_table_is_in_index_order_and_loops_are_marked() {
        for (i, sound) in Sound::ALL.iter().enumerate() {
            assert_eq!(sound.index(), i, "{sound:?}");
        }
        assert!(BEDS.iter().chain(&LOOPS).all(|s| s.is_loop()));
        assert!(!Sound::RideSplash.is_loop());
    }

    #[test]
    fn the_cue_queue_is_bounded() {
        let mut mix = Mix::default();
        for _ in 0..MAX_CUES * 2 {
            mix.push(Cue::head(Sound::Jump));
        }
        assert_eq!(mix.cues.len(), MAX_CUES);
        assert!(mix.loop_mut(Sound::LoopHum).is_some());
        assert!(mix.loop_mut(Sound::Jump).is_none());
    }
}
