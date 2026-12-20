//! The game's sounds as plain data: which sounds exist, which files hold them, and the
//! [`Cue`]s and loop levels the director hands to the output. No audio-library types.

use relic::prelude::Vec3;

/// Every sound the game plays. Variants with several files are picked from in turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    // Ambience beds (stereo loops).
    /// Wind through the dome slit, creaks.
    AmbObservatory,
    /// Drips, birds outside, insects, ticking glass.
    AmbGreenhouse,
    /// A vast empty hall, distant pigeons.
    AmbCinema,
    /// Pigeons in the rafters, wind, a loose sheet of tin.
    AmbDepot,
    /// Evening breeze, birds and crickets on the hillside (the rides).
    AmbHillside,
    /// Fluorescent tubes, a far duct, a drip: the hall and the tubes under the hill.
    AmbHall,
    /// Sheeting stirring in a draught and something vast calling a long way off.
    AmbWhale,
    /// Drops falling with very long echoes.
    AmbCistern,
    /// The bottom of a pool.
    AmbDeepEnd,
    /// Small waves against posts in the evening, and gulls.
    AmbSea,
    // Rides.
    /// Water rushing in the flume (loop).
    RideFlume,
    /// The hollow resonance inside the tube (loop).
    RideTube,
    /// The splash at the end of a slide.
    RideSplash,
    /// The tram's motor hum (loop).
    TramMotor,
    /// The tram's wheels over rail joints (loop).
    TramClatter,
    /// The tram bell.
    TramBell,
    /// The tram's door.
    TramDoor,
    // The player.
    /// A footstep on stone.
    StepStone,
    /// A footstep on wood.
    StepWood,
    /// A step wading through shallow water.
    StepWater,
    /// Pushing off for a jump.
    Jump,
    /// Landing on a hard floor.
    Land,
    /// Landing in shallow water.
    LandWater,
    // Carrying.
    /// Picking something up.
    Pickup,
    /// Throwing something.
    Throw,
    /// A metal thing hitting the floor.
    ImpactMetal,
    /// A wooden thing hitting the floor.
    ImpactWood,
    /// A book or a tub hitting the floor.
    ImpactSoft,
    /// A ceramic thing hitting the floor.
    ImpactCeramic,
    /// Something full of air bouncing.
    ImpactBall,
    /// Something light and hollow hitting the floor.
    ImpactPlastic,
    /// Something falling into water.
    SplashSmall,
    /// A bell that was hit.
    BellRing,
    /// The building site's hooter.
    SiteHooter,
    /// Something vast answering it.
    WhaleAnswer,
    /// A dial or a switch moving on by one.
    ToyClick,
    /// The goggles switched on.
    GogglesOn,
    /// The goggles switched off.
    GogglesOff,
    /// The goggles' tube (loop, while they are on).
    LoopStatic,
    /// Something fitted into its socket.
    SocketClunk,
    // Puzzles.
    /// A valve wheel being turned (loop, while held).
    ValveSqueal,
    /// The valve opening and water starting through the pipes.
    ValveOpen,
    /// A barrier arm swinging up.
    BarrierCreak,
    /// A timber flume section laid in place.
    TimberLaid,
    /// A lever pulled.
    LeverClank,
    /// Water starting to run along a channel.
    WaterStart,
    /// A barrier chain swinging loose.
    ChainSwing,
    /// A film can set into the hoist.
    FilmCan,
    /// The hoist chain rattling up.
    HoistChain,
    /// The projector starting.
    ProjectorStart,
    /// A roller shutter rolling up.
    ShutterUp,
    /// A porcelain fuse seated.
    FuseSeat,
    /// A knife switch thrown.
    KnifeSwitch,
    /// Lamps coming on with a rising hum.
    PowerOn,
    /// A lattice gate folding open.
    GateSlide,
    /// A tank running out through its drain.
    PoolDrain,
    /// A swimming pool running out, for nearly half a minute.
    PoolWhirl,
    /// An iron grating dragged over tiles.
    GrateDrag,
    /// A projector running (loop).
    LoopProjector,
    /// Water running (loop).
    LoopWater,
    /// Electrical hum (loop).
    LoopHum,
    // What answers under the hill.
    /// Something soft landing flat on water.
    WetSlap,
    /// A wet bare foot on concrete.
    StepBare,
    /// One drop falling into still water.
    Drip,
    /// A lot of water going from one side to the other.
    Slosh,
    /// A fluorescent tube flickering on.
    TubeCatch,
    /// An empty tin hitting the floor.
    ImpactTin,
    /// A ladder going over until something stops it.
    LadderOver,
    /// Water hammer in a pipe.
    PipeKnock,
    /// A pipe coughing up air before its water.
    WaterCough,
    /// Lamps on a string touching.
    GlassClink,
    /// Papers and chips whirled up and settling.
    PaperWhirl,
    /// One slow stroke of a big bell.
    BellToll,
    /// A rubber duck.
    DuckSqueak,
    /// A diving board drumming.
    BoardTwang,
    /// Flakes of paint pattering down.
    Flakes,
    /// A locker that has a pool in it.
    LockerSlosh,
    /// A bucket tipping out all it holds.
    BucketTip,
    /// A glasshouse under pressure.
    IronGroan,
    /// Something vast going past under water.
    WashPast,
    /// Her hum, close to the glass, while she looks in.
    WhaleLook,
    /// Weed dragged along the panes.
    GlassBrush,
    /// A lifeguard's whistle, and the hall it is blown in.
    PoolWhistle,
    /// A bucket on castors, rolling off over concrete.
    Castors,
    // Title.
    /// The sting under the logo.
    TitleSting,
    /// The glide from the title to the player.
    TitleWhoosh,
}

