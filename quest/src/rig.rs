//! The player's body in VR: where the tracked space stands in the park, and what the head and
//! the controllers ask of the game.
//!
//! The game turns its player by changes of heading. Here the head decides: every frame the
//! player is turned to face where the headset faces, so walking, the reticle and the torch
//! follow the player's gaze. The tracked space itself turns only in snaps of the right stick,
//! and on a ride, which carries it along.

use relic::prelude::*;
use relic_xr::{XrActions, XrButtons, XrPose, XrStereoViews};
use slidepark::input::Input;
use slidepark::script::wrap_angle;

use crate::locomotion::{LocomotionConfig, MoveMode, TurnMode, smooth_turn_delta};

/// How far one push of the right stick turns the player in tests.
#[cfg(test)]
const SNAP_TURN: f32 = std::f32::consts::FRAC_PI_6;
/// The stick must pass this to turn, and come back under half of it before it turns again.
const SNAP_AT: f32 = 0.7;
/// Walk stick travel that counts as rest.
const DEAD_ZONE: f32 = 0.15;
/// A trigger or grip pulled this far is pressed.
const PRESSED: f32 = 0.6;

/// Where the head looks in the tracked space.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Head {
    /// Heading in radians; `0` looks down `-Z`, positive is to the left.
    pub yaw: f32,
    /// Pitch in radians, positive up.
    pub pitch: f32,
}

impl Head {
    /// The head between two eyes.
    pub fn between(views: &XrStereoViews) -> Self {
        Self::looking(views.left.pose.orientation)
    }

    /// The heading and pitch of an orientation. Looking nearly straight up or down, the
    /// heading is that of the top of the head, which stays steady where the gaze's does not.
    pub fn looking(turn: Quat) -> Self {
        let gaze = turn * Vec3::NEG_Z;
        let flat = if gaze.y.abs() < 0.97 {
            gaze
        } else {
            turn * Vec3::Y * -gaze.y.signum()
        };
        Self {
            yaw: heading(flat),
            pitch: gaze.y.clamp(-1.0, 1.0).asin(),
        }
    }
}

/// The heading of a direction: `0` is `-Z`, positive to the left.
fn heading(direction: Vec3) -> f32 {
    (-direction.x).atan2(-direction.z)
}

/// The controls that act once per press.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Pressed {
    interact: bool,
    jump: bool,
    drop: bool,
    throw: bool,
    flashlight: bool,
    goggles: bool,
}

impl Pressed {
    fn of(actions: &XrActions) -> Self {
        let (left, right) = (&actions.left, &actions.right);
        Self {
            interact: right.trigger > PRESSED,
            jump: right.buttons.contains(XrButtons::PRIMARY),
            drop: right.buttons.contains(XrButtons::SECONDARY),
            throw: right.squeeze > PRESSED,
            flashlight: left.buttons.contains(XrButtons::PRIMARY),
            goggles: left.buttons.contains(XrButtons::SECONDARY),
        }
    }
}

/// How the tracked space is carried through the park.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Carried {
    /// By the player's own feet.
    Walking,
    /// By the game's camera: `offset` is the space's heading relative to the camera's.
    Riding { offset: f32 },
}

/// The tracked space in the park.
#[derive(Clone, Copy, Debug)]
pub struct Rig {
    /// Heading of the tracked space.
    yaw: f32,
    carried: Carried,
    pressed: Pressed,
    /// The turning stick is still pushed over from the last turn.
    turning: bool,
}

impl Rig {
    /// A rig in which a head looking along `head` sees along `yaw` in the park.
    pub fn facing(yaw: f32, head: Head) -> Self {
        Self {
            yaw: wrap_angle(yaw - head.yaw),
            carried: Carried::Walking,
            pressed: Pressed::default(),
            turning: false,
        }
    }

    /// A rig in which a head looking along `head` sees along the direction `forward`.
    pub fn along(forward: Vec3, head: Head) -> Self {
        Self::facing(heading(forward), head)
    }

