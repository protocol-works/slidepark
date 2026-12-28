//! A thing in a hand: it follows the hand, is used with the other button, and is fitted, put down
//! or thrown when the hand lets go.

use relic::prelude::*;
use relic_xr::{XrHand, XrPose};
use slidepark::game::Game;
use slidepark::interact::spec::Pose3;

use super::HandState;
use super::film::Held;
use super::grasp::{GraspPose, ease_out_cubic, grasp_pose_for, grasp_pose_of};
use super::motion::HapticQueue;
use super::slot::{FeedbackCue, HandSlot};
use super::target::find_matching_socket;

/// Seconds the hand takes to close round what a held thing has become.
const BECOMES_SECONDS: f32 = 0.14;
/// A hand slower than this, in metres per second, puts down what it lets go of.
const PUT_DOWN: f32 = 1.4;

impl HandSlot {
    /// One frame of [`HandState::HoldingItem`]. `pressed` says whether the button that does not
    /// hold the thing went down now. Returns whether the goggles are to be switched.
    #[expect(
        clippy::too_many_arguments,
        reason = "per-hand step borrows the game and the haptic queue explicitly"
    )]
    pub(super) fn step_holding(
        &mut self,
        hand: XrHand,
        dt: f32,
        zone: usize,
        head_eye: Vec3,
        grip: Pose3,
        aim: XrPose,
        pressed: bool,
        game: &mut Game,
        haptics: &mut HapticQueue,
    ) -> bool {
        let HandState::HoldingItem {
            item,
            pickup_from,
            grasp,
            pull_t,
            pull_duration,
            caught,
            button,
        } = self.state
        else {
            return false;
        };
        let pull_t = (pull_t + dt / pull_duration.max(1e-3)).min(1.0);
        let k = ease_out_cubic(pull_t);
        if !caught && pull_t >= 1.0 {
            haptics.push(hand, 0.45, 0.04, 80.0);
        }
        self.state = HandState::HoldingItem {
            item,
            pickup_from,
            grasp,
            pull_t,
            pull_duration,
            caught: caught || pull_t >= 1.0,
            button,
        };
        if !game.play().vr_item_is_held(zone, item) {
            // Somebody else has it: the other hand, or the room.
            self.let_go(grasp, k);
            return false;
        }
        let target = grasp.item_world_pose(hand, grip, k);
        let pose = Pose3::new(
            pickup_from.position.lerp(target.position, k),
            pickup_from.rotation.slerp(target.rotation, k).normalize(),
        );
        game.play_mut().vr_set_held_pose(zone, item, pose);

        let eyes = (head_eye, grip.position);
        match self.use_held(hand, dt, zone, eyes, aim, item, pressed, game, haptics) {
            Held::Stays => {}
            Held::Switches => return true,
            Held::Gone => {
                self.let_go(grasp, k);
                return false;
            }
            Held::Becomes(other) => {
                self.state = HandState::HoldingItem {
                    item: other,
                    pickup_from: pose,
                    grasp: (game.world.zone(zone))
                        .and_then(|z| z.zone.gameplay.items.get(other))
                        .map_or_else(|| grasp_pose_for(""), grasp_pose_of)
                        .for_hand(hand),
                    pull_t: 0.0,
                    pull_duration: BECOMES_SECONDS,
                    caught: true,
                    button,
                };
                return false;
            }
        }
        if self.button_held(button) {
            return false;
        }

        let (linear, angular) = self.ring.velocity();
        let cradle = (game.play().vr_cradle(zone, &game.world, item))
            .filter(|_| linear.length() < PUT_DOWN);
        if let Some(socket) = find_matching_socket(zone, item, pose.position, game) {
            let focus = (game.world.zone(zone))
                .and_then(|z| z.zone.gameplay.sockets.get(socket))
                .map(|s| (s.focus, s.radius.clamp(0.10, 0.30)));
            let (play, world) = game.split_mut();
            if play.vr_place(zone, world, item, socket) {
                haptics.push(hand, 0.55, 0.06, 80.0);
                if let Some((at, radius)) = focus {
                    self.feedback = FeedbackCue::success(at, radius);
                }
            }
        } else if let Some(cradle) = cradle {
            let (play, world) = game.split_mut();
            play.vr_use(zone, world, cradle, item);
            haptics.push(hand, 0.55, 0.06, 80.0);
        } else {
            let (play, world) = game.split_mut();
            play.vr_release(zone, world, item, pose, linear, angular);
            haptics.push(hand, 0.2, 0.025, 120.0);
        }
        self.let_go(grasp, k);
        false
    }

    /// The hand is empty, and relaxes.
    fn let_go(&mut self, grasp: GraspPose, k: f32) {
        self.start_release_blend(grasp, k);
        self.state = HandState::Empty;
    }
}
