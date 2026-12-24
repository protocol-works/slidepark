//! Both hands at once: on one wheel, on one lever, with something in each, and with one of the
//! controllers gone.

use relic::glam::{Quat, Vec3};
use relic_xr::{XrActions, XrControllerState, XrHand, XrPose};
use slidepark::game::Game;
use slidepark::input::Input;
use slidepark::interact::spec::Pose3;
use slidepark::interact::{Target, VrMechanism};
use slidepark::zones::PIER;

use super::super::grasp::grasp_pose_for;
use super::lap_two_whale::zone_idx;
use super::load_zone_game;
use crate::hands::{GrabButton, HandState, VrHands};
use crate::toolbelt::Toolbelt;

const TICK: f32 = 1.0 / 72.0;
/// The ball and two fish on the pier, and where somebody stands before these.
const BALL: usize = 1;
const FISH: usize = 3;
const ANOTHER_FISH: usize = 4;
const BY_THE_CRATE: Vec3 = Vec3::new(4.3, 0.0, 14.4);

struct Rig {
    zone: usize,
    game: Game,
    hands: VrHands,
    belt: Toolbelt,
    /// Where the left and the right hand are, if their controllers are there.
    at: [Option<Vec3>; 2],
    grips: [f32; 2],
}

impl Rig {
    fn new(zone: usize) -> Self {
        let game = load_zone_game(zone);
        Self {
            zone,
            belt: Toolbelt::new(game.player().eye(), 0.0),
            game,
            hands: VrHands::default(),
            at: [None; 2],
            grips: [0.0; 2],
        }
    }

    fn actions(&self) -> XrActions {
        let hand = |which: XrHand, at: Option<Vec3>, grip: f32| {
            let pose = at.map(|position| XrPose {
                position,
                orientation: Quat::IDENTITY,
            });
            XrControllerState::new(which)
                .with_grip_pose(pose)
                .with_aim_pose(pose)
                .with_squeeze(grip)
        };
        XrActions::new(
            hand(XrHand::Left, self.at[0], self.grips[0]),
            hand(XrHand::Right, self.at[1], self.grips[1]),
        )
    }

    fn tick(&mut self) {
        let actions = self.actions();
        let eye = self.game.player().eye();
        self.hands.step(
            TICK,
            self.zone,
            eye,
            &actions,
            &mut self.game,
            &mut self.belt,
        );
    }

    /// Takes hold with both hands, at `left` and at `right`.
    fn grips(&mut self, left: Vec3, right: Vec3) {
        (self.at, self.grips) = ([Some(left), Some(right)], [0.0; 2]);
        self.tick();
        self.grips = [1.0; 2];
        self.tick();
    }

    fn takes(&mut self, item: usize) -> Option<HandState> {
        let pickup_from = self.game.play_mut().vr_pick_up(self.zone, item)?;
        Some(HandState::HoldingItem {
            item,
            pickup_from: Pose3::new(pickup_from.position, pickup_from.rotation),
            grasp: grasp_pose_for(""),
            pull_t: 0.0,
            pull_duration: 0.14,
            caught: false,
            button: GrabButton::Grip,
        })
    }

    fn drops(&self, hand: XrHand) -> bool {
        !matches!(self.hands.state(hand), HandState::HoldingItem { .. })
    }
}

/// The first gauge wheel of the cistern, held with both hands: its hub, its axis, how far it turns from
/// one state to the next, and the rig.
fn at_a_wheel() -> (Rig, impl Fn(f32) -> Quat, [Vec3; 3], f32) {
    let mut rig = Rig::new(zone_idx("cistern"));
    let found = (rig.game.play()).vr_toy_mechanism(rig.zone, &rig.game.world, 0);
    let Some(VrMechanism::Wheel {
        hub,
        axis,
        rim_radius,
        angle_per_unit,
        ..
    }) = found
    else {
        panic!("a wheel");
    };
    (rig.game).teleport_player(Vec3::new(hub.x + axis.x * 0.78, 0.0, hub.z));
    rig.game.step(TICK, &Input::default());
    let [low, high] = [-1.0, 1.0].map(|side| hub + Vec3::Y * rim_radius * side);
    rig.grips(low, high);
    for hand in [XrHand::Left, XrHand::Right] {
        let state = rig.hands.state(hand);
        assert!(
            matches!(state, HandState::AttachedWheel { .. }),
            "{state:?}"
        );
    }
    let turn = move |states: f32| Quat::from_axis_angle(axis, angle_per_unit * states);
    let turns = rig.game.play().vr_toy_turns(rig.zone, 0);
    (rig, turn, [hub, low, high], turns)
}

#[test]
fn a_wheel_turns_with_one_hand_while_the_other_rests_on_it() {
    for turning in [0, 1] {
        let (mut rig, turn, [hub, low, high], before) = at_a_wheel();
        for step in 1..=20 {
            let from = [low, high][turning];
            rig.at[turning] = Some(hub + turn(0.4 * step as f32 / 20.0) * (from - hub));
            rig.tick();
        }
        let turned = rig.game.play().vr_toy_turns(rig.zone, 0) - before;
        assert!((turned - 0.4).abs() < 0.06, "hand {turning}: {turned}");
        // Letting go with one of them changes nothing; with the last one it comes to rest.
        rig.grips[0] = 0.0;
        rig.tick();
        let turned = rig.game.play().vr_toy_turns(rig.zone, 0) - before;
        assert!((turned - 0.4).abs() < 0.06, "hand {turning}: {turned}");
        rig.grips[1] = 0.0;
        rig.tick();
        let turned = rig.game.play().vr_toy_turns(rig.zone, 0) - before;
        assert!(turned.abs() < 1e-3, "{turned}");
    }
}

