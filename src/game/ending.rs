//! The end of the second lap, by one clock.
//!
//! The first look through the goggles brings the sea over the greenhouse, and from then on the
//! sea does not care about the goggles: they only say which house is under it. She goes over
//! high up, the goggles give out if they have not been taken off by then, she comes back low,
//! the water goes down, and it is an ordinary evening. Nothing the player does or leaves undone
//! stops the clock, so the game always comes to its last card.
//!
//! [`Ending`] is pure state, stepped by the game. The room reads it off a node called [`CUE`].

use relic::prelude::*;

/// Seconds into the show at which the goggles lose the picture by themselves.
pub const FAILS: f32 = 19.0;
/// When the water begins to go down, and when the last of it has gone.
pub const EBB: (f32, f32) = (48.0, 66.5);
/// Who has looked for so long has seen her: the game may say goodbye even if they leave then.
const SEEN: f32 = 14.0;
/// How long the last card waits, at most, for the player to look at something calm.
const PATIENCE: f32 = 9.0;
/// How long it waits at least: the evening first.
const BREATH: f32 = 5.6;
/// The middle of the knot of slide over the pool, and how far from it, in radians, the middle of
/// the card has to be for the picture behind the card to be calm.
const KNOT: Vec3 = Vec3::new(-1.6, 4.2, 5.5);
const CLEAR: f32 = 0.85;
/// How many times as fast the water goes down before somebody who is leaving.
const HURRY: f32 = 9.6;

/// The node the room reads the state from: an empty one.
pub const CUE: &str = "home-cue";

/// How far the end has come.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ending {
    /// Not home yet, or home and not looked yet.
    Ahead {
        /// Seconds on foot in the house.
        t: f32,
    },
    /// The sea is over the house, whether or not the goggles are on.
    Sea {
        /// Seconds since the first look.
        t: f32,
    },
    /// Somebody has gone down the slide in the middle of it: it sinks while they climb in, so that
    /// nothing jumps where the scene is changed.
    Left {
        /// Seconds into the show, as far as the water is concerned.
        t: f32,
        /// Whether they had seen her.
        seen: bool,
    },
    /// The water has gone, and the last card waits for a calm picture behind it.
    Evening {
        /// Seconds since.
        t: f32,
    },
    /// Everything has been said.
    Over,
    /// And whoever puts the goggles on again sees it again, for as long as they are on.
    Again {
        /// Seconds of this look.
        t: f32,
    },
}

impl Default for Ending {
    fn default() -> Self {
        Self::Ahead { t: 0.0 }
    }
}

/// What the game has to do about a step of the ending.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Told {
    /// The goggles lose their picture now.
    pub fail: bool,
    /// The last card may come now.
    pub farewell: bool,
}

/// Where the player is, as far as it matters here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Whereabouts {
    /// On the first lap, or under the hill.
    #[default]
    Elsewhere,
    /// Home from under the hill, but not on foot in the greenhouse: elsewhere, or on the way out
    /// of it with the house still round them.
    Out,
    /// On foot in the greenhouse.
    Inside,
}

/// What the player is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Looker {
    /// Where they are.
    pub at: Whereabouts,
    /// The goggles are on.
    pub then: bool,
    /// They were switched on in this very step.
    pub just_on: bool,
    /// Something calm is in the middle of the picture.
    pub calm: bool,
}

impl Ending {
    /// Moves on by `dt` seconds.
    pub fn step(&mut self, dt: f32, looker: Looker) -> Told {
        let mut told = Told::default();
        *self = match *self {
            // Another lap has another end.
            _ if looker.at == Whereabouts::Elsewhere => Self::default(),
            Self::Sea { t } if looker.at != Whereabouts::Inside => Self::Left {
                t: t.max(EBB.0),
                seen: t > SEEN,
            },
            Self::Left { t, seen } => {
                let now = t + dt * HURRY;
                told.farewell = now >= EBB.1 && seen;
                match (now < EBB.1, seen) {
                    (true, _) => Self::Left { t: now, seen },
                    (false, true) => Self::Over,
                    (false, false) => Self::default(),
                }
            }
            Self::Ahead { .. } if looker.at != Whereabouts::Inside => Self::default(),
            // Who does not stay for the goodbye hears it on the way.
            Self::Evening { .. } if looker.at != Whereabouts::Inside => {
                told.farewell = true;
                Self::Over
            }
            _ if looker.at != Whereabouts::Inside => Self::Over,
            Self::Ahead { .. } if looker.then => Self::Sea { t: 0.0 },
            Self::Ahead { t } => Self::Ahead { t: t + dt },
            Self::Sea { t } => {
                let now = t + dt;
                told.fail = looker.then && t < FAILS && now >= FAILS;
                if now < EBB.1 {
                    Self::Sea { t: now }
                } else {
                    Self::Evening { t: 0.0 }
                }
            }
            Self::Evening { t } => {
                let now = t + dt;
                if (now > BREATH && looker.calm) || now > PATIENCE {
                    told.farewell = true;
                    Self::Over
                } else {
                    Self::Evening { t: now }
                }
            }
            // Goggles that were on when the water went show the house as it is, until they are
            // switched on anew.
            Self::Over if looker.just_on => Self::Again { t: 0.0 },
            Self::Over => Self::Over,
            Self::Again { t } if looker.then => Self::Again { t: t + dt },
            Self::Again { .. } => Self::Over,
        };
        told
    }

