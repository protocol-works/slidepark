//! What is not meant for a thing in the hand: the fist that closes round it, a pull that closes the
//! menu, a gap in the tracking, and the answer of the other hand.

use relic::glam::{Quat, Vec3};
use relic_xr::{XrActions, XrControllerState, XrHand, XrPose};
use slidepark::game::Game;
use slidepark::input::Input;
use slidepark::interact::Target;
use slidepark::interact::spec::Pose3;
use slidepark::zones::PIER;

use super::super::grasp::grasp_pose_for;
use super::load_zone_game;
use crate::hands::{GrabButton, HandState, VrHands};
use crate::toolbelt::Toolbelt;

const TICK: f32 = 1.0 / 72.0;
/// A thing of today, which comes along in colour, and a prop of the film without any.
const LIFEBUOY: usize = 0;
const PROP: usize = 3;

/// One hand: where it is, and how far its grip and its trigger are pulled.
#[derive(Clone, Copy)]
struct Hand {
    at: Vec3,
    grip: f32,
    trigger: f32,
}

struct Rig {
    game: Game,
    hands: VrHands,
    belt: Toolbelt,
    left: Hand,
    right: Hand,
}

impl Rig {
    /// Somebody on the pier of 1936 with a lifebuoy in colour in the right hand, just taken, and a
    /// grey prop in the left.
    fn new() -> Self {
        let mut game = load_zone_game(PIER);
        game.step(TICK, &Input::default());
        let eye = game.player().eye();
        let ahead = game.player().look_dir();
        let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
        let hand = |side: Vec3| Hand {
            at: eye + ahead * 0.45 - Vec3::Y * 0.3 + side,
            grip: 1.0,
            trigger: 0.0,
        };
        let (left, right) = (hand(side * -0.05), hand(side * 0.05));
        let mut rig = Self {
            belt: Toolbelt::new(eye, 0.0),
            hands: VrHands::default(),
            game,
            left,
            right,
        };
        // The buttons are down already when the things are in the hands.
        rig.hands.rest(&rig.actions(true));
        rig.hands.right.state = rig.takes(LIFEBUOY);
        let on = Input {
            goggles: true,
            ..Input::default()
        };
        if !rig.game.goggles_on() {
            rig.game.step(TICK, &on);
        }
        for _ in 0..60 {
            rig.game.step(TICK, &Input::default());
        }
        rig.hands.left.state = rig.takes(PROP);
        assert!(rig.colour(LIFEBUOY) && !rig.colour(PROP));
        rig
    }

    fn takes(&mut self, item: usize) -> HandState {
        let pickup_from = self.game.play_mut().vr_pick_up(PIER, item).expect("it is there");
        HandState::HoldingItem {
            item,
            pickup_from: Pose3::new(self.right.at, pickup_from.rotation),
            grasp: grasp_pose_for(""),
            pull_t: 0.0,
            pull_duration: 0.14,
            caught: false,
            button: GrabButton::Grip,
        }
    }

    fn colour(&self, item: usize) -> bool {
        self.game.play().film(PIER).expect("a film set").has_colour(item)
    }

    fn actions(&self, tracked: bool) -> XrActions {
        let state = |which: XrHand, hand: Hand, other: Hand| {
            let way = (other.at - hand.at).normalize_or(Vec3::NEG_Z);
            let pose = Some(XrPose {
                position: hand.at,
                orientation: Quat::from_rotation_arc(Vec3::NEG_Z, way),
            });
            XrControllerState::new(which)
                .with_grip_pose(pose.filter(|_| tracked))
                .with_aim_pose(pose.filter(|_| tracked))
                .with_squeeze(hand.grip)
                .with_trigger(hand.trigger)
        };
        XrActions::new(
            state(XrHand::Left, self.left, self.right),
            state(XrHand::Right, self.right, self.left),
        )
    }

