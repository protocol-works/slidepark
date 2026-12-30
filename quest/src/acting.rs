//! Somebody who plays a room with two hands: walks the way of the room's own script, and does with
//! the hands what the script does with a key. The tests play the third lap this way, and
//! `examples/stereo.rs` takes its pictures of the hands and the HUD.

use relic::prelude::*;
use relic_xr::{
    XrActions, XrButtons, XrControllerState, XrFrame, XrHand, XrPose, XrStereoViews,
    XrView,
};
use slidepark::app::playthrough::TICK;
use slidepark::files::Files;
use slidepark::game::{Event, Game, Mode};
use slidepark::interact::{Play, Target};
use slidepark::route::Later;
use slidepark::script::{PlayerView, ScriptRunner, Step, wrap_angle};
use slidepark::world::World;
use slidepark::zone::{BuildResult, Visit};
use slidepark::zones::to_the_matinee;

use crate::hands::HandState;
use crate::locomotion::LocomotionConfig;
use crate::play::Player;
use crate::rig::Head;

mod gestures;
mod outcome;

pub use outcome::{Outcome, Reach, Way};

/// How far a hand gets from the eyes of somebody who sits, in metres: the arm, and a lean.
pub const ARM: f32 = 0.78;

/// One hand and its controller, in the tracked space.
#[derive(Clone, Copy, Debug)]
struct Hand {
    at: Vec3,
    turn: Quat,
    grip: f32,
    trigger: f32,
}

impl Hand {
    fn controller(self, hand: XrHand) -> XrControllerState {
        let pose = Some(XrPose {
            position: self.at,
            orientation: self.turn,
        });
        XrControllerState::new(hand)
            .with_grip_pose(pose)
            .with_aim_pose(pose)
            .with_squeeze(self.grip)
            .with_trigger(self.trigger)
    }
}

/// Sees every tick: the player, the frame of the headset, where the tracked space stands, and the
/// name of the picture that is due.
pub type Watch<'a> = Box<dyn FnMut(&mut Player, &XrFrame, XrPose, Option<&'static str>) + 'a>;

/// The player.
pub struct HandPlayer<'a> {
    player: Player,
    zone: usize,
    /// How far below the game's eye the head is: somebody who sat down after the start.
    low: f32,
    head: Head,
    /// Where the tracked space stood last.
    origin: XrPose,
    left: Hand,
    right: Hand,
    walk: Walk,
    /// What did not go as it should.
    pub troubles: Vec<String>,
    /// What the hands had to get at.
    pub reaches: Vec<Reach>,
    /// What the room had come to when the player was last on foot in it.
    pub last: Outcome,
    /// Whether it was the last lap already when they began.
    late: bool,
    /// How it ended.
    pub over: Option<Event>,
    watch: Option<Watch<'a>>,
    shot: Option<&'static str>,
}

/// What the sticks and the buttons for walking do.
#[derive(Clone, Copy, Debug, Default)]
struct Walk {
    forward: f32,
    sprint: bool,
    jump: bool,
}

impl<'a> HandPlayer<'a> {
    /// A player in `zone`, or where `later` begins, whose head is `low` metres under the eye the
    /// game gives them.
    pub fn new(
        world: World,
        files: &Files,
        zone: usize,
        later: Option<Later>,
        low: f32,
    ) -> BuildResult<Self> {
        let config = LocomotionConfig::default();
        let mut player = Player::wearer(world, files, zone, None, later, false, config)?;
        let eye = player.game_mut().player().eye();
        let hand = Hand {
            at: Vec3::new(0.0, -0.4 - low, 0.0),
            turn: Quat::IDENTITY,
            grip: 0.0,
            trigger: 0.0,
        };
        let late = player.game().route().is_late();
        let mut hands = Self {
            player,
            late,
            zone,
            low,
            head: Head::default(),
            origin: XrPose::new(eye, Quat::IDENTITY),
            left: hand,
            right: hand,
            walk: Walk::default(),
            troubles: Vec::new(),
            reaches: Vec::new(),
            last: Outcome::default(),
            over: None,
            watch: None,
            shot: None,
        };
        hands.tick();
        Ok(hands)
    }