impl Sound {
    /// Every sound, in a fixed order ([`Self::index`] is the position in it).
    pub const ALL: [Sound; 86] = [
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
        Sound::RideFlume,
        Sound::RideTube,
        Sound::RideSplash,
        Sound::TramMotor,
        Sound::TramClatter,
        Sound::TramBell,
        Sound::TramDoor,
        Sound::StepStone,
        Sound::StepWood,
        Sound::StepWater,
        Sound::Jump,
        Sound::Land,
        Sound::LandWater,
        Sound::Pickup,
        Sound::Throw,
        Sound::ImpactMetal,
        Sound::ImpactWood,
        Sound::ImpactSoft,
        Sound::ImpactCeramic,
        Sound::ImpactBall,
        Sound::ImpactPlastic,
        Sound::SplashSmall,
        Sound::BellRing,
        Sound::SiteHooter,
        Sound::WhaleAnswer,
        Sound::ToyClick,
        Sound::GogglesOn,
        Sound::GogglesOff,
        Sound::LoopStatic,
        Sound::SocketClunk,
        Sound::ValveSqueal,
        Sound::ValveOpen,
        Sound::BarrierCreak,
        Sound::TimberLaid,
        Sound::LeverClank,
        Sound::WaterStart,
        Sound::ChainSwing,
        Sound::FilmCan,
        Sound::HoistChain,
        Sound::ProjectorStart,
        Sound::ShutterUp,
        Sound::FuseSeat,
        Sound::KnifeSwitch,
        Sound::PowerOn,
        Sound::GateSlide,
        Sound::PoolDrain,
        Sound::PoolWhirl,
        Sound::GrateDrag,
        Sound::LoopProjector,
        Sound::LoopWater,
        Sound::LoopHum,
        Sound::WetSlap,
        Sound::StepBare,
        Sound::Drip,
        Sound::Slosh,
        Sound::TubeCatch,
        Sound::ImpactTin,
        Sound::LadderOver,
        Sound::PipeKnock,
        Sound::WaterCough,
        Sound::GlassClink,
        Sound::PaperWhirl,
        Sound::BellToll,
        Sound::DuckSqueak,
        Sound::BoardTwang,
        Sound::Flakes,
        Sound::LockerSlosh,
        Sound::BucketTip,
        Sound::IronGroan,
        Sound::WashPast,
        Sound::WhaleLook,
        Sound::GlassBrush,
        Sound::PoolWhistle,
        Sound::Castors,
        Sound::TitleSting,
        Sound::TitleWhoosh,
    ];

