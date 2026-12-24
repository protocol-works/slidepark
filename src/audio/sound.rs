//! Every sound of the game: its name and the files that hold it.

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
    // The summer of 1936.
    /// The whirr of a projector and the crackle of a film, over a whole room.
    AmbFilm,
    /// A clap of one pair of gloves.
    ClapGlove,
    /// A few pairs of gloves clapping (loop).
    LoopGloves,
    /// A whole house of them (loop).
    LoopApplause,
    /// A strip of film rattling through its gate (loop).
    LoopGate,
    /// Something round and huge, rolling (loop).
    LoopRoll,
    /// A waltz from a gramophone (loop).
    LoopWaltz,
    /// A projector thrown into gear: the goggles go to 1936.
    FilmOn,
    /// It runs down, and the end of the film flaps.
    FilmOff,
    /// A whole sea getting up.
    SeaRise,
    /// A painted sky tearing from top to bottom.
    CanvasRips,
    /// A sheet of steel that is thunder.
    ThunderSheet,
    /// One full, deep note of a piano.
    PianoNote,
    /// Two bars of the waltz, by the piano itself.
    PianoWaltz,
    /// The frame of the piano creaks and its strings hum.
    PianoGroan,
    /// The piano hits a wall in passing.
    PianoKnock,
    /// The piano arrives.
    PianoCrash,
    /// It arrives in a bed.
    BedSprings,
    /// Four bars of the song of that summer out of a boombox, and the same out of headphones.
    SummerSong,
    /// See [`Self::SummerSong`].
    SummerThin,
    // Title.
    /// The sting under the logo.
    TitleSting,
    /// The glide from the title to the player.
    TitleWhoosh,
    // The last lap.
    /// Air a long way up, over the clouds (stereo loop).
    AmbHigh,
    /// A tiled bath with nobody in it: drops, and water that hardly moves (stereo loop).
    AmbBath,
    /// Small laps of shallow water, now here and now there (stereo loop).
    AmbShallows,
    /// The four chords of the summer song on the rims of glasses, four times as slow (loop).
    LoopGlass,
    /// Many damp slippers on tiles (loop).
    LoopRobes,
    /// One glass that sounds and does not stop (loop).
    ToneGlass,
    /// The same once more, for each of five that sound at once.
    ToneGlass1,
    /// The second of them.
    ToneGlass2,
    /// The third.
    ToneGlass3,
    /// The fourth.
    ToneGlass4,
    /// The fifth.
    ToneGlass5,
}

impl Sound {
    /// Every sound, in a fixed order ([`Self::index`] is the position in it).
    pub const ALL: [Sound; 117] = [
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
        Sound::AmbFilm,
        Sound::ClapGlove,
        Sound::LoopGloves,
        Sound::LoopApplause,
        Sound::LoopGate,
        Sound::LoopRoll,
        Sound::LoopWaltz,
        Sound::FilmOn,
        Sound::FilmOff,
        Sound::SeaRise,
        Sound::CanvasRips,
        Sound::ThunderSheet,
        Sound::PianoNote,
        Sound::PianoWaltz,
        Sound::PianoGroan,
        Sound::PianoKnock,
        Sound::PianoCrash,
        Sound::BedSprings,
        Sound::SummerSong,
        Sound::SummerThin,
        Sound::TitleSting,
        Sound::TitleWhoosh,
        Sound::AmbHigh,
        Sound::AmbBath,
        Sound::AmbShallows,
        Sound::LoopGlass,
        Sound::LoopRobes,
        Sound::ToneGlass,
        Sound::ToneGlass1,
        Sound::ToneGlass2,
        Sound::ToneGlass3,
        Sound::ToneGlass4,
        Sound::ToneGlass5,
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
            Sound::AmbFilm => ("amb_film", 0),
            Sound::ClapGlove => ("clap_glove", 3),
            Sound::LoopGloves => ("loop_gloves", 0),
            Sound::LoopApplause => ("loop_applause", 0),
            Sound::LoopGate => ("loop_gate", 0),
            Sound::LoopRoll => ("loop_roll", 0),
            Sound::LoopWaltz => ("loop_waltz", 0),
            Sound::FilmOn => ("film_on", 0),
            Sound::FilmOff => ("film_off", 0),
            Sound::SeaRise => ("sea_rise", 0),
            Sound::CanvasRips => ("canvas_rips", 0),
            Sound::ThunderSheet => ("thunder_sheet", 0),
            Sound::PianoNote => ("piano_note", 0),
            Sound::PianoWaltz => ("piano_waltz", 0),
            Sound::PianoGroan => ("piano_groan", 0),
            Sound::PianoKnock => ("piano_knock", 2),
            Sound::PianoCrash => ("piano_crash", 0),
            Sound::BedSprings => ("bed_springs", 0),
            Sound::SummerSong => ("summer_song", 0),
            Sound::SummerThin => ("summer_thin", 0),
            Sound::TitleSting => ("title_sting", 0),
            Sound::TitleWhoosh => ("title_whoosh", 0),
            Sound::AmbHigh => ("amb_high", 0),
            Sound::AmbBath => ("amb_bath", 0),
            Sound::AmbShallows => ("amb_shallows", 0),
            Sound::LoopGlass => ("loop_glass", 0),
            Sound::LoopRobes => ("loop_robes", 0),
            Sound::ToneGlass
            | Sound::ToneGlass1
            | Sound::ToneGlass2
            | Sound::ToneGlass3
            | Sound::ToneGlass4
            | Sound::ToneGlass5 => ("tone_glass", 0),
        }
    }

    /// Whether it is a note, which is out of tune if it is played a little faster or slower.
    pub fn is_note(self) -> bool {
        matches!(self, Sound::GlassClink | Sound::PianoNote | Sound::BellRing)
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
                | Sound::AmbFilm
                | Sound::LoopGloves
                | Sound::LoopApplause
                | Sound::LoopGate
                | Sound::LoopRoll
                | Sound::LoopWaltz
                | Sound::SummerSong
                | Sound::SummerThin
                | Sound::AmbHigh
                | Sound::AmbBath
                | Sound::AmbShallows
                | Sound::LoopGlass
                | Sound::LoopRobes
                | Sound::ToneGlass
                | Sound::ToneGlass1
                | Sound::ToneGlass2
                | Sound::ToneGlass3
                | Sound::ToneGlass4
                | Sound::ToneGlass5
        )
    }
}