    /// Calls `watch` on every tick from now on.
    #[must_use]
    pub fn watched(mut self, watch: Watch<'a>) -> Self {
        self.watch = Some(watch);
        self
    }

    /// The game being played.
    pub fn game(&self) -> &Game {
        self.player.game()
    }

    /// The game being played, to be changed.
    pub fn game_mut(&mut self) -> &mut Game {
        self.player.game_mut()
    }

    fn play_of(&self) -> &Play {
        self.game().play()
    }

    /// What the hands do.
    pub fn state(&self, hand: XrHand) -> HandState {
        (self.player.hands()).map_or(HandState::Empty, |hands| hands.state(hand))
    }

    /// The eyes of the player.
    pub fn eye(&self) -> Vec3 {
        self.game().player().eye() - Vec3::Y * self.low
    }

    fn slot(&mut self, hand: XrHand) -> &mut Hand {
        match hand {
            XrHand::Left => &mut self.left,
            XrHand::Right => &mut self.right,
        }
    }

    /// Where `hand` is in the room, and how it is turned.
    fn hand(&self, hand: XrHand) -> (Vec3, Quat) {
        let slot = match hand {
            XrHand::Left => &self.left,
            XrHand::Right => &self.right,
        };
        let turn = self.origin.orientation;
        (self.origin.position + turn * slot.at, turn * slot.turn)
    }

    /// Puts `hand` there.
    fn put(&mut self, hand: XrHand, at: Vec3, turn: Quat) {
        let back = self.origin.orientation.inverse();
        let at = back * (at - self.origin.position);
        let slot = self.slot(hand);
        (slot.at, slot.turn) = (at, (back * turn).normalize());
    }

    /// Moves `hand` on by `way`.
    fn shift(&mut self, hand: XrHand, way: Vec3) {
        let way = self.origin.orientation.inverse() * way;
        self.slot(hand).at += way;
    }

    /// Where a hand hangs that does nothing, and how it is turned.
    fn rest(&self, hand: XrHand) -> (Vec3, Quat) {
        let turn = Quat::from_rotation_y(self.game().player().yaw);
        let side = if hand == XrHand::Left { -0.24 } else { 0.24 };
        let at = self.eye() + turn * Vec3::new(side, -0.52, -0.30);
        (at, turn * Quat::from_rotation_x(-0.5))
    }

    /// One tick of the game, with the head and the hands where they are now.
    pub fn tick(&mut self) {
        if self.over.is_some() {
            return;
        }
        let mut frame = XrFrame::synthetic(
            0,
            (TICK * 1e9) as i64,
            XrStereoViews::default(),
            XrActions::default(),
            [840, 880],
        );
        let gaze = Quat::from_rotation_y(self.head.yaw) * Quat::from_rotation_x(self.head.pitch);
        for (view, side) in [(&mut frame.views.left, -1.0), (&mut frame.views.right, 1.0)] {
            let view: &mut XrView = view;
            let at = gaze * Vec3::X * side * 0.032 - Vec3::Y * self.low;
            view.pose = XrPose::new(at, gaze);
        }
        let mut buttons = (XrButtons::from_bits(0), XrButtons::from_bits(0));
        if self.walk.sprint {
            buttons.0 |= XrButtons::THUMBSTICK_CLICK;
        }
        if self.walk.jump {
            buttons.1 |= XrButtons::PRIMARY;
        }
        frame.actions = XrActions::new(
            self.left
                .controller(XrHand::Left)
                .with_thumbstick(Vec2::new(0.0, self.walk.forward))
                .with_buttons(buttons.0),
            self.right.controller(XrHand::Right).with_buttons(buttons.1),
        );
        let stepped = self.player.step(&frame, TICK);
        let ended = self.player.take_ended();
        match self.game().mode() {
            // The film ends with the lights going up on the last lap.
            _ if ended || self.game().in_title() || self.game().route().is_late() != self.late => {
                self.over = Some(Event::Ended);
            }
            Mode::Walk { zone } if zone == self.zone => {
                self.last = Outcome::of(self.game(), self.zone);
            }
            _ => self.over = Some(Event::ZoneCompleted(self.zone)),
        }
        match stepped {
            Ok((origin, _)) => self.origin = origin,
            // The scene that comes next need not be there.
            Err(_) if self.over.is_some() => {}
            Err(e) => self.troubles.push(format!("the player stops: {e}")),
        }
        if let Some(watch) = &mut self.watch {
            watch(&mut self.player, &frame, self.origin, self.shot.take());
        }
    }

