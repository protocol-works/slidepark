//! The third lap to the ear: what the machines of its rooms call out, the film over everything while
//! the goggles show 1936, and the applause of opening night.

use super::super::cue::{Cue, FILM_BED, Sound};
use super::super::observe::{Snapshot, Where};
use super::super::voices::{self, BOOTH, COUNT, GRAMOPHONE};
use super::super::zones::{self, Anchor, Surface, t};
use super::kept::Slots;
use super::late::Hands;
use super::{Director, Pitch, WALKS, rides, zone_of};
use crate::goggles::Viewer;
use crate::interact::film::Climb;

/// How long the film takes to come over a room and to go, in seconds. It is a cut, not a fade.
const CUTS: (f32, f32) = (0.18, 0.45);
/// How loud it is in a room and on a ride, and how much of the bed under it is left.
const OVER: (f32, f32) = (0.85, 0.5);
const UNDER: f32 = 0.4;
/// In how many seconds the wall of a tube closes round the player, and what of a room comes through.
const WALL: (f32, f32) = (0.8, 0.4);

/// How far the applause of opening night has come.
///
/// The times are those of the picture house's `premiere`: 1.5 s after the last reel has started
/// the colour comes, and goes down the rows at 2.2 a second, and whoever it reaches gets up and
/// claps. It is at the first row after 4.1 s and has gone through the last after 12.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Ovation {
    /// Nobody claps.
    #[default]
    None,
    /// The colour is on its way, for so many seconds.
    Grows(f32),
    /// All of them are on their feet, for so many seconds.
    Stands(f32),
    /// The player has bowed, so many seconds ago: they all bow back, and clap on.
    Bowed(f32),
    /// The picture closes, for so many seconds.
    Ends(f32),
}

/// When the first pair of gloves claps, how often, and how many times it is alone.
const FIRST: f32 = 4.7;
const ALONE: (f32, u8) = (0.56, 5);
/// When a few have joined in, and when it is the whole house: from, to.
const FEW: (f32, f32) = (6.6, 8.2);
const HOUSE: (f32, f32) = (7.6, 12.5);
/// They stop to bow, and go on: when they have stopped, when they start and when all of them clap.
const BOW: [f32; 3] = [0.7, 2.4, 3.4];
/// Seconds in which it dies down when the picture closes.
const DIES: f32 = 3.2;

/// How far `t` is from `span.0` to `span.1`.
fn along(t: f32, span: (f32, f32)) -> f32 {
    ((t - span.0) / (span.1 - span.0)).clamp(0.0, 1.0)
}

impl Ovation {
    /// What `cue` makes of it.
    fn hear(self, cue: &str) -> Self {
        match (self, cue) {
            (_, "colour-comes") => Self::Grows(0.0),
            (Self::None | Self::Grows(_), "applause") => Self::Stands(0.0),
            (Self::Stands(_) | Self::Grows(_), "flowers-fly") => Self::Bowed(0.0),
            (Self::None, "iris") => Self::None,
            (_, "iris") => Self::Ends(0.0),
            (same, _) => same,
        }
    }

    fn step(self, dt: f32) -> Self {
        match self {
            Self::None => Self::None,
            Self::Grows(t) => Self::Grows(t + dt),
            Self::Stands(t) => Self::Stands(t + dt),
            Self::Bowed(t) => Self::Bowed(t + dt),
            Self::Ends(t) if t > DIES => Self::None,
            Self::Ends(t) => Self::Ends(t + dt),
        }
    }

    /// How loud a few pairs of gloves are, and how loud the whole house is.
    pub(super) fn levels(self) -> (f32, f32) {
        match self {
            Self::None => (0.0, 0.0),
            Self::Grows(t) => {
                let house = along(t, HOUSE);
                (along(t, FEW) * (1.0 - 0.6 * house), house * house)
            }
            // It comes in long waves, and is a little less when it has gone on for a while.
            Self::Stands(t) => {
                let tires = 1.0 - 0.3 * along(t, (12.0, 30.0));
                (0.4, tires * (0.92 + 0.08 * (t * 0.7).cos()))
            }
            Self::Bowed(t) => {
                let claps = 1.0 - along(t, (0.0, BOW[0])) + along(t, (BOW[1], BOW[2]));
                (0.5 * claps, claps)
            }
            Self::Ends(t) => {
                let left = 1.0 - along(t, (0.0, DIES));
                (0.6 * left, left * left)
            }
        }
    }
}

/// What the director carries from frame to frame for the film.
#[derive(Clone, Copy, Debug)]
pub(super) struct Film {
    /// How far the film is over the room, `0.0..=1.0`.
    over: f32,
    /// How far the wall of a tube is between the player and the rooms, `0.0..=1.0`.
    wall: f32,
    /// By voice: when it last started.
    last: [f32; COUNT],
    /// What is kept going, and for how long already.
    pub(super) slots: Slots,
    pub(super) ovation: Ovation,
    pub(super) hands: Hands,
}