#[test]
fn two_hands_turn_a_wheel_no_faster_than_one() {
    let (mut rig, turn, [hub, low, high], before) = at_a_wheel();
    for step in 1..=20 {
        let turned = turn(0.4 * step as f32 / 20.0);
        rig.at = [low, high].map(|from| Some(hub + turned * (from - hub)));
        rig.tick();
    }
    let turned = rig.game.play().vr_toy_turns(rig.zone, 0) - before;
    assert!((turned - 0.4).abs() < 0.06, "{turned}");
}

#[test]
fn a_lever_follows_the_hand_that_pulls_it() {
    for pulling in [0, 1] {
        let mut rig = Rig::new(2);
        let _ = rig.game.play_mut().vr_pick_up(2, 0);
        let (play, world) = rig.game.split_mut();
        assert!(play.vr_place(2, world, 0, 0));
        let found = (rig.game.play()).vr_fixture_mechanism(2, &rig.game.world, 0);
        let Some(VrMechanism::Lever {
            pivot,
            axis,
            angle,
            grip_offset,
            ..
        }) = found
        else {
            panic!("a lever");
        };
        let stands = Vec3::new(0.0, 0.35 - slidepark::player::EYE_HEIGHT, -0.65);
        rig.game.teleport_player(pivot + stands);
        let at = |k: f32| pivot + Quat::from_axis_angle(axis, angle * k) * grip_offset;
        rig.grips(at(0.0), at(0.0));
        for k in [0.2, 0.45] {
            rig.at[pulling] = Some(at(k));
            rig.tick();
        }
        // Whichever hand rests has gone along.
        rig.tick();
        for hand in [XrHand::Left, XrHand::Right] {
            let HandState::AttachedLever { current_k, .. } = rig.hands.state(hand) else {
                panic!("{hand:?} has let go");
            };
            assert!(current_k > 0.3, "{hand:?} of {pulling}: {current_k}");
        }
        rig.at[pulling] = Some(at(0.96));
        rig.tick();
        assert!(rig.game.play().vr_is_step_done(2, 1));
        rig.tick();
        for hand in [XrHand::Left, XrHand::Right] {
            let state = rig.hands.state(hand);
            assert!(
                !matches!(state, HandState::AttachedLever { .. }),
                "{state:?}"
            );
        }
    }
}

/// Somebody on the pier of 1936 before a crate of grey fish, with the ball in colour in one hand and
/// one of the fish in the other.
fn by_the_crate(ball: usize) -> Rig {
    let mut rig = Rig::new(PIER);
    // The ball is of today, the fish is of 1936.
    let of_today = rig.takes(BALL);
    let on = Input {
        goggles: !rig.game.goggles_on(),
        ..Input::default()
    };
    rig.game.step(TICK, &on);
    for _ in 0..90 {
        rig.game.step(TICK, &Input::default());
    }
    rig.game.teleport_player(BY_THE_CRATE);
    let eye = rig.game.player().eye();
    let fish = rig.game.play().item_at(PIER, ANOTHER_FISH);
    let to = fish.expect("it is there") - eye;
    let player = rig.game.player();
    let turn = Input {
        look_yaw: (-to.x).atan2(-to.z) - player.yaw,
        look_pitch: (to.y / to.length()).asin() - player.pitch,
        ..Input::default()
    };
    rig.game.step(TICK, &turn);
    assert!(rig.game.player().look_dir().angle_between(to) < 0.02);
    let other = rig.takes(FISH);
    let held = [of_today, other].map(|state| state.expect("it is there"));
    let hands = [&mut rig.hands.left, &mut rig.hands.right];
    for (index, slot) in hands.into_iter().enumerate() {
        slot.state = held[usize::from(index != ball)];
    }
    rig.at = [-0.05, 0.05].map(|side| Some(eye + Vec3::new(side, -0.35, -0.35)));
    // The buttons are down already.
    rig.grips = [1.0; 2];
    let down = rig.actions();
    rig.hands.rest(&down);
    rig
}

#[test]
fn what_fits_counts_in_either_hand() {
    for ball in [0, 1] {
        let mut rig = by_the_crate(ball);
        for _ in 0..3 {
            rig.tick();
            rig.game.step(TICK, &Input::default());
        }
        assert_eq!(
            rig.game.play().vr_looks_at(),
            Target::Item(ANOTHER_FISH),
            "ball in {ball}"
        );
        let prompt = rig.game.hud().prompt.as_ref().expect("a prompt");
        assert!(prompt.available, "ball in {ball}: {prompt:?}");
    }
}

#[test]
fn a_hand_whose_controller_is_gone_for_good_lets_go() {
    let mut rig = by_the_crate(1);
    rig.tick();
    let there = rig.at;
    // A gap in the tracking is none of that.
    rig.at[1] = None;
    for _ in 0..40 {
        rig.tick();
    }
    assert!(!rig.drops(XrHand::Right));
    // Nor is the menu of the headset, which takes both.
    rig.at = [None; 2];
    for _ in 0..300 {
        rig.tick();
    }
    assert!(!rig.drops(XrHand::Left) && !rig.drops(XrHand::Right));
    rig.at = there;
    rig.tick();
    assert!(!rig.drops(XrHand::Right));
    rig.at[1] = None;
    for _ in 0..150 {
        rig.tick();
    }
    assert!(rig.drops(XrHand::Right) && !rig.drops(XrHand::Left));
    assert!(!rig.game.play().vr_item_is_held(PIER, BALL));
}