    /// A tick in which both hands hang.
    fn idle(&mut self) {
        self.tick();
        for hand in [XrHand::Left, XrHand::Right] {
            let (at, turn) = self.rest(hand);
            self.put(hand, at, turn);
        }
    }

    /// Lets `seconds` pass.
    pub fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds / TICK).ceil() as usize {
            self.idle();
        }
    }

    /// Moves `hand` in `ticks` ticks to where `to` says it should be by then.
    fn bring(&mut self, hand: XrHand, ticks: usize, to: impl Fn(&Self) -> (Vec3, Quat)) {
        let (from, turned) = self.hand(hand);
        for n in 1..=ticks {
            let k = n as f32 / ticks as f32;
            let (at, turn) = to(self);
            self.put(hand, from.lerp(at, k), turned.slerp(turn, k));
            self.tick();
        }
    }

    fn put_back(&mut self, hand: XrHand) {
        self.bring(hand, 8, |player| player.rest(hand));
    }

    /// Which hand holds something, and what.
    pub fn held(&self) -> Option<(XrHand, usize)> {
        [XrHand::Right, XrHand::Left].into_iter().find_map(|hand| match self.state(hand) {
            HandState::HoldingItem { item, .. } => Some((hand, item)),
            _ => None,
        })
    }

    fn item(&self, item: usize) -> Vec3 {
        self.game().item_at(item).unwrap_or(Vec3::ZERO)
    }

    fn trouble(&mut self, mut what: String) {
        what.truncate(400);
        let at = self.game().player().feet;
        self.troubles.push(format!("{what} (feet {at:.2})"));
    }

    fn note(&mut self, what: String, at: Vec3, how: Way) {
        let feet = self.game().player().feet;
        self.reaches.push(Reach {
            what,
            height: at.y - feet.y,
            away: at.distance(self.eye()),
            across: (at - feet).with_y(0.0).length(),
            how,
        });
    }

    fn name_of(&self, target: Target) -> String {
        let named = self.game().world.zone(self.zone).and_then(|loaded| {
            let gameplay = &loaded.zone.gameplay;
            let set = gameplay.film.as_ref();
            Some(match target {
                Target::Item(i) => format!("item {}", gameplay.items.get(i)?.name),
                Target::Toy(i) => format!("toy {}", gameplay.toys.get(i)?.name),
                Target::Fixture(i) => format!("fixture {}", gameplay.fixtures.get(i)?.name),
                Target::Spot(i) => format!("spot {}", set?.spots.get(i)?.name),
                Target::Cradle(i) => format!("cradle {}", set?.cradles.get(i)?.name),
                Target::Swap(i) => format!("double {}", set?.swaps.get(i)?.name),
                _ => return None,
            })
        });
        named.unwrap_or_else(|| format!("{target:?}"))
    }

    /// Does what the key does: takes, uses, holds up or works what the player looks at.
    fn interact(&mut self, step: usize) {
        let target = self.play_of().vr_looks_at();
        match (target, self.held()) {
            (Target::Item(item), None) => self.take(item),
            (Target::Item(_) | Target::Spot(_) | Target::Cradle(_), Some(_)) => self.use_on(target),
            (Target::Swap(swap), Some(_)) => self.cover(swap),
            (Target::Toy(_) | Target::Fixture(_), _) => self.work(target, 0.25),
            (Target::Mark(_), Some(_)) => self.throw(),
            // Looking is enough to be told.
            (Target::Remark(_), _) => self.wait(0.1),
            _ => self.trouble(format!("step {step}: nothing to do about {target:?}")),
        }
    }

    /// The room is unloaded, as when the player is somewhere else, and is there again as `fresh`.
    pub fn unload(&mut self, mut fresh: World) {
        let zone = self.zone;
        self.player.let_go();
        (self.left.grip, self.right.grip) = (0.0, 0.0);
        let game = self.player.game_mut();
        game.world.zones[zone] = None;
        game.refresh_streamed_zone(zone);
        game.world.zones[zone] = fresh.zones[zone].take();
        game.refresh_streamed_zone(zone);
        self.player.install_streamed_zone_visuals(zone);
    }

    /// Plays `steps`.
    pub fn play(&mut self, steps: &[Step]) {
        for (index, &step) in steps.iter().enumerate() {
            if self.over.is_some() {
                return;
            }
            match step {
                Step::Interact | Step::Hold(_) => self.interact(index),
                Step::Wind { turns, .. } => match self.play_of().vr_looks_at() {
                    target @ (Target::Toy(_) | Target::Fixture(_)) => self.work(target, turns),
                    target => self.trouble(format!("step {index}: no wheel but {target:?}")),
                },
                Step::Drop => self.let_go(),
                Step::Throw => self.throw(),
                Step::Goggles => self.goggles(),
                Step::HoldGoggles(_) => {
                    self.trouble(format!("step {index}: the hands cannot hold the goggles' switch"));
                }
                Step::Shot(name) | Step::ShotFrom { name, .. } => {
                    self.shot = Some(name);
                    self.idle();
                }
                _ => {
                    let mut runner = ScriptRunner::new(vec![step]);
                    while !runner.finished() && self.over.is_none() {
                        let player = self.game().player();
                        let view = PlayerView {
                            item: runner.seeks().and_then(|item| self.game().item_at(item)),
                            ..player.view()
                        };
                        let input = runner.tick(TICK, &view).input;
                        self.head.yaw = wrap_angle(self.head.yaw + input.look_yaw);
                        self.head.pitch += input.look_pitch;
                        self.walk = Walk {
                            forward: input.forward,
                            sprint: input.sprint,
                            jump: input.jump,
                        };
                        self.idle();
                    }
                    self.walk = Walk::default();
                    if !runner.stuck().is_empty() {
                        self.trouble(format!("step {index} timed out: {step:?}"));
                    }
                }
            }
        }
    }

    /// Waits for the way out to take the player, if they stand in it.
    pub fn leave(&mut self) {
        for _ in 0..1800 {
            if self.over.is_some() {
                return;
            }
            self.idle();
        }
    }

    /// Plays the room by its own script, from where the player comes in.
    pub fn play_room(&mut self) {
        let steps = self.script();
        self.play(&steps);
        self.leave();
    }

    /// The room's own script for this visit.
    pub fn script(&self) -> Vec<Step> {
        let route = self.game().route();
        let Some(loaded) = self.game().world.zone(self.zone) else {
            return Vec::new();
        };
        let reels = route.reels();
        let lit = route.is_late().then(|| route.lit());
        let again = reels > 0 || route.home() || route.astray() || lit.is_some();
        let mut steps = match loaded.zone.revisit {
            Some(revisit) if again => {
                let clue = route.clue();
                let take = clue.map_or(0, |clue| clue.mouth);
                let mut steps = revisit(&Visit { clue, reels, lit, take });
                if route.home() {
                    // And on into the third lap.
                    let exit = loaded.zone.exits.first().map(|exit| exit.trigger_center);
                    steps.extend(exit.into_iter().flat_map(to_the_matinee));
                }
                steps
            }
            _ => {
                let mut steps = loaded.zone.gameplay.solve.clone();
                steps.extend_from_slice(&loaded.zone.script);
                steps
            }
        };
        if (route.summer() || route.is_late()) && self.game().goggles_on() {
            steps.splice(0..0, [Step::Goggles, Step::Wait(1.0)]);
        }
        steps
    }
}

#[cfg(test)]
mod tests;