    /// Position in [`Self::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }

    /// The file stem under `assets/audio/` and how many numbered variants it has (`0` for a
    /// single file `<stem>.<ext>`, `n` for `<stem>_1` to `<stem>_n`).
    pub fn file(self) -> (&'static str, usize) {
        match self {
            Sound::AmbObservatory => ("amb_observatory", 0),
            Sound::AmbGreenhouse => ("amb_greenhouse", 0),
            Sound::AmbCinema => ("amb_cinema", 0),
            Sound::AmbDepot => ("amb_depot", 0),
            Sound::AmbHillside => ("amb_hillside", 0),
            Sound::AmbHall => ("amb_hall", 0),
            Sound::AmbWhale => ("amb_whale", 0),
            Sound::AmbCistern => ("amb_cistern", 0),
            Sound::AmbDeepEnd => ("amb_deep_end", 0),
            Sound::AmbSea => ("amb_sea", 0),
            Sound::RideFlume => ("ride_flume", 0),
            Sound::RideTube => ("ride_tube", 0),
            Sound::RideSplash => ("ride_splash", 0),
            Sound::TramMotor => ("tram_motor", 0),
            Sound::TramClatter => ("tram_clatter", 0),
            Sound::TramBell => ("tram_bell", 0),
            Sound::TramDoor => ("tram_door", 0),
            Sound::StepStone => ("step_stone", 4),
            Sound::StepWood => ("step_wood", 4),
            Sound::StepWater => ("step_water", 4),
            Sound::Jump => ("jump", 0),
            Sound::Land => ("land", 0),
            Sound::LandWater => ("land_water", 0),
            Sound::Pickup => ("pickup", 0),
            Sound::Throw => ("throw", 0),
            Sound::ImpactMetal => ("impact_metal", 2),
            Sound::ImpactWood => ("impact_wood", 2),
            Sound::ImpactSoft => ("impact_soft", 2),
            Sound::ImpactCeramic => ("impact_ceramic", 2),
            Sound::ImpactBall => ("impact_ball", 2),
            Sound::ImpactPlastic => ("impact_plastic", 2),
            Sound::SplashSmall => ("splash_small", 2),
            Sound::BellRing => ("bell_ring", 0),
            Sound::SiteHooter => ("site_hooter", 0),
            Sound::WhaleAnswer => ("whale_answer", 0),
            Sound::ToyClick => ("toy_click", 0),
            Sound::GogglesOn => ("goggles_on", 0),
            Sound::GogglesOff => ("goggles_off", 0),
            Sound::LoopStatic => ("loop_static", 0),
            Sound::SocketClunk => ("socket_clunk", 0),
            Sound::ValveSqueal => ("valve_squeal", 0),
            Sound::ValveOpen => ("valve_open", 0),
            Sound::BarrierCreak => ("barrier_creak", 0),
            Sound::TimberLaid => ("timber_laid", 0),
            Sound::LeverClank => ("lever_clank", 0),
            Sound::WaterStart => ("water_start", 0),
            Sound::ChainSwing => ("chain_swing", 0),
            Sound::FilmCan => ("film_can", 0),
            Sound::HoistChain => ("hoist_chain", 0),
            Sound::ProjectorStart => ("projector_start", 0),
            Sound::ShutterUp => ("shutter_up", 0),
            Sound::FuseSeat => ("fuse_seat", 0),
            Sound::KnifeSwitch => ("knife_switch", 0),
            Sound::PowerOn => ("power_on", 0),
            Sound::GateSlide => ("gate_slide", 0),
            Sound::PoolDrain => ("pool_drain", 0),
            Sound::PoolWhirl => ("pool_whirl", 0),
            Sound::GrateDrag => ("grate_drag", 0),
            Sound::LoopProjector => ("loop_projector", 0),
            Sound::LoopWater => ("loop_water", 0),
            Sound::LoopHum => ("loop_hum", 0),
            Sound::WetSlap => ("wet_slap", 0),
            Sound::StepBare => ("step_bare", 4),
            Sound::Drip => ("drip", 2),
            Sound::Slosh => ("slosh", 0),
            Sound::TubeCatch => ("tube_catch", 2),
            Sound::ImpactTin => ("impact_tin", 2),
            Sound::LadderOver => ("ladder_over", 0),
            Sound::PipeKnock => ("pipe_knock", 2),
            Sound::WaterCough => ("water_cough", 0),
            Sound::GlassClink => ("glass_clink", 0),
            Sound::PaperWhirl => ("paper_whirl", 0),
            Sound::BellToll => ("bell_toll", 0),
            Sound::DuckSqueak => ("duck_squeak", 2),
            Sound::BoardTwang => ("board_twang", 0),
            Sound::Flakes => ("flakes", 0),
            Sound::LockerSlosh => ("locker_slosh", 0),
            Sound::BucketTip => ("bucket_tip", 0),
            Sound::IronGroan => ("iron_groan", 0),
            Sound::WashPast => ("wash_past", 0),
            Sound::WhaleLook => ("whale_look", 0),
            Sound::GlassBrush => ("glass_brush", 0),
            Sound::PoolWhistle => ("pool_whistle", 0),
            Sound::Castors => ("castors", 0),
            Sound::TitleSting => ("title_sting", 0),
            Sound::TitleWhoosh => ("title_whoosh", 0),
        }
    }