impl Default for Film {
    fn default() -> Self {
        Self {
            over: 0.0,
            wall: 0.0,
            last: [f32::NEG_INFINITY; COUNT],
            slots: Slots::default(),
            ovation: Ovation::None,
            hands: Hands::default(),
        }
    }
}

/// The room whose air is round the player of `snap`: once the light of the Pier has made a sea of
/// its boards, that is a sea.
pub(super) fn air(snap: &Snapshot) -> &'static str {
    const LIT: u8 = 1 << 1;
    match snap.zone_name {
        "pier" if shows(snap) && snap.done & LIT != 0 => "sea",
        name => name,
    }
}

/// The floor under the player of `snap` in the rooms of 1936.
pub(super) fn floor(snap: &Snapshot) -> Option<Surface> {
    const WET: u8 = 1;
    let feet = snap.feet;
    Some(match snap.zone_name {
        "house" | "miniature" => Surface::Wood,
        // The floor of the tank, which is a sea where there is colour, and the floor of the hall
        // round it; the jetty, the lighthouse and the painters' bridge are carpenters' work.
        "pier" if feet.y < -0.3 && shows(snap) && snap.done & WET != 0 => Surface::Water,
        "pier" if feet.y < -0.3 || feet.z > 12.0 => Surface::Stone,
        "pier" => Surface::Wood,
        // Tiles in the lobby, boards on the gallery and on everything that leads up to it.
        "hotel" if feet.y < 0.2 => Surface::Stone,
        "hotel" => Surface::Wood,
        _ => return None,
    })
}

/// Whether the goggles show 1936 in `snap`.
fn shows(snap: &Snapshot) -> bool {
    snap.viewer == Viewer::Film && !matches!(snap.place, Where::Title { .. } | Where::Nowhere)
}

impl Director {
    /// The goggles: the switch, and the tube for as long as it is on. With the lens in them it is a
    /// projector.
    pub(super) fn goggles(&mut self, prev: &Snapshot, snap: &Snapshot) {
        // A ride that takes over a car on its way has no moment of its own.
        let set_out = matches!((prev.place, snap.place), (was, Where::Ride(ride))
            if ride.tram && ride.speed > WALKS && !matches!(was, Where::Ride(_)));
        let was = if set_out { snap.viewer } else { prev.viewer };
        match (was, snap.viewer) {
            // From the one year of the past into the other.
            (Viewer::Film, Viewer::Then) => {
                self.mix.push(Cue::head(Sound::GogglesOn).with_gain(0.7));
            }
            (was, Viewer::Film) if was != Viewer::Film => {
                self.mix.push(Cue::head(Sound::FilmOn).with_gain(0.8));
            }
            (Viewer::Film, now) if now != Viewer::Film => {
                self.mix.push(Cue::head(Sound::FilmOff).with_gain(0.7));
            }
            // The diamond is a cut stone, and only clicks into place.
            (was, Viewer::Beside) if was != Viewer::Beside => {
                self.mix
                    .push(Cue::head(Sound::GogglesOn).with_gain(0.35).with_rate(1.5));
            }
            (Viewer::Beside, now) if now != Viewer::Beside => {
                self.mix
                    .push(Cue::head(Sound::GogglesOff).with_gain(0.3).with_rate(1.5));
            }
            (Viewer::None | Viewer::Now, Viewer::Then) => {
                self.mix.push(Cue::head(Sound::GogglesOn).with_gain(0.7));
            }
            (Viewer::Then, Viewer::None | Viewer::Now) => {
                self.mix.push(Cue::head(Sound::GogglesOff).with_gain(0.6));
            }
            _ => {}
        }
        let on = snap.viewer == Viewer::Then;
        // The ride that takes over from a room is not seen through them.
        let hiss = if on { 0.22 * (1.0 - snap.leaves) } else { 0.0 };
        self.set_loop(Sound::LoopStatic, hiss, 1.0);
    }

    /// Sets the level of a loop that is all round.
    pub(super) fn set_loop(&mut self, sound: Sound, gain: f32, rate: f32) {
        if let Some(level) = self.mix.loop_mut(sound) {
            level.gain = gain;
            level.rate = rate;
            level.at = None;
            level.size = 1.0;
        }
    }

