//! The game controller: read with `gilrs` once per frame in the window, and turned into the
//! same [`Controls`](crate::app::controls::Controls) the keyboard and mouse feed.
//!
//! Standard (Xbox) layout: left stick walks (click it, or hold LT, to run), right stick looks,
//! A uses, B puts down, RT throws, X is the torch, Y jumps, Start pauses, View shows the render
//! statistics, D-pad up and down toggle the puzzle hints and the sound. On the pause panel the
//! D-pad moves between Quit and Resume, A presses the focused one, B or Start resumes. At the
//! title A or Start starts.
//!
//! Only the window opens a device ([`Pad::open`]); headless runs and tests never do. With no
//! controller, or no backend on this platform, nothing happens. A controller plugged in later
//! is picked up, and the one used last drives the game.

use gilrs::{Axis, Button, Event, EventType, GamepadId, Gilrs, GilrsBuilder};
use rune::Tx;

use crate::app::controls::{GameKey, PadHeld};
use crate::app::shell::Shell;
use crate::app::stick;
use crate::hud::model::Device;
use crate::hud::overlay::{QUALITY_CHOICES, QUALITY_KEYS, TEMPORAL_KEYS, TEMPORAL_TOGGLES};

/// The buttons the game reads, as bits of [`PadState::buttons`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum PadButton {
    /// A (south): use, pick up, fit, ride; held for the valve.
    A = 1 << 0,
    /// B (east): put down; resumes from the pause panel.
    B = 1 << 1,
    /// X (west): the torch.
    X = 1 << 2,
    /// Y (north): jump.
    Y = 1 << 3,
    /// Start (menu): pause, and start at the title.
    Start = 1 << 4,
    /// View (back): the render statistics.
    View = 1 << 5,
    /// The left stick pressed in: run until the stick is let go.
    LeftStick = 1 << 6,
    /// The left trigger: run while held.
    LeftTrigger = 1 << 7,
    /// The right trigger: throw.
    RightTrigger = 1 << 8,
    /// D-pad up: puzzle hints.
    Up = 1 << 9,
    /// D-pad down: sound.
    Down = 1 << 10,
    /// D-pad left.
    Left = 1 << 11,
    /// D-pad right.
    Right = 1 << 12,
    /// The right bumper: the then-and-now goggles.
    RightBumper = 1 << 13,
}

/// How each [`PadButton`] is named by `gilrs`.
const BUTTONS: [(Button, PadButton); 14] = [
    (Button::South, PadButton::A),
    (Button::East, PadButton::B),
    (Button::West, PadButton::X),
    (Button::North, PadButton::Y),
    (Button::Start, PadButton::Start),
    (Button::Select, PadButton::View),
    (Button::LeftThumb, PadButton::LeftStick),
    (Button::LeftTrigger2, PadButton::LeftTrigger),
    (Button::RightTrigger2, PadButton::RightTrigger),
    (Button::RightTrigger, PadButton::RightBumper),
    (Button::DPadUp, PadButton::Up),
    (Button::DPadDown, PadButton::Down),
    (Button::DPadLeft, PadButton::Left),
    (Button::DPadRight, PadButton::Right),
];

/// One reading of a controller: raw sticks and the buttons held.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadState {
    /// Left stick, `+x` right and `+y` up, `-1..=1`.
    pub left: [f32; 2],
    /// Right stick, same convention.
    pub right: [f32; 2],
    /// Held buttons, a bit per [`PadButton`].
    pub buttons: u16,
}

impl PadState {
    /// Whether `button` is held.
    pub fn held(&self, button: PadButton) -> bool {
        self.buttons & button as u16 != 0
    }

    /// Whether `button` went down since `before`.
    pub fn pressed(&self, before: &Self, button: PadButton) -> bool {
        self.held(button) && !before.held(button)
    }

    /// Whether the player used the controller since `before`: a button went down or a stick
    /// is pushed past its dead zone.
    pub fn used_since(&self, before: &Self) -> bool {
        let pushed = |s: [f32; 2], dead: f32| s[0].hypot(s[1]) > dead;
        self.buttons & !before.buttons != 0
            || pushed(self.left, stick::WALK_DEAD_ZONE)
            || pushed(self.right, stick::LOOK_DEAD_ZONE)
    }
}

/// A `gilrs` context: the controllers connected now and later.
pub struct Pad {
    gilrs: Gilrs,
    /// The controller that drives the game: the one that last sent anything.
    active: Option<GamepadId>,
}

impl Pad {
    /// Starts listening for controllers, or `None` when this platform has no backend (silently)
    /// or it fails to start (with a note on stderr).
    pub fn open() -> Option<Self> {
        match GilrsBuilder::new().with_force_feedback(false).build() {
            Ok(gilrs) => Some(Self {
                gilrs,
                active: None,
            }),
            Err(gilrs::Error::NotImplemented(_)) => None,
            Err(e) => {
                eprintln!("no game controller support: {e}");
                None
            }
        }
    }

