//! What a hand does with the thing it holds: the other button of that hand uses it.
//!
//! At the brow the button switches the goggles, and what is held comes along into the other year.
//! On something that takes colour, or holds things, it gives or takes the colour or puts the thing
//! there. Touching alone does nothing. Two things need no button because they cannot happen by
//! accident: holding a grey thing up so that it covers its double in the picture, and tipping a
//! can out over what it is poured on.

use relic::prelude::*;
use relic_xr::{XrHand, XrPose};
use slidepark::game::Game;
use slidepark::interact::{Target, VrUsed};

use super::lessons::Lesson;
use super::motion::HapticQueue;
use super::slot::{FeedbackCue, HandSlot, HoverHint, is_at_temple};

/// Seconds a thing has to cover its double before the two change places.
pub const COVERS: f32 = 0.45;
/// Seconds a can has to be tipped before anything comes out.
const POURS: f32 = 0.3;
/// How far a thing is tipped to pour: the height of its own upright, `1.0` standing.
const TIPPED: f32 = 0.3;
/// How far from the eye a thing has to be held to cover something, in metres.
const ARM: f32 = 0.22;
/// How far one may look away from the double meanwhile, in radians.
const LOOKS_AWAY: f32 = 0.6;

/// How it goes with what a hand is doing with the thing in it, besides holding it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum HeldUp {
    /// Nothing.
    #[default]
    Lowered,
    /// It covers its double.
    Covering {
        /// Index of the swap.
        swap: usize,
        /// Seconds since it does.
        t: f32,
    },
    /// The two have changed places: it has to come down before it is held up again.
    Changed,
    /// It is tipped over something.
    Pouring {
        /// Seconds since it is.
        t: f32,
    },
}

/// What has become of the thing in the hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Held {
    /// It is still there.
    Stays,
    /// The hand is at the brow, and the button switches the goggles.
    Switches,
    /// It has been put somewhere.
    Gone,
    /// It is this item now.
    Becomes(usize),
}