    /// How much of the haze of an evening is in the house: under the sea there is little, or it
    /// would veil what is outside. As the water goes the air is wet, and full of it, and then it
    /// clears to that of any other evening.
    pub fn haze(self) -> f32 {
        const CLEAR: f32 = 0.25;
        const WET: f32 = 1.25;
        let ease = |k: f32| {
            let k = k.clamp(0.0, 1.0);
            k * k * (3.0 - 2.0 * k)
        };
        match self {
            Self::Sea { t } | Self::Left { t, .. } => {
                let k = (t - EBB.0) / (EBB.1 - EBB.0);
                CLEAR + (WET - CLEAR) * ease((k - 0.18) / 0.5)
            }
            Self::Evening { t } => WET + (1.0 - WET) * ease(t / (BREATH - 0.6)),
            Self::Again { .. } => CLEAR,
            Self::Ahead { .. } | Self::Over => 1.0,
        }
    }

    /// Whether the game keeps quiet: from the first look until the card is due.
    pub fn hushed(self) -> bool {
        matches!(
            self,
            Self::Sea { .. } | Self::Left { .. } | Self::Evening { .. }
        )
    }

    /// Writes it where the room can read it.
    pub fn write(self, scene: &mut Scene, cue: NodeId) {
        let at = match self {
            Self::Ahead { t } => Vec3::new(t, 0.0, 0.0),
            // To the room it is all one who the water goes down for.
            Self::Sea { t } | Self::Left { t, .. } => Vec3::new(t, 1.0, 0.0),
            Self::Evening { t } => Vec3::new(t, 2.0, 0.0),
            Self::Over => Vec3::new(0.0, 3.0, 0.0),
            Self::Again { t } => Vec3::new(t, 4.0, 0.0),
        };
        if scene
            .graph()
            .node(cue)
            .is_some_and(|node| node.transform.position != at)
            && let Some(transform) = scene.transform_mut(cue)
        {
            transform.position = at;
        }
    }

    /// Reads what [`Self::write`] wrote.
    pub fn read(scene: &Scene, cue: NodeId) -> Self {
        let Some(node) = scene.graph().node(cue) else {
            return Self::default();
        };
        let at = node.transform.position;
        match at.y as i32 {
            1 => Self::Sea { t: at.x },
            2 => Self::Evening { t: at.x },
            3 => Self::Over,
            4 => Self::Again { t: at.x },
            _ => Self::Ahead { t: at.x },
        }
    }
}