    /// Lays the bed of 1936 over those that are there, once they have their levels.
    pub(super) fn film_bed(&mut self, snap: &Snapshot, dt: f32) {
        let step = if shows(snap) {
            dt / CUTS.0
        } else {
            -dt / CUTS.1
        };
        self.film.over = (self.film.over + step).clamp(0.0, 1.0);
        let inside = match snap.place {
            Where::Enter { .. } => zones::filmed(snap.zone_name),
            Where::Ride(ride) => rides::film(&ride),
            _ => false,
        };
        let step = if inside { dt } else { -dt } / WALL.0;
        self.film.wall = (self.film.wall + step).clamp(0.0, 1.0);
        let (over, wall) = (self.film.over, self.film.wall);
        for gain in &mut self.mix.beds {
            *gain *= (1.0 - (1.0 - UNDER) * over) * (1.0 - (1.0 - WALL.1) * wall);
        }
        let loud = if matches!(snap.place, Where::Ride(_)) {
            OVER.1
        } else {
            OVER.0
        };
        self.mix.beds[FILM_BED] = over * loud;
    }

    /// What the machine of the room calls out, and what goes on by itself there.
    pub(super) fn film(&mut self, prev: &Snapshot, snap: &Snapshot, dt: f32) {
        let here = zone_of(snap.place);
        if here.is_none() || here != zone_of(prev.place) {
            // Another room: nothing goes on that was called out in the last.
            self.let_go();
            self.film.ovation = Ovation::None;
        } else {
            for cue in snap.heard.score.since(prev.heard.score.count) {
                self.film.ovation = self.film.ovation.hear(cue.name);
                let Some((index, voice)) = voices::find(cue.name) else {
                    continue;
                };
                (self.film.slots).hear(&snap.listener, (index, voice), cue, true, dt);
                if let Some(last) = self.film.last.get_mut(index) {
                    if (0.0..voice.gap).contains(&(snap.time - *last)) {
                        continue;
                    }
                    *last = snap.time;
                }
                let pitch = match cue.rate {
                    Some(rate) => Pitch::Note(rate),
                    None if index >= voices::FILM => Pitch::Written,
                    None => Pitch::Varied,
                };
                self.sounds(snap, cue.at, voice.list, (cue.gain, voice.size), pitch);
            }
            for cue in snap.heard.kept.iter().flatten() {
                if let Some(found) = voices::find(cue.name) {
                    (self.film.slots).hear(&snap.listener, found, *cue, false, dt);
                }
            }
        }
        self.hands(prev, snap);
        self.claps(snap, dt);
        self.quiet();
        let room = |name: &str| here.is_some() && shows(snap) && snap.zone_name == name;
        let waltz = if room("hotel") { 1.6 } else { 0.0 };
        self.set_loop(Sound::LoopWaltz, waltz, 1.0);
        if let Some(level) = self.mix.loop_mut(Sound::LoopWaltz) {
            level.at = Some(GRAMOPHONE);
        }
        self.reel(snap);
        if room("house")
            && let Some(level) = self.mix.loop_mut(Sound::LoopProjector)
        {
            (level.gain, level.rate) = (0.5, 1.0);
            (level.at, level.size) = (Some(BOOTH), 3.0);
        }
        self.climb(if here.is_some() {
            snap.heard.climb
        } else {
            Climb::default()
        });
        self.keep(dt);
    }

    /// Colour that passes into the hand or out of it, and a thing that has become another there: a
    /// bad splice.
    fn hands(&mut self, prev: &Snapshot, snap: &Snapshot) {
        let (Some(was), Some(now)) = (prev.carrying, snap.carrying) else {
            return;
        };
        // Taking something to the other year does things to its colour as well, but that is heard.
        if !shows(prev) || !shows(snap) {
            return;
        }
        let list: &[_] = if was != now {
            &[
                t(0.0, Sound::ToyClick, Anchor::Head, 0.7),
                t(0.02, Sound::TitleWhoosh, Anchor::Head, 0.35).at_rate(1.8),
            ]
        } else if prev.coloured != snap.coloured {
            &[t(0.0, Sound::GlassClink, Anchor::Head, 0.35).at_rate(1.6)]
        } else {
            &[]
        };
        self.timed(snap, snap.feet, list);
    }

    /// The applause. It waits while the goggles are off: so do they.
    fn claps(&mut self, snap: &Snapshot, dt: f32) {
        let shown = shows(snap);
        let was = self.film.ovation;
        if shown {
            self.film.ovation = was.step(dt);
        }
        if let (Ovation::Grows(was), Ovation::Grows(now)) = (was, self.film.ovation) {
            // Somebody in the first row begins, and looks round whether that was right.
            for beat in 0..ALONE.1 {
                let due = FIRST + ALONE.0 * f32::from(beat);
                if was < due && due <= now {
                    let cue = Cue::at(Sound::ClapGlove, voices::FIRST_ROW).with_size(5.0);
                    let cue = cue.with_rate(self.vary.rate(0.04));
                    let variant = self.vary.variant(3);
                    self.mix.push(cue.with_variant(variant));
                }
            }
        }
        let (few, house) = if shown {
            self.film.ovation.levels()
        } else {
            (0.0, 0.0)
        };
        self.set_loop(Sound::LoopGloves, 0.8 * few, 1.0);
        self.set_loop(Sound::LoopApplause, house, 1.0);
    }
}