    /// Whether the sound is a seamless loop (played with a loop region over the whole file).
    #[cfg(test)]
    pub fn is_loop(self) -> bool {
        matches!(
            self,
            Sound::AmbObservatory
                | Sound::AmbGreenhouse
                | Sound::AmbCinema
                | Sound::AmbDepot
                | Sound::AmbHillside
                | Sound::AmbHall
                | Sound::AmbWhale
                | Sound::AmbCistern
                | Sound::AmbDeepEnd
                | Sound::AmbSea
                | Sound::LoopStatic
                | Sound::RideFlume
                | Sound::RideTube
                | Sound::TramMotor
                | Sound::TramClatter
                | Sound::ValveSqueal
                | Sound::LoopProjector
                | Sound::LoopWater
                | Sound::LoopHum
        )
    }
}

/// The ambience beds, in the order of [`Mix::beds`].
pub const BEDS: [Sound; 10] = [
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
];

/// The bed of the hillside, which the rides use.
pub const HILLSIDE_BED: usize = 4;

/// The bed of the Landing Hall, which the rides under the hill use.
pub const HALL_BED: usize = 5;

/// The continuous sounds whose level and rate the director sets every frame, in the order of
/// [`Mix::loops`].
pub const LOOPS: [Sound; 9] = [
    Sound::RideFlume,
    Sound::RideTube,
    Sound::TramMotor,
    Sound::TramClatter,
    Sound::ValveSqueal,
    Sound::LoopProjector,
    Sound::LoopWater,
    Sound::LoopHum,
    Sound::LoopStatic,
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
}

/// Where the listener is: the camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listener {
    /// Ear position.
    pub eye: Vec3,
    /// Unit view direction.
    pub forward: Vec3,
}

impl Default for Listener {
    fn default() -> Self {
        Self {
            eye: Vec3::ZERO,
            forward: Vec3::NEG_Z,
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
            }; LOOPS.len()],
            listener: Listener::default(),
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