/// Whether the last card would stand before sky or water for somebody who looks along `dir` from
/// `eye`: it comes a little below the middle of the picture.
pub fn calm(eye: Vec3, dir: Vec3) -> bool {
    let right = dir.cross(Vec3::Y).normalize_or(Vec3::X);
    let card = Quat::from_axis_angle(right, -0.15) * dir;
    card.y > -0.35 && card.angle_between(KNOT - eye) > CLEAR
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f32 = 1.0 / 60.0;

    /// Plays `seconds` with the goggles as `worn` says at each second, taken off by the game when
    /// it says so; returns when the card came and when the goggles failed.
    fn plays(
        worn: impl Fn(f32) -> Option<bool>,
        calm: bool,
        seconds: f32,
    ) -> (Option<f32>, Option<f32>, Ending) {
        let mut ending = Ending::default();
        let (mut then, mut card, mut failed) = (false, None, None);
        for tick in 0..(seconds / TICK) as u32 {
            let now = tick as f32 * TICK;
            let before = then;
            then = worn(now).unwrap_or(then);
            let told = ending.step(
                TICK,
                Looker {
                    at: Whereabouts::Inside,
                    then,
                    just_on: then && !before,
                    calm,
                },
            );
            if told.fail {
                then = false;
                failed = Some(now);
            }
            if told.farewell {
                assert!(card.is_none(), "the card comes once");
                card = Some(now);
            }
        }
        (card, failed, ending)
    }

    #[test]
    fn it_comes_to_its_end_whatever_is_done_with_the_goggles() {
        let end = EBB.1 + BREATH;
        let due = |card: Option<f32>, calm: bool| {
            let wait = if calm { BREATH } else { PATIENCE };
            let card = card.expect("the card comes");
            assert!((card - EBB.1 - wait).abs() < 0.2, "{card} for {end}");
        };
        for calm in [true, false] {
            // Put on and never touched again: they give out by themselves.
            let (card, failed, _) = plays(|t| (t < 0.01).then_some(true), calm, 80.0);
            due(card, calm);
            assert!((failed.expect("they fail") - FAILS).abs() < 0.1);
            // On and off again at once.
            let (card, failed, _) = plays(|t| Some(t < 0.2), calm, 80.0);
            due(card, calm);
            assert!(failed.is_none());
            // Taken off half way through the first pass, and off ever after.
            due(plays(|t| Some(t < 11.0), calm, 80.0).0, calm);
            // Put on again as soon as they fail, and kept on.
            due(
                plays(|t| (t < 0.01 || t > 20.0).then_some(true), calm, 80.0).0,
                calm,
            );
            // Switched on and off all the time.
            due(
                plays(|t| Some(((t * 1.7) as u32).is_multiple_of(2)), calm, 80.0).0,
                calm,
            );
        }
    }

    #[test]
    fn nothing_happens_before_the_first_look_and_it_comes_again_after_the_last() {
        let (card, _, ending) = plays(|_| None, true, 300.0);
        assert!(card.is_none() && matches!(ending, Ending::Ahead { t } if t > 299.0));
        // Looking again after the card brings the sea back, but not to goggles that were on when
        // it went.
        let kept = plays(|t| (t < 0.01 || t > 20.0).then_some(true), true, 90.0).2;
        assert_eq!(kept, Ending::Over);
        let anew = plays(|t| Some(t < 1.0 || t > 80.0), true, 100.0).2;
        assert!(matches!(anew, Ending::Again { t } if t > 15.0), "{anew:?}");
        let off = plays(|t| Some(t < 1.0 || (80.0..90.0).contains(&t)), true, 100.0).2;
        assert_eq!(off, Ending::Over);
    }

    #[test]
    fn who_leaves_the_house_leaves_the_sea_behind() {
        let seen = |at| Looker {
            at,
            then: at == Whereabouts::Inside,
            ..Looker::default()
        };
        let stay = |ending: &mut Ending, seconds: f32| {
            for _ in 0..(seconds / TICK) as u32 {
                ending.step(TICK, seen(Whereabouts::Inside));
            }
        };
        for after in [0.5, 12.0, 30.0, 57.0, EBB.1 + 1.0] {
            let mut ending = Ending::default();
            stay(&mut ending, after);
            // Climbing in takes a second, and it is another two to where the scene changes.
            let goodbyes = (0..(2.1 / TICK) as u32)
                .filter(|_| ending.step(TICK, seen(Whereabouts::Out)).farewell)
                .count();
            // Who has seen her is told goodbye, once; who has not may come back and look again.
            assert_eq!(goodbyes, usize::from(after > SEEN), "left after {after} s");
            let left = if after > SEEN {
                Ending::Over
            } else {
                Ending::default()
            };
            assert_eq!(ending, left, "left after {after} s");
        }
        // After the card there is nothing to begin again, until another lap has been ridden.
        let mut ending = Ending::Over;
        ending.step(TICK, seen(Whereabouts::Out));
        assert_eq!(ending, Ending::Over);
        ending.step(TICK, seen(Whereabouts::Elsewhere));
        assert_eq!(ending, Ending::default());
    }

    #[test]
    fn the_room_reads_what_the_game_wrote() {
        let mut scene = Scene::new();
        let cue = scene.add_group(CUE, Transform::IDENTITY);
        for ending in [
            Ending::Ahead { t: 7.5 },
            Ending::Sea { t: 12.5 },
            Ending::Evening { t: 0.5 },
            Ending::Over,
            Ending::Again { t: 3.25 },
        ] {
            ending.write(&mut scene, cue);
            assert_eq!(Ending::read(&scene, cue), ending);
        }
    }

    #[test]
    fn the_card_is_not_set_across_the_slide() {
        let eye = Vec3::new(0.2, 1.65, -4.4);
        assert!(!calm(eye, (KNOT - eye).normalize()));
        assert!(calm(eye, Vec3::new(0.0, 0.6, -1.0).normalize()));
        assert!(
            !calm(eye, Vec3::new(0.0, -1.0, -0.2).normalize()),
            "nor on the floor"
        );
    }
}
