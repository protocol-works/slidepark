//! The touchscreen's two thumbs: a floating stick under the left one and a drag to look under
//! the right one.
//!
//! Rune hands the scene every finger that lands on it, each with its own id
//! (`El::on_touch`), so the stick, the look drag and the on-screen buttons each follow their
//! own finger at the same time. [`TouchPad`] turns those fingers into a walk and turns of the
//! view. It is pure and works in the view's points, so it is tested directly; the shell feeds
//! it events and passes its output to [`Controls`](crate::app::controls::Controls) through the
//! same held-level path a game controller uses.
//!
//! Every tuning constant is here.

use crate::app::controls::PadHeld;
use crate::app::stick;

/// Radius of the stick's ring, in view points: how far the thumb travels for a full walk.
pub const STICK_RADIUS: f32 = 52.0;
/// Fraction of [`STICK_RADIUS`] the thumb may wander before the player moves, so a thumb resting
/// on the glass does not creep.
pub const STICK_DEAD_ZONE: f32 = 0.14;
/// Fraction of [`STICK_RADIUS`] at which the walk is full speed.
pub const STICK_OUTER_ZONE: f32 = 0.9;
/// Push the thumb this far past the ring's edge (as a fraction of [`STICK_RADIUS`]) and the
/// player runs.
pub const STICK_RUN: f32 = 1.2;
/// Beyond this fraction of [`STICK_RADIUS`] the ring follows the thumb, so turning back never
/// needs a long slide across the glass.
pub const STICK_FOLLOW: f32 = 1.6;
/// Share of the view's width, from the left, where a landing finger takes the stick.
pub const STICK_SIDE: f32 = 0.5;

/// The stick: free, or held by one finger.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Stick {
    /// No thumb on it.
    #[default]
    Free,
    /// A thumb holds it.
    Held {
        /// The finger.
        id: u64,
        /// The ring's centre, where the thumb landed (or where it has been dragged along to).
        origin: [f32; 2],
        /// Where the thumb is now.
        at: [f32; 2],
    },
}

/// The look drag: free, or following one finger.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Drag {
    /// No finger is looking.
    #[default]
    Free,
    /// A finger drags the view.
    Held {
        /// The finger.
        id: u64,
        /// Where it was at its last event.
        last: [f32; 2],
    },
}

/// An on-screen button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchButton {
    /// Use, pick up, fit, ride; held for the valve. Named for what it will do.
    Use,
    /// Put the carried thing down.
    Drop,
    /// Throw the carried thing.
    Throw,
    /// Jump.
    Jump,
    /// The torch.
    Torch,
    /// The then-and-now goggles, once found.
    Goggles,
    /// Open the pause panel.
    Pause,
}

impl TouchButton {
    /// Every button.
    pub const ALL: [Self; 7] = [
        Self::Use,
        Self::Drop,
        Self::Throw,
        Self::Jump,
        Self::Torch,
        Self::Goggles,
        Self::Pause,
    ];

    /// Its place in [`Self::ALL`].
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// Who took a finger that landed on the scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Claim {
    /// The stick.
    Stick,
    /// The look drag.
    Look,
    /// Neither (both are already held): the finger is ignored until it lifts.
    Ignored,
}

/// The stick as drawn: the ring's centre, the knob's offset from it (kept inside the ring) and
/// whether it is pushed far enough to run. In view points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StickView {
    /// The ring's centre.
    pub origin: [f32; 2],
    /// The knob, from the centre.
    pub knob: [f32; 2],
    /// Pushed past the ring: running.
    pub run: bool,
}

/// The scene's fingers: the stick and the look drag.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TouchPad {
    /// The stick.
    pub stick: Stick,
    /// The look drag.
    pub look: Drag,
}

