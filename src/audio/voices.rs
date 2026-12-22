//! What the film sets of 1936 sound like. The machine of a room says that something can be heard,
//! by a name, where and how loud ([`crate::interact::film::Acts::cue`]); here is what that is. A name
//! that is not in the table is silent.
//!
//! The times are those of the rooms' own animations. Where a sound that is already there does at
//! another rate, it is used again: every new one has to be downloaded.

use relic::prelude::Vec3;

use super::cue::Sound;
use super::zones::{Anchor, Timed, t};
use Anchor::{Head, Used};

/// What one name stands for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    /// The name.
    pub name: &'static str,
    /// What plays, [`Used`] being where the cue comes from.
    pub list: &'static [Timed],
    /// How far it carries ([`super::cue::Cue::size`]).
    pub size: f32,
    /// Seconds in which it does not start again.
    pub gap: f32,
    /// The loop that goes on for as long as the cue keeps coming.
    pub keeps: Option<Sound>,
}

const fn voice(name: &'static str, size: f32, list: &'static [Timed]) -> Voice {
    Voice {
        name,
        list,
        size,
        gap: 0.0,
        keeps: None,
    }
}

impl Voice {
    /// Not again within `gap` seconds.
    const fn spaced(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
}

/// The voice called `name` and its index in [`VOICES`].
pub fn find(name: &str) -> Option<(usize, &'static Voice)> {
    VOICES.iter().enumerate().find(|(_, v)| v.name == name)
}

/// Where the gramophone stands: on the tea table of the parlour, which lies on its side.
pub const GRAMOPHONE: Vec3 = Vec3::new(3.1, 5.2, -5.85);
/// The window of the projection booth of the picture house.
pub const BOOTH: Vec3 = Vec3::new(1.2, 5.5, 10.7);
/// Where somebody in its first row starts to clap.
pub const FIRST_ROW: Vec3 = Vec3::new(1.4, 1.2, -3.4);

/// All of them, by room.
pub const VOICES: &[Voice] = {
    use Sound::*;
    &[
        // The greenhouse: something of brass and glass comes down on the tiles of the pool.
        voice(
            "lens",
            2.0,
            &[
                t(0.0, SplashSmall, Used, 1.0).at_rate(0.75),
                t(0.25, GlassClink, Used, 0.7).at_rate(1.2),
                t(0.6, BellRing, Used, 0.25).at_rate(1.7),
            ],
        ),
        // Before that it is a light that runs along the vault, as thin as the rim of a glass.
        voice(
            "lens-glint",
            4.0,
            &[
                t(0.0, GlassClink, Used, 0.35).at_rate(1.9),
                t(0.12, BellRing, Used, 0.14).at_rate(2.0),
            ],
        ),
        voice(
            "lens-slips",
            4.0,
            &[
                t(0.0, ToyClick, Used, 0.6).at_rate(0.7),
                t(0.05, GlassClink, Used, 0.6).at_rate(0.8),
                t(0.3, Throw, Used, 0.5).at_rate(0.6),
            ],
        ),
        // The picture house. The fire shutter, on its rope of sandbags.
        voice(
            "shutter-top",
            3.0,
            &[
                t(0.0, ImpactMetal, Used, 0.8).at_rate(0.9),
                t(0.05, ChainSwing, Used, 0.5).at_rate(1.2),
            ],
        ),
        voice(
            "shutter-slam",
            4.0,
            &[
                t(0.0, ImpactMetal, Used, 1.0).at_rate(0.6),
                t(0.0, LeverClank, Used, 0.7).at_rate(0.75),
                t(0.15, ChainSwing, Used, 0.4).at_rate(0.9),
            ],
        ),
        // It drops all at once, which is to say one by one and very fast.
        voice("popcorn", 2.0, &[t(0.0, Flakes, Used, 1.0).at_rate(1.25)]).spaced(0.35),
        voice(
            "door-opens",
            2.5,
            &[
                t(0.0, ToyClick, Used, 0.8).at_rate(0.8),
                t(0.1, BarrierCreak, Used, 0.9).at_rate(1.15),
            ],
        ),
        voice(
            "reel-falls",
            2.5,
            &[
                t(0.0, FilmCan, Used, 1.0).at_rate(0.9),
                t(0.35, Castors, Used, 0.8).at_rate(1.3),
            ],
        ),
        // Up in 2.6 s (`RIDE`).
        voice(
            "hoist-goes",
            2.5,
            &[
                t(0.0, LeverClank, Used, 0.6).at_rate(1.2),
                t(0.2, HoistChain, Used, 1.0).at_rate(1.15),
            ],
        ),
        voice(
            "projector-starts",
            5.0,
            &[
                t(0.0, LeverClank, Used, 0.5).at_rate(1.3),
                t(0.1, ProjectorStart, Used, 1.0),
            ],
        ),
        // It creaks lower the larger it gets, and is a door after 1.3 s (`GROWS`).
        voice(
            "door-grows",
            3.0,
            &[
                t(0.0, BarrierCreak, Used, 0.5).at_rate(1.95),
                t(0.3, BarrierCreak, Used, 0.7).at_rate(1.4),
                t(0.7, BarrierCreak, Used, 0.8).at_rate(0.95),
                t(1.25, ImpactWood, Used, 1.0).at_rate(0.6),
                t(1.3, BoardTwang, Used, 0.5).at_rate(0.9),
            ],
        ),
        voice(
            "ball-caught",
            2.0,
            &[
                t(0.0, ClapGlove, Used, 0.9),
                t(0.02, ImpactBall, Used, 0.35).at_rate(1.15),
            ],
        ),
        // The colour runs out of the ball into something else, and later back again.
        voice(
            "ball-drains",
            2.0,
            &[
                t(0.0, PaperWhirl, Used, 0.5).at_rate(1.3),
                t(0.1, Drip, Used, 0.6).at_rate(1.3),
                t(0.45, Drip, Used, 0.45).at_rate(1.0),
                t(0.9, Drip, Used, 0.3).at_rate(0.75),
            ],
        ),
        voice(
            "colour-back",
            2.0,
            &[
                t(0.0, Drip, Used, 0.3).at_rate(0.8),
                t(0.3, Drip, Used, 0.45).at_rate(1.1),
                t(0.6, Drip, Used, 0.6).at_rate(1.45),
                t(0.65, PaperWhirl, Used, 0.4).at_rate(1.6),
            ],
        ),
        // The desert behind the toy door.
        voice(
            "sand-runs",
            1.0,
            &[
                t(0.0, BarrierCreak, Used, 0.25).at_rate(2.0),
                t(0.2, Flakes, Used, 0.5).at_rate(1.9),
            ],
        ),
        // From glove to glove over the hats.
        voice(
            "reel-handed",
            2.0,
            &[
                t(0.0, ClapGlove, Used, 0.6).at_rate(0.85),
                t(0.03, FilmCan, Used, 0.3).at_rate(1.4),
            ],
        ),
        voice(
            "flower-caught",
            2.0,
            &[
                t(0.0, ClapGlove, Used, 0.5).at_rate(1.15),
                t(0.05, PaperWhirl, Used, 0.3).at_rate(1.8),
            ],
        ),
        // Opening night. How loud they clap is `director/film.rs`'s affair: these are the ones who
        // are heard above the rest once everybody is on their feet.
        voice(
            "applause",
            6.0,
            &[
                t(0.0, ClapGlove, Used, 1.0).at_rate(0.9),
                t(0.31, ClapGlove, Used, 0.9),
                t(0.64, ClapGlove, Used, 0.8).at_rate(1.1),
            ],
        ),
        voice("colour-comes", 8.0, &[t(0.0, TitleSting, Head, 1.0)]),
        // They are thrown one after the other, and the first land after two seconds.
        voice(
            "flowers-fly",
            3.0,
            &[
                t(0.9, PaperWhirl, Used, 0.6).at_rate(1.5),
                t(1.0, Throw, Used, 0.35).at_rate(0.8),
                t(1.5, Throw, Used, 0.3).at_rate(0.9),
                t(2.2, ImpactSoft, Used, 0.25).at_rate(1.6),
                t(2.6, ImpactSoft, Used, 0.2).at_rate(1.8),
            ],
        ),
        // It closes round the ball, waits, and shuts at 4.3 s (`IRIS`); the lights are out at 5.6 s.
        voice(
            "iris",
            6.0,
            &[
                t(0.0, TitleWhoosh, Used, 0.7).at_rate(0.7),
                t(3.3, ToyClick, Used, 0.6).at_rate(0.7),
                t(3.9, FilmOff, Used, 0.9),
            ],
        ),
        // The Pier.
        voice(
            "pier-wet",
            2.5,
            &[
                t(0.0, BucketTip, Used, 0.8).at_rate(0.9),
                t(0.4, Slosh, Used, 0.7),
                t(1.7, Drip, Used, 0.5),
            ],
        ),
        voice(
            "pier-boat-bell",
            3.0,
            &[
                t(0.0, BellRing, Used, 0.8).at_rate(0.85),
                t(0.55, BellRing, Used, 0.6).at_rate(0.85),
            ],
        ),
        voice(
            "pier-lamp-catches",
            4.0,
            &[
                t(0.0, TubeCatch, Used, 0.8).at_rate(0.8),
                t(0.25, PowerOn, Used, 0.9).at_rate(0.9),
            ],
        ),
        // Row by row the plywood turns over and is a wave, 2.1 m of it a second (`FRONT`), away
        // from the lighthouse to all sides.
        voice(
            "pier-sea-turns",
            5.0,
            &[
                t(0.0, TimberLaid, Used, 0.8).at_rate(0.8),
                t(0.2, SeaRise, Head, 1.0).at_rate(0.85),
                t(1.0, TimberLaid, Used, 0.65).at_rate(0.74),
                t(2.0, TimberLaid, Used, 0.5).at_rate(0.8),
                t(2.6, Slosh, Used, 0.9).at_rate(0.7),
                t(3.1, TimberLaid, Used, 0.38).at_rate(0.7),
                t(4.4, TimberLaid, Used, 0.26).at_rate(0.76),
                t(5.6, Slosh, Head, 0.6).at_rate(0.62),
                t(8.8, Slosh, Head, 0.4).at_rate(0.7),
            ],
        ),
        voice(
            "pier-moon-flies",
            4.0,
            &[
                t(0.0, Throw, Used, 0.8).at_rate(0.5),
                t(0.05, TitleWhoosh, Used, 0.9).at_rate(0.8),
            ],
        ),
        voice(
            "pier-canvas",
            4.0,
            &[
                t(0.0, ImpactSoft, Used, 1.0).at_rate(0.5),
                t(0.1, TitleWhoosh, Used, 0.4).at_rate(1.4),
            ],
        ),
        voice(
            "pier-sky-tears",
            6.0,
            &[
                t(0.0, ImpactSoft, Used, 1.0).at_rate(0.5),
                t(0.05, CanvasRips, Used, 1.0),
            ],
        ),
        voice(
            "pier-surge",
            6.0,
            &[
                t(0.5, SeaRise, Head, 0.9).at_rate(1.15),
                t(0.9, WaterStart, Used, 0.8).at_rate(0.7),
            ],
        ),
        voice(
            "pier-tide",
            4.0,
            &[
                t(0.0, Slosh, Used, 0.9).at_rate(0.85),
                t(0.4, WaterStart, Used, 0.35).at_rate(0.8),
            ],
        ),
        voice(
            "pier-reel",
            2.0,
            &[
                t(0.0, FilmCan, Used, 1.0),
                t(0.3, Castors, Used, 0.8).at_rate(1.1),
            ],
        ),
        voice(
            "pier-wind",
            3.0,
            &[
                t(0.0, Castors, Used, 0.6).at_rate(0.6),
                t(0.1, TitleWhoosh, Used, 0.9).at_rate(0.55),
                t(2.2, TitleWhoosh, Used, 0.6).at_rate(0.5),
            ],
        ),
        voice(
            "pier-hat-flies",
            2.0,
            &[
                t(0.0, Throw, Used, 0.9).at_rate(0.7),
                t(0.1, TitleWhoosh, Used, 0.4).at_rate(1.5),
            ],
        ),
        // Then it rains for a moment, indoors.
        voice(
            "pier-thunder",
            5.0,
            &[
                t(0.0, ThunderSheet, Used, 1.0),
                t(1.2, Flakes, Head, 0.4).at_rate(1.5),
                t(2.4, Flakes, Head, 0.35).at_rate(1.35),
            ],
        ),
        voice(
            "pier-fish",
            1.5,
            &[
                t(0.0, SplashSmall, Used, 1.0),
                t(0.25, Slosh, Used, 0.3).at_rate(1.7),
            ],
        ),
        voice(
            "pier-fish-leaps",
            1.5,
            &[t(0.0, SplashSmall, Used, 0.6).at_rate(1.5)],
        )
        .spaced(0.3),
        // The Hotel.
        voice(
            "hotel-desk-bell",
            2.0,
            &[t(0.0, BellRing, Used, 0.9).at_rate(1.35)],
        ),
        voice(
            "hotel-tea",
            1.5,
            &[
                t(0.0, SplashSmall, Used, 0.6).at_rate(1.9),
                t(0.5, GlassClink, Used, 0.8).at_rate(1.4),
            ],
        ),
        // The water stays up there. The ducks come down, 0.9 s apart.
        voice(
            "hotel-bath-plug",
            2.0,
            &[
                t(0.0, ToyClick, Used, 0.8).at_rate(0.7),
                t(0.2, PoolDrain, Used, 0.7).at_rate(1.5),
                t(0.5, DuckSqueak, Used, 0.6),
                t(1.4, DuckSqueak, Used, 0.6).at_rate(1.12),
                t(2.3, DuckSqueak, Used, 0.6).at_rate(0.9),
            ],
        ),
        // One goes up there again by itself.
        voice(
            "hotel-bath-splash",
            2.5,
            &[
                t(0.0, SplashSmall, Used, 1.0).at_rate(1.15),
                t(0.12, DuckSqueak, Used, 0.8).at_rate(1.05),
                t(0.3, Slosh, Used, 0.4).at_rate(1.4),
            ],
        ),
        // Seven rings: somebody has been under that hat all along.
        voice(
            "hotel-porter",
            2.5,
            &[
                t(0.0, PaperWhirl, Used, 0.5).at_rate(1.5),
                t(0.35, BoardTwang, Used, 0.6).at_rate(1.3),
                t(0.75, ClapGlove, Used, 0.5),
            ],
        ),
        voice(
            "hotel-sugar",
            1.5,
            &[
                t(0.0, GlassClink, Used, 0.7).at_rate(1.7),
                t(0.18, GlassClink, Used, 0.5).at_rate(1.95),
            ],
        ),
        // Up on its rope again, in five seconds.
        voice(
            "hotel-hoist",
            5.0,
            &[
                t(0.0, LeverClank, Used, 0.5).at_rate(0.9),
                t(0.3, HoistChain, Used, 0.9).at_rate(0.8),
                t(2.4, HoistChain, Used, 0.8).at_rate(0.85),
                t(4.7, PianoGroan, Used, 0.6).at_rate(1.3),
            ],
        ),
        voice(
            "hotel-door",
            3.0,
            &[
                t(0.0, BarrierCreak, Used, 0.4).at_rate(1.5),
                t(0.35, ImpactWood, Used, 1.0).at_rate(0.6),
            ],
        ),
        // Somebody stands on the door.
        voice(
            "hotel-lever-stuck",
            2.0,
            &[
                t(0.0, LeverClank, Used, 0.6).at_rate(1.35),
                t(0.2, ImpactWood, Used, 0.35).at_rate(1.4),
            ],
        ),
        // The rope of the piano: it tightens, tears, and once it holds.
        voice(
            "hotel-rope-creak",
            3.0,
            &[t(0.0, BarrierCreak, Used, 0.35).at_rate(0.7)],
        )
        .spaced(1.0),
        voice(
            "hotel-rope-snaps",
            5.0,
            &[
                t(0.0, BoardTwang, Used, 1.0).at_rate(1.4),
                t(0.02, ImpactWood, Used, 0.5).at_rate(1.7),
                t(0.25, ChainSwing, Used, 0.3).at_rate(1.4),
            ],
        ),
        voice(
            "hotel-rope-catches",
            5.0,
            &[
                t(0.0, BoardTwang, Used, 0.9).at_rate(0.6),
                t(0.1, BarrierCreak, Used, 0.8).at_rate(0.6),
                t(0.15, PianoGroan, Used, 0.8).at_rate(0.8),
            ],
        ),
        voice(
            "hotel-stage-opens",
            4.0,
            &[
                t(0.0, LeverClank, Used, 0.6).at_rate(0.7),
                t(0.1, BarrierCreak, Used, 0.7).at_rate(1.3),
                t(0.35, TimberLaid, Used, 0.8).at_rate(0.8),
            ],
        ),
        voice("hotel-piano-groan", 3.0, &[t(0.0, PianoGroan, Used, 1.0)]),
        voice("hotel-piano-note", 3.0, &[t(0.0, PianoNote, Used, 1.0)]),
        voice(
            "hotel-piano-colour",
            3.0,
            &[
                t(0.0, TitleSting, Used, 0.6).at_rate(1.3),
                t(0.1, PianoGroan, Used, 1.0).at_rate(1.15),
            ],
        ),
        // Its strings turn over with it, all the way down.
        voice(
            "hotel-piano-falls",
            6.0,
            &[
                t(0.0, PianoNote, Used, 0.8).at_rate(0.5),
                t(0.0, TitleWhoosh, Used, 0.9).at_rate(0.6),
                t(0.3, PianoGroan, Used, 0.8).at_rate(0.7),
                t(2.2, PianoGroan, Used, 0.6).at_rate(0.6),
            ],
        ),
        // Seven beats, 0.62 s apart, and a cue for each: the first brings the whole phrase.
        voice("hotel-waltz", 4.0, &[t(0.0, PianoWaltz, Used, 1.0)]).spaced(6.0),
        voice(
            "hotel-piano-sigh",
            3.0,
            &[
                t(0.0, PianoGroan, Used, 0.7).at_rate(1.4),
                t(0.2, TitleWhoosh, Used, 0.4).at_rate(0.8),
            ],
        ),
        voice(
            "hotel-piano-crash",
            8.0,
            &[
                t(0.0, PianoCrash, Used, 1.0),
                t(0.9, Flakes, Used, 0.5).at_rate(0.8),
                t(1.6, FilmCan, Used, 0.25).at_rate(1.2),
            ],
        ),
        voice("hotel-piano-knock", 6.0, &[t(0.0, PianoKnock, Used, 1.0)]),
        voice(
            "hotel-piano-springs",
            5.0,
            &[
                t(0.0, BedSprings, Used, 1.0),
                t(0.0, PianoKnock, Used, 0.4).at_rate(0.8),
            ],
        ),
        voice(
            "hotel-sprout",
            1.5,
            &[
                t(0.0, Flakes, Used, 0.5).at_rate(1.2),
                t(0.25, BoardTwang, Used, 0.5).at_rate(1.9),
                t(0.8, DuckSqueak, Used, 0.3).at_rate(1.7),
            ],
        ),
        voice(
            "hotel-palm-creak",
            5.0,
            &[
                t(0.0, BarrierCreak, Used, 0.7).at_rate(0.6),
                t(0.2, PaperWhirl, Used, 0.6).at_rate(0.9),
                t(1.7, BarrierCreak, Used, 0.5).at_rate(0.75),
            ],
        ),
        voice(
            "hotel-nut-falls",
            2.0,
            &[t(0.0, Throw, Used, 0.8).at_rate(0.85)],
        ),
        voice(
            "hotel-nut-knock",
            3.0,
            &[t(0.0, ImpactWood, Used, 1.0).at_rate(1.3)],
        ),
        voice(
            "hotel-nut-caught",
            3.0,
            &[
                t(0.0, ClapGlove, Used, 1.0),
                t(0.0, ImpactWood, Used, 0.25).at_rate(1.5),
            ],
        ),
        // The Miniature: what is small on the table is huge outside the window.
        voice(
            "jug-pours",
            1.5,
            &[t(0.0, WaterStart, Used, 0.7).at_rate(1.6)],
        ),
        voice(
            "jug-pours-giant",
            10.0,
            &[
                t(0.0, BucketTip, Used, 1.0).at_rate(0.6),
                t(0.5, PoolDrain, Used, 0.8).at_rate(0.6),
            ],
        ),
        voice(
            "snow-hush",
            8.0,
            &[
                t(0.0, TitleWhoosh, Used, 0.8).at_rate(0.5),
                t(0.7, GlassClink, Used, 0.25).at_rate(1.9),
            ],
        ),
        voice(
            "roof-tap",
            2.0,
            &[
                t(0.0, ImpactWood, Used, 1.0).at_rate(0.5),
                t(0.1, Flakes, Used, 0.3).at_rate(1.1),
            ],
        ),
        voice("tiny-tap", 1.0, &[t(0.0, ToyClick, Used, 1.0).at_rate(1.9)]),
        voice("tram-bell", 8.0, &[t(0.0, TramBell, Used, 1.0)]).spaced(1.0),
        voice(
            "model-bell",
            1.5,
            &[t(0.0, TramBell, Used, 0.8).at_rate(2.0)],
        )
        .spaced(0.8),
        voice(
            "colour-pours",
            2.0,
            &[
                t(0.0, WaterStart, Used, 0.5).at_rate(1.3),
                t(0.1, TitleSting, Used, 0.5).at_rate(1.5),
            ],
        ),
        voice(
            "colour-pours-giant",
            10.0,
            &[
                t(0.0, WaterStart, Used, 0.9).at_rate(0.6),
                t(0.3, SeaRise, Used, 0.6).at_rate(1.3),
            ],
        ),
        voice(
            "bloom",
            8.0,
            &[
                t(0.0, TitleSting, Head, 1.0),
                t(0.8, PaperWhirl, Used, 0.6).at_rate(0.8),
            ],
        ),
        // The boards go through the room as a wave.
        voice(
            "mouth-opens",
            2.5,
            &[
                t(0.0, BarrierCreak, Used, 0.6).at_rate(0.8),
                t(0.3, TimberLaid, Used, 0.7),
                t(0.65, TimberLaid, Used, 0.6).at_rate(0.92),
                t(1.0, TimberLaid, Used, 0.6).at_rate(0.84),
                t(1.4, TimberLaid, Used, 0.7).at_rate(0.76),
            ],
        ),
        voice("drop-falls", 1.5, &[t(0.0, Drip, Used, 1.0).at_rate(1.2)]),
        voice(
            "giant-flower",
            8.0,
            &[
                t(0.0, Drip, Used, 0.8).at_rate(0.5),
                t(0.1, TitleWhoosh, Used, 0.4).at_rate(1.6),
            ],
        ),
        voice(
            "giant-thud",
            10.0,
            &[
                t(0.0, ImpactBall, Used, 1.0).at_rate(0.5),
                t(0.02, ImpactWood, Used, 0.5).at_rate(0.5),
            ],
        )
        .spaced(0.12),
        voice(
            "model-pat",
            1.0,
            &[t(0.0, ImpactBall, Used, 0.6).at_rate(1.6)],
        )
        .spaced(0.12),
        Voice {
            name: "giant-roll",
            list: &[],
            size: 10.0,
            gap: 0.0,
            keeps: Some(LoopRoll),
        },
        voice(
            "tree-rolls",
            10.0,
            &[
                t(0.0, BarrierCreak, Used, 0.6).at_rate(0.5),
                t(0.3, PaperWhirl, Used, 0.4).at_rate(1.4),
                t(0.5, ImpactWood, Used, 1.0).at_rate(0.5),
                t(0.75, TimberLaid, Used, 0.8).at_rate(0.6),
            ],
        ),
        voice(
            "wheel-rattles",
            1.5,
            &[
                t(0.0, ToyClick, Used, 0.8).at_rate(0.8),
                t(0.13, ToyClick, Used, 0.6).at_rate(0.85),
                t(0.32, ToyClick, Used, 0.7).at_rate(0.78),
            ],
        ),
    ]
};

#[cfg(test)]
#[path = "voices_tests.rs"]
mod tests;