    /// Drains the controller events that arrived since the last call and writes the active
    /// controller's state into `out` (all released when there is none). Never blocks.
    pub fn read(&mut self, out: &mut PadState) {
        while let Some(Event { id, event, .. }) = self.gilrs.next_event() {
            match event {
                EventType::Disconnected if self.active == Some(id) => self.active = None,
                EventType::Disconnected | EventType::Dropped => {}
                _ => self.active = Some(id),
            }
        }
        if self.active.is_none() {
            self.active = self.gilrs.gamepads().next().map(|(id, _)| id);
        }
        let Some(pad) = self.active.and_then(|id| self.gilrs.connected_gamepad(id)) else {
            *out = PadState::default();
            return;
        };
        out.left = [pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY)];
        out.right = [pad.value(Axis::RightStickX), pad.value(Axis::RightStickY)];
        out.buttons = BUTTONS
            .iter()
            .filter(|(button, _)| pad.is_pressed(*button))
            .fold(0, |bits, (_, ours)| bits | *ours as u16);
    }
}

/// The controller as the shell keeps it between frames.
#[derive(Default)]
pub struct PadLink {
    /// The device, in the window only.
    pub device: Option<Pad>,
    /// This frame's reading. Tests write it directly.
    pub now: PadState,
    /// Last frame's, to find presses.
    before: PadState,
    /// A click of the walk stick runs until the stick is let go.
    sprint_latch: bool,
}

/// A D-pad step on the pause panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Left,
    Right,
    Up,
    Down,
}

/// The pause panel's lower row of buttons: Quit (not in the browser) and Resume.
const PAUSE_BUTTONS: &[&str] = if cfg!(target_arch = "wasm32") {
    &["pause-resume"]
} else {
    &["pause-quit", "pause-resume"]
};