fn sub(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn length(v: [f32; 2]) -> f32 {
    v[0].hypot(v[1])
}

impl TouchPad {
    /// Finger `id` landed at `at` on a view `width` points wide. On the left the stick takes it
    /// (unless a thumb already holds it), anywhere else, or as a second finger on the left, the
    /// look drag does.
    pub fn down(&mut self, id: u64, at: [f32; 2], width: f32) -> Claim {
        let left = at[0] < width * STICK_SIDE;
        if left && self.stick == Stick::Free {
            self.stick = Stick::Held { id, origin: at, at };
            Claim::Stick
        } else if self.look == Drag::Free {
            self.look = Drag::Held { id, last: at };
            Claim::Look
        } else {
            Claim::Ignored
        }
    }

    /// Finger `id` moved to `at`. Returns how far the view should turn, in points of drag
    /// (`+x` right, `+y` down), which is zero unless it is the look finger.
    pub fn moved(&mut self, id: u64, at: [f32; 2]) -> [f32; 2] {
        if let Stick::Held {
            id: held,
            origin,
            at: thumb,
        } = &mut self.stick
            && *held == id
        {
            *thumb = at;
            // Too far out, the ring is dragged along behind the thumb.
            let offset = sub(at, *origin);
            let reach = length(offset);
            let follow = STICK_FOLLOW * STICK_RADIUS;
            if reach > follow {
                let pull = (reach - follow) / reach;
                origin[0] += offset[0] * pull;
                origin[1] += offset[1] * pull;
            }
            return [0.0; 2];
        }
        match &mut self.look {
            Drag::Held { id: held, last } if *held == id => {
                let delta = sub(at, *last);
                *last = at;
                delta
            }
            _ => [0.0; 2],
        }
    }

    /// Finger `id` lifted, or the system took it.
    pub fn up(&mut self, id: u64) {
        if matches!(self.stick, Stick::Held { id: held, .. } if held == id) {
            self.stick = Stick::Free;
        }
        if matches!(self.look, Drag::Held { id: held, .. } if held == id) {
            self.look = Drag::Free;
        }
    }

    /// Lets go of every finger (the game paused, or the window lost focus).
    pub fn release_all(&mut self) {
        *self = Self::default();
    }

    /// The stick as drawn, while a thumb holds it.
    pub fn view(&self) -> Option<StickView> {
        let Stick::Held { origin, at, .. } = self.stick else {
            return None;
        };
        let offset = sub(at, origin);
        let reach = length(offset);
        let knob = if reach > STICK_RADIUS {
            [
                offset[0] / reach * STICK_RADIUS,
                offset[1] / reach * STICK_RADIUS,
            ]
        } else {
            offset
        };
        Some(StickView {
            origin,
            knob,
            run: reach >= STICK_RUN * STICK_RADIUS,
        })
    }

    /// What the stick holds, as a game controller's held state: walk `[strafe, forward]`
    /// (linear past the dead zone, full at the outer zone) and run. Never looks or uses.
    pub fn held(&self) -> PadHeld {
        let Some(view) = self.view() else {
            return PadHeld::default();
        };
        let Stick::Held { origin, at, .. } = self.stick else {
            return PadHeld::default();
        };
        let offset = sub(at, origin);
        // Screen down is walking back.
        let raw = [offset[0] / STICK_RADIUS, -offset[1] / STICK_RADIUS];
        PadHeld {
            walk: stick::radial(raw, STICK_DEAD_ZONE, STICK_OUTER_ZONE),
            sprint: view.run,
            ..PadHeld::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDTH: f32 = 844.0;

    #[test]
    fn the_left_thumb_walks_and_the_right_one_looks_at_the_same_time() {
        let mut pad = TouchPad::default();
        assert_eq!(pad.down(1, [150.0, 300.0], WIDTH), Claim::Stick);
        assert_eq!(pad.down(2, [600.0, 200.0], WIDTH), Claim::Look);
        assert_eq!(pad.down(3, [700.0, 100.0], WIDTH), Claim::Ignored);
        // Up the screen walks forward; the look finger turns by its own travel.
        assert_eq!(pad.moved(1, [150.0, 300.0 - STICK_RADIUS]), [0.0; 2]);
        assert_eq!(pad.moved(2, [630.0, 190.0]), [30.0, -10.0]);
        let held = pad.held();
        assert!((held.walk[1] - 1.0).abs() < 1e-5 && held.walk[0].abs() < 1e-5);
        assert!(!held.sprint, "a push to the ring walks");
        assert_eq!(
            pad.moved(3, [710.0, 100.0]),
            [0.0; 2],
            "the third is nobody's"
        );
        // Lifting one finger leaves the other where it was.
        pad.up(2);
        assert_eq!(pad.look, Drag::Free);
        assert!(pad.held().walk[1] > 0.99);
        pad.up(1);
        assert_eq!(pad.held(), PadHeld::default());
    }

    #[test]
    fn a_resting_thumb_does_not_creep_and_a_half_push_walks_slower() {
        let mut pad = TouchPad::default();
        pad.down(1, [100.0, 300.0], WIDTH);
        pad.moved(1, [100.0 + STICK_RADIUS * 0.1, 300.0]);
        assert_eq!(pad.held().walk, [0.0; 2], "inside the dead zone");
        pad.moved(1, [100.0 + STICK_RADIUS * 0.52, 300.0]);
        let walk = pad.held().walk;
        assert!(
            walk[0] > 0.4 && walk[0] < 0.6,
            "half way strafes at half speed: {walk:?}"
        );
    }

    #[test]
    fn pushing_past_the_ring_runs_and_the_ring_follows_a_long_drag() {
        let mut pad = TouchPad::default();
        pad.down(1, [200.0, 300.0], WIDTH);
        pad.moved(1, [200.0, 300.0 - STICK_RADIUS * 1.3]);
        let view = pad.view().expect("held");
        assert!(view.run && pad.held().sprint);
        assert!(
            (length(view.knob) - STICK_RADIUS).abs() < 1e-3,
            "the knob stays on the ring"
        );
        // Far out, the ring comes along: turning back is a short move.
        pad.moved(1, [200.0, 300.0 - STICK_RADIUS * 3.0]);
        let view = pad.view().expect("held");
        assert!((300.0 - view.origin[1] - STICK_RADIUS * 1.4).abs() < 1e-2);
        pad.moved(1, [200.0, view.origin[1] + STICK_RADIUS]);
        assert!(
            pad.held().walk[1] < -0.99,
            "one ring's travel back walks backwards"
        );
    }

    #[test]
    fn a_second_finger_on_the_left_looks_and_the_right_never_takes_the_stick() {
        let mut pad = TouchPad::default();
        assert_eq!(pad.down(5, [700.0, 300.0], WIDTH), Claim::Look);
        assert_eq!(
            pad.down(6, [800.0, 300.0], WIDTH),
            Claim::Ignored,
            "the stick lives on the left"
        );
        pad.up(5);
        pad.down(7, [100.0, 300.0], WIDTH);
        assert_eq!(pad.down(8, [120.0, 200.0], WIDTH), Claim::Look);
        pad.release_all();
        assert_eq!(pad, TouchPad::default());
    }
}