    fn tick(&mut self, tracked: bool) {
        let actions = self.actions(tracked);
        let eye = self.game.player().eye();
        self.hands
            .step(TICK, PIER, eye, &actions, &mut self.game, &mut self.belt);
    }

    fn ticks(&mut self, count: usize) {
        for _ in 0..count {
            self.tick(true);
        }
    }

    /// How far the lifebuoy gets along `way` in the next moment.
    fn flies(&mut self, way: Vec3) -> f32 {
        let at = |rig: &Self| rig.game.item_at(LIFEBUOY).expect("the lifebuoy");
        let from = at(self);
        for _ in 0..12 {
            self.game.step(TICK, &Input::default());
        }
        (at(self) - from).dot(way)
    }

    /// Swings the right hand and ends the swing.
    fn swing(&mut self) -> Vec3 {
        let way = self.game.player().look_dir().with_y(0.0).normalize_or(Vec3::Z);
        self.ticks(30);
        for _ in 0..8 {
            self.right.at += way * 1.5 * TICK;
            self.tick(true);
        }
        way
    }
}

#[test]
fn colour_goes_across_once_when_both_hands_pull() {
    let mut rig = Rig::new();
    rig.ticks(40);
    assert_eq!(rig.hands.uses(XrHand::Right), Some(Target::Item(PROP)));
    assert_eq!(rig.hands.uses(XrHand::Left), Some(Target::Item(LIFEBUOY)));
    (rig.left.trigger, rig.right.trigger) = (1.0, 1.0);
    rig.ticks(3);
    assert!(rig.colour(PROP) && !rig.colour(LIFEBUOY), "it went across");
    // And it comes back with the next pull.
    (rig.left.trigger, rig.right.trigger) = (0.0, 0.0);
    rig.ticks(30);
    rig.left.trigger = 1.0;
    rig.ticks(3);
    assert!(!rig.colour(PROP) && rig.colour(LIFEBUOY), "it came back");
}

#[test]
fn a_fist_that_closes_round_a_thing_does_not_use_it() {
    let mut rig = Rig::new();
    rig.ticks(3);
    rig.right.trigger = 1.0;
    rig.ticks(40);
    assert!(rig.colour(LIFEBUOY) && !rig.colour(PROP));
    // The next pull is meant.
    rig.right.trigger = 0.0;
    rig.ticks(3);
    rig.right.trigger = 1.0;
    rig.ticks(3);
    assert!(rig.colour(PROP));
}

#[test]
fn the_pull_that_closes_the_menu_does_not_use_what_is_held() {
    let mut rig = Rig::new();
    rig.ticks(40);
    rig.right.trigger = 1.0;
    let actions = rig.actions(true);
    rig.hands.rest(&actions);
    rig.ticks(10);
    assert!(rig.colour(LIFEBUOY) && !rig.colour(PROP));
}

#[test]
fn a_thing_let_go_of_behind_the_menu_falls() {
    let mut rig = Rig::new();
    let way = rig.swing();
    rig.right.grip = 0.0;
    let actions = rig.actions(true);
    for _ in 0..30 {
        rig.hands.rest(&actions);
    }
    rig.tick(true);
    assert!(matches!(rig.hands.state(XrHand::Right), HandState::Empty));
    assert!(rig.flies(way) < 0.05);
}

#[test]
fn a_thing_let_go_of_out_of_sight_falls() {
    let mut rig = Rig::new();
    let way = rig.swing();
    rig.right.grip = 0.0;
    for _ in 0..30 {
        rig.tick(false);
    }
    rig.tick(true);
    assert!(matches!(rig.hands.state(XrHand::Right), HandState::Empty));
    assert!(rig.flies(way) < 0.05);
}

#[test]
fn a_swing_still_throws() {
    let mut rig = Rig::new();
    let way = rig.swing();
    rig.right.grip = 0.0;
    rig.tick(true);
    assert!(rig.flies(way) > 0.12);
}