/// Where a D-pad `step` moves the pause panel's focus from `focused`: left and right along a
/// row, up and down between the rows: the quality buttons, the temporal switches and the lower
/// `buttons`. Going down lands on the button below a row's left part, going up on the one
/// above its right part. Nothing focused starts on Resume, the last of `buttons`.
fn pause_focus(focused: Option<&str>, step: Step, buttons: &[&'static str]) -> &'static str {
    let rows: [&[&'static str]; 3] = [&QUALITY_KEYS, &TEMPORAL_KEYS, buttons];
    let Some((r, i)) = rows.iter().enumerate().find_map(|(r, row)| {
        row.iter()
            .position(|key| Some(*key) == focused)
            .map(|i| (r, i))
    }) else {
        return buttons[buttons.len() - 1];
    };
    let row = rows[r];
    match step {
        Step::Left => row[i.saturating_sub(1)],
        Step::Right => row[(i + 1).min(row.len() - 1)],
        Step::Down => match rows.get(r + 1) {
            Some(below) => below[(i * below.len() / row.len()).min(below.len() - 1)],
            None => row[i],
        },
        Step::Up => {
            if r == 0 {
                return row[i];
            }
            let above = rows[r - 1];
            above[((i + 1) * above.len() / row.len()).clamp(1, above.len()) - 1]
        }
    }
}

/// Reads the controller, if there is one, and applies it: held state to the controls, presses
/// to the game, the shell and the pause panel. Call once per frame, before the game steps.
pub fn poll(s: &mut Shell, tx: &mut Tx) {
    if let Some(device) = &mut s.pad.device {
        device.read(&mut s.pad.now);
    }
    let (now, before) = (s.pad.now, s.pad.before);
    s.pad.before = now;
    if !s.focused {
        s.controls.set_pad(PadHeld::default());
        return;
    }
    if now.used_since(&before) {
        s.overlays.device = Device::Pad;
    }
    let pressed = |button| now.pressed(&before, button);

    if pressed(PadButton::View) {
        s.toggle_stats();
    }
    if s.overlays.paused {
        s.controls.set_pad(PadHeld::default());
        s.pad.sprint_latch = false;
        if pressed(PadButton::Start) || pressed(PadButton::B) {
            s.resume();
        } else if let Some(step) = [
            (PadButton::Left, Step::Left),
            (PadButton::Right, Step::Right),
            (PadButton::Up, Step::Up),
            (PadButton::Down, Step::Down),
        ]
        .into_iter()
        .find_map(|(button, step)| pressed(button).then_some(step))
        {
            let next = pause_focus(tx.focused(), step, PAUSE_BUTTONS);
            tx.focus(next, true);
        } else if pressed(PadButton::A) {
            let focused = tx.focused();
            let quality = QUALITY_KEYS.iter().position(|key| Some(*key) == focused);
            let temporal = TEMPORAL_KEYS.iter().position(|key| Some(*key) == focused);
            if let Some(i) = quality {
                s.choose_quality(QUALITY_CHOICES[i]);
            } else if let Some(i) = temporal {
                s.set_temporal(TEMPORAL_TOGGLES[i](s.temporal()));
            } else if focused == Some("pause-quit") {
                tx.quit();
            } else {
                s.resume();
            }
        }
        return;
    }
    if !s.in_control() {
        // The title reads only Start.
        s.controls.set_pad(PadHeld::default());
        if pressed(PadButton::A) || pressed(PadButton::Start) {
            s.controls.start();
        }
        return;
    }
    if pressed(PadButton::Start) {
        s.toggle_pause();
        return;
    }

    let walk = stick::walk(now.left);
    if pressed(PadButton::LeftStick) {
        s.pad.sprint_latch = true;
    }
    if walk[0].hypot(walk[1]) < stick::SPRINT_RELEASE {
        s.pad.sprint_latch = false;
    }
    s.controls.set_pad(PadHeld {
        walk,
        look: now.right,
        sprint: s.pad.sprint_latch || now.held(PadButton::LeftTrigger),
        interact: now.held(PadButton::A),
    });
    if pressed(PadButton::A) {
        s.controls.pad_interact();
    }
    if pressed(PadButton::RightTrigger) {
        s.controls.secondary_button();
    }
    for (button, key) in [
        (PadButton::B, GameKey::Drop),
        (PadButton::X, GameKey::Flashlight),
        (PadButton::Y, GameKey::Jump),
        (PadButton::RightBumper, GameKey::Goggles),
    ] {
        if pressed(button) {
            s.controls.key(key, true, false);
        }
    }
    if before.held(PadButton::RightBumper) && !now.held(PadButton::RightBumper) {
        s.controls.key(GameKey::Goggles, false, false);
    }
    if pressed(PadButton::Up) {
        s.overlays.hints = !s.overlays.hints;
    }
    if pressed(PadButton::Down) {
        s.toggle_mute();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_d_pad_walks_the_pause_panel_by_rows() {
        let buttons = &["pause-quit", "pause-resume"];
        let walk = |from: Option<&str>, step| pause_focus(from, step, buttons);
        assert_eq!(walk(None, Step::Up), "pause-resume");
        assert_eq!(walk(Some("pause-resume"), Step::Left), "pause-quit");
        assert_eq!(walk(Some("pause-quit"), Step::Left), "pause-quit");
        assert_eq!(walk(Some("pause-resume"), Step::Down), "pause-resume");
        // Up from the lower buttons to the temporal switches, and on to the presets.
        assert_eq!(walk(Some("pause-resume"), Step::Up), "quality-upscaling");
        assert_eq!(walk(Some("pause-quit"), Step::Up), "quality-taa");
        assert_eq!(walk(Some("quality-upscaling"), Step::Up), "quality-auto");
        assert_eq!(walk(Some("quality-taa"), Step::Up), "quality-balanced");
        assert_eq!(walk(Some("quality-auto"), Step::Up), "quality-auto");
        assert_eq!(walk(Some("quality-auto"), Step::Right), "quality-auto");
        assert_eq!(walk(Some("quality-balanced"), Step::Left), "quality-low");
        assert_eq!(walk(Some("quality-taa"), Step::Right), "quality-upscaling");
        assert_eq!(
            walk(Some("quality-upscaling"), Step::Right),
            "quality-upscaling"
        );
        // Down from the presets to the switches, and on to the lower buttons.
        assert_eq!(walk(Some("quality-low"), Step::Down), "quality-taa");
        assert_eq!(walk(Some("quality-balanced"), Step::Down), "quality-taa");
        assert_eq!(walk(Some("quality-high"), Step::Down), "quality-upscaling");
        assert_eq!(walk(Some("quality-taa"), Step::Down), "pause-quit");
        assert_eq!(walk(Some("quality-upscaling"), Step::Down), "pause-resume");
        // The browser's panel has no Quit.
        let web = &["pause-resume"];
        assert_eq!(
            pause_focus(Some("quality-taa"), Step::Down, web),
            "pause-resume"
        );
        assert_eq!(
            pause_focus(Some("pause-resume"), Step::Up, web),
            "quality-upscaling"
        );
    }

    #[test]
    fn presses_are_edges_and_use_needs_a_press_or_a_push() {
        let idle = PadState::default();
        let a = PadState {
            buttons: PadButton::A as u16,
            ..idle
        };
        assert!(a.pressed(&idle, PadButton::A) && !a.pressed(&a, PadButton::A));
        assert!(
            a.used_since(&idle) && !a.used_since(&a),
            "holding is not new use"
        );
        let drift = PadState {
            right: [0.1, 0.05],
            left: [0.0, -0.12],
            ..idle
        };
        assert!(
            !drift.used_since(&idle),
            "stick drift inside the dead zone is not use"
        );
        let look = PadState {
            right: [0.4, 0.0],
            ..idle
        };
        assert!(look.used_since(&look), "a pushed stick is use every frame");
    }
}