    /// The controls of this frame, for a player who now faces `yaw` and `pitch`.
    pub fn input(&mut self, head: Head, actions: &XrActions, yaw: f32, pitch: f32) -> Input {
        self.input_with(1.0 / 90.0, head, actions, yaw, pitch, LocomotionConfig::default(), false)
    }

    /// VR controls of this frame using configurable [`LocomotionConfig`]. When `vr_hands` is
    /// `true`, item/fixture/flashlight actions are handled directly by [`crate::hands::VrHands`]
    /// rather than desktop gaze [`Input`].
    #[expect(
        clippy::too_many_arguments,
        reason = "takes explicit dt, head, controller actions, player heading, and locomotion config"
    )]
    pub fn input_with(
        &mut self,
        dt: f32,
        head: Head,
        actions: &XrActions,
        yaw: f32,
        pitch: f32,
        config: LocomotionConfig,
        vr_hands: bool,
    ) -> Input {
        let turn = actions.right.thumbstick.x;
        if self.carried == Carried::Walking {
            match config.turn {
                TurnMode::Snap { degrees } => {
                    if self.turning {
                        self.turning = turn.abs() > SNAP_AT * 0.5;
                    } else if turn.abs() > SNAP_AT {
                        self.turning = true;
                        self.yaw = wrap_angle(self.yaw - degrees.to_radians() * turn.signum());
                    }
                }
                TurnMode::Smooth { rad_per_sec } => {
                    self.turning = false;
                    let delta = smooth_turn_delta(dt, turn, rad_per_sec, DEAD_ZONE);
                    self.yaw = wrap_angle(self.yaw + delta);
                }
            }
        }
        let stick = actions.left.thumbstick;
        let walk = if config.movement == MoveMode::Smooth && stick.length() > DEAD_ZONE {
            stick.clamp_length_max(1.0)
        } else {
            Vec2::ZERO
        };
        let (now, before) = (Pressed::of(actions), self.pressed);
        self.pressed = now;
        Input {
            forward: walk.y,
            strafe: walk.x,
            look_yaw: wrap_angle(self.yaw + head.yaw - yaw),
            look_pitch: head.pitch - pitch,
            sprint: config.movement == MoveMode::Smooth
                && actions.left.buttons.contains(XrButtons::THUMBSTICK_CLICK),
            jump: now.jump && !before.jump,
            interact: !vr_hands && now.interact && !before.interact,
            interact_held: !vr_hands && now.interact,
            flashlight: !vr_hands && now.flashlight && !before.flashlight,
            goggles: now.goggles && !before.goggles,
            drop: !vr_hands && now.drop && !before.drop,
            throw: !vr_hands && now.throw && !before.throw,
            start: (now.interact && !before.interact) || (now.jump && !before.jump),
            ..Input::default()
        }
    }

    /// Where the tracked space stands for a game camera at `eye` looking along `forward`.
    ///
    /// On foot the space keeps its own heading. While the game moves the camera (`riding`) the
    /// space turns with it, about the vertical only: the horizon stays level whatever the
    /// ride does, and the player can look around.
    pub fn origin(&mut self, eye: Vec3, forward: Vec3, riding: bool) -> XrPose {
        if riding {
            let course = heading(forward);
            let offset = match self.carried {
                Carried::Riding { offset } => offset,
                Carried::Walking => wrap_angle(self.yaw - course),
            };
            self.carried = Carried::Riding { offset };
            self.yaw = wrap_angle(course + offset);
        } else {
            self.carried = Carried::Walking;
        }
        XrPose::new(eye, Quat::from_rotation_y(self.yaw))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use relic_xr::{XrControllerState, XrHand};

    fn turned(yaw: f32, pitch: f32) -> Head {
        Head::looking(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch))
    }

    fn right_stick(x: f32) -> XrActions {
        XrActions::new(
            XrControllerState::inactive(XrHand::Left),
            XrControllerState::new(XrHand::Right).with_thumbstick(Vec2::new(x, 0.0)),
        )
    }

    #[test]
    fn a_head_gives_its_heading_and_pitch_even_looking_straight_down() {
        let head = turned(0.6, -0.4);
        assert!((head.yaw - 0.6).abs() < 1e-5 && (head.pitch + 0.4).abs() < 1e-5);
        for pitch in [-1.55, 1.55] {
            assert!((turned(0.6, pitch).yaw - 0.6).abs() < 1e-3, "{pitch}");
        }
    }

    #[test]
    fn the_player_turns_to_face_where_the_head_faces() {
        let mut rig = Rig::facing(1.0, turned(0.3, 0.0));
        let head = turned(0.8, 0.2);
        let input = rig.input(head, &XrActions::default(), 1.0, 0.0);
        assert!((input.look_yaw - 0.5).abs() < 1e-5);
        assert!((input.look_pitch - 0.2).abs() < 1e-5);
        // What the player sees is the same direction in the park.
        let origin = rig.origin(Vec3::ZERO, Vec3::NEG_Z, false);
        let gaze = origin.orientation * (Quat::from_rotation_y(0.8) * Vec3::NEG_Z);
        assert!((heading(gaze) - 1.5).abs() < 1e-5);
    }

    #[test]
    fn a_push_of_the_stick_turns_once_until_it_comes_back() {
        let mut rig = Rig::facing(0.0, Head::default());
        let mut turn = |x| {
            rig.input(Head::default(), &right_stick(x), 0.0, 0.0)
                .look_yaw
        };
        assert!((turn(1.0) + SNAP_TURN).abs() < 1e-5, "right turns right");
        assert!((turn(1.0) + SNAP_TURN).abs() < 1e-5, "held: no second turn");
        assert!((turn(0.0) + SNAP_TURN).abs() < 1e-5);
        assert!(turn(-1.0).abs() < 1e-5, "and left turns back");
    }

    #[test]
    fn a_ride_turns_the_space_without_a_jump_at_either_end() {
        let mut rig = Rig::facing(0.4, turned(0.9, 0.0));
        let before = rig.origin(Vec3::ZERO, Vec3::NEG_Z, false).orientation;
        // The ride begins with the camera where the player looked.
        let along = |yaw: f32| Quat::from_rotation_y(yaw) * Vec3::NEG_Z;
        let start = rig.origin(Vec3::ZERO, along(0.4), true).orientation;
        assert!(before.angle_between(start) < 1e-3);
        let bend = rig.origin(Vec3::ZERO, along(1.4), true).orientation;
        assert!((start.angle_between(bend) - 1.0).abs() < 1e-3);
        let after = rig.origin(Vec3::ZERO, Vec3::X, false).orientation;
        assert!(bend.angle_between(after) < 1e-3);
    }

    #[test]
    fn a_rig_set_along_a_camera_looks_where_the_camera_does_from_its_first_ride_frame() {
        let forward = Quat::from_rotation_y(2.1) * Vec3::NEG_Z;
        let mut rig = Rig::along(forward, Head::default());
        let origin = rig.origin(Vec3::ZERO, forward, true);
        assert!((origin.orientation * Vec3::NEG_Z).distance(forward) < 1e-4);
    }

    #[test]
    fn a_button_acts_once_per_press() {
        let mut rig = Rig::facing(0.0, Head::default());
        let held = XrActions::new(
            XrControllerState::new(XrHand::Left).with_buttons(XrButtons::SECONDARY),
            XrControllerState::new(XrHand::Right).with_trigger(1.0),
        );
        let first = rig.input(Head::default(), &held, 0.0, 0.0);
        let second = rig.input(Head::default(), &held, 0.0, 0.0);
        assert!(first.interact && first.interact_held && first.goggles);
        assert!(!second.interact && second.interact_held && !second.goggles);
    }
}