impl HandSlot {
    /// One frame of using `item`, which this hand holds. `pressed` says whether its other button
    /// went down now.
    #[expect(
        clippy::too_many_arguments,
        reason = "per-hand step borrows the game and the haptic queue explicitly"
    )]
    pub(super) fn use_held(
        &mut self,
        hand: XrHand,
        dt: f32,
        zone: usize,
        (head_eye, grip_at): (Vec3, Vec3),
        aim: XrPose,
        item: usize,
        pressed: bool,
        game: &mut Game,
        haptics: &mut HapticQueue,
    ) -> Held {
        let at_temple = game.goggles_found() && is_at_temple(grip_at, head_eye);
        let was_there = std::mem::replace(&mut self.in_temple_zone, at_temple);
        self.uses = None;
        if at_temple {
            self.held_up = HeldUp::Lowered;
            if !was_there {
                haptics.push(hand, 0.10, 0.015, 200.0);
            }
            if !pressed {
                return Held::Stays;
            }
            let feet = game.player().feet;
            if game.play().no_switching(zone, feet).is_some() {
                haptics.push(hand, 0.18, 0.05, 60.0);
            } else {
                haptics.push(hand, 0.48, 0.045, 105.0);
            }
            return Held::Switches;
        }

        if let Some(held) = self.hold_up(hand, dt, zone, head_eye, item, game, haptics) {
            return held;
        }

        let eye = game.player().eye();
        let ray = Ray::new(aim.position, aim.orientation * Vec3::NEG_Z);
        let play = game.play();
        self.uses = play.vr_use_target(zone, &game.world, item, eye, &ray);
        let tipped = self.tips(dt, zone, item, game);
        let double = || play.vr_double(zone, &game.world, item, head_eye);
        let target = if pressed {
            self.uses.or_else(double)
        } else {
            self.uses.filter(|_| tipped)
        };
        let Some(target) = target else {
            return Held::Stays;
        };
        self.use_on(hand, zone, target, item, game, haptics)
    }

    /// Lets the held `item` cover its double, and changes the two once it has for long enough.
    #[expect(
        clippy::too_many_arguments,
        reason = "per-hand step borrows the game and the haptic queue explicitly"
    )]
    fn hold_up(
        &mut self,
        hand: XrHand,
        dt: f32,
        zone: usize,
        head_eye: Vec3,
        item: usize,
        game: &mut Game,
        haptics: &mut HapticQueue,
    ) -> Option<Held> {
        let at = game.play().item_at(zone, item)?;
        let covered = game
            .play()
            .vr_lookalike(zone, &game.world, item, head_eye, at)
            .filter(|&swap| {
                let looks = game.player().look_dir();
                let double = game.play().vr_focus(zone, &game.world, Target::Swap(swap));
                at.distance(head_eye) > ARM
                    && double.is_some_and(|(centre, radius)| {
                        let to = centre - head_eye;
                        let wide = (radius / to.length().max(0.1)).atan();
                        to.angle_between(looks) < LOOKS_AWAY + wide
                    })
            });
        let Some(swap) = covered else {
            if !matches!(self.held_up, HeldUp::Pouring { .. }) {
                self.held_up = HeldUp::Lowered;
            }
            return None;
        };
        match self.held_up {
            HeldUp::Changed => None,
            HeldUp::Covering { swap: before, t } if before == swap => {
                let t = t + dt;
                if t < COVERS {
                    self.held_up = HeldUp::Covering { swap, t };
                    return None;
                }
                self.held_up = HeldUp::Changed;
                Some(self.use_on(hand, zone, Target::Swap(swap), item, game, haptics))
            }
            _ => {
                haptics.push(hand, 0.16, 0.03, 160.0);
                self.held_up = HeldUp::Covering { swap, t: 0.0 };
                None
            }
        }
    }

    /// Whether the held `item` has been tipped long enough over something it is poured on.
    fn tips(&mut self, dt: f32, zone: usize, item: usize, game: &Game) -> bool {
        let play = game.play();
        let pours = self.uses.is_some_and(|target| {
            matches!(target, Target::Cradle(_))
                && play
                    .vr_prompt(zone, &game.world, target, item)
                    .is_some_and(|p| p.available && p.verb.starts_with("Pour"))
        });
        let upright = (play.vr_items(zone).and_then(|items| items.get(item)))
            .map_or(1.0, |state| (state.pose.rotation * Vec3::Y).y);
        let before = match self.held_up {
            HeldUp::Pouring { t } => t,
            HeldUp::Lowered => 0.0,
            HeldUp::Covering { .. } | HeldUp::Changed => return false,
        };
        self.held_up = if pours && upright < TIPPED {
            HeldUp::Pouring { t: before + dt }
        } else {
            HeldUp::Lowered
        };
        before + dt >= POURS && self.held_up != HeldUp::Lowered
    }

    /// Uses the held `item` on `target`, with what there is to feel and to see.
    fn use_on(
        &mut self,
        hand: XrHand,
        zone: usize,
        target: Target,
        item: usize,
        game: &mut Game,
        haptics: &mut HapticQueue,
    ) -> Held {
        let focus = game.play().vr_focus(zone, &game.world, target);
        let ring = |refused: bool| {
            focus.map(|(at, radius)| {
                let radius = radius.clamp(0.09, 0.30);
                if refused {
                    FeedbackCue::blocked(at, radius)
                } else {
                    FeedbackCue::success(at, radius)
                }
            })
        };
        let (play, world) = game.split_mut();
        let used = play.vr_use(zone, world, target, item);
        self.held_up = HeldUp::Changed;
        self.uses = None;
        match used {
            None => Held::Stays,
            Some(VrUsed::Refused) => {
                haptics.push(hand, 0.18, 0.05, 60.0);
                self.feedback = ring(true).unwrap_or_default();
                Held::Stays
            }
            Some(VrUsed::Coloured) => {
                haptics.push(hand, 0.5, 0.07, 150.0);
                self.taught = Some(Lesson::Colour);
                self.passed = true;
                self.feedback = ring(false).unwrap_or_default();
                Held::Stays
            }
            Some(VrUsed::Left) => {
                haptics.push(hand, 0.55, 0.06, 80.0);
                self.feedback = ring(false).unwrap_or_default();
                Held::Gone
            }
            Some(VrUsed::Became(other)) => {
                haptics.push(hand, 0.65, 0.09, 90.0);
                self.taught = Some(Lesson::Cover);
                Held::Becomes(other)
            }
        }
    }

    /// The ring that shows what the held `item` is about to be used on.
    pub(super) fn held_hint(&self, zone: usize, item: usize, game: &Game) -> Option<HoverHint> {
        const GOLD: [f32; 3] = [1.0, 0.80, 0.40];
        const AMBER: [f32; 3] = [0.94, 0.42, 0.22];
        let play = game.play();
        if let HeldUp::Covering { t, .. } = self.held_up {
            // It closes round the thing in the hand.
            let k = (t / COVERS).clamp(0.0, 1.0);
            let half = (game.world.zone(zone)?.zone.gameplay.items.get(item)?.half).max_element();
            return Some(HoverHint {
                position: play.item_at(zone, item)?,
                radius: half * (1.9 - 0.8 * k),
                tint: GOLD,
            });
        }
        let target = self.uses?;
        let (position, radius) = play.vr_focus(zone, &game.world, target)?;
        let ready = play
            .vr_prompt(zone, &game.world, target, item)
            .is_some_and(|prompt| prompt.available);
        Some(HoverHint {
            position,
            radius: radius.clamp(0.09, 0.30),
            tint: if ready { GOLD } else { AMBER },
        })
    }
}
