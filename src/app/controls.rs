//! Keyboard and mouse state between Rune's events and the game's fixed ticks.
//!
//! Rune delivers keys as they happen; the game wants one [`Input`] per tick. [`Controls`]
//! remembers what is held and collects the edges and mouse motion that arrived since the last
//! tick. A game controller adds held levels (sticks, held buttons) through [`Controls::set_pad`],
//! the touchscreen's stick and Use button through [`Controls::set_touch`], and both add edges
//! through the same calls the keyboard and mouse use. It knows nothing about Rune
//! beyond the key names, so it is tested directly.

use rune::{Key, KeyEvent, PhysicalKeyCode};

use crate::app::stick::Look;
use crate::input::Input;

/// Radians of turn per point of raw mouse motion.
pub const MOUSE_SENSITIVITY: f32 = 0.0022;
/// Radians of turn per point a finger drags across the screen: a swipe across a phone held
/// sideways (about 800 points) turns the player about half way round.
pub const TOUCH_SENSITIVITY: f32 = 0.0042;

/// A key the game listens to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameKey {
    /// W or the up arrow.
    Forward,
    /// S or the down arrow.
    Back,
    /// A or the left arrow.
    Left,
    /// D or the right arrow.
    Right,
    /// Space.
    Jump,
    /// E.
    Interact,
    /// F.
    Flashlight,
    /// V: the then-and-now goggles.
    Goggles,
    /// Q.
    Drop,
    /// Enter.
    Start,
    /// F5: a new game, from the title.
    Restart,
}

impl GameKey {
    /// The game key at a physical position on the keyboard, whatever the layout types there.
    pub fn from_physical(code: PhysicalKeyCode) -> Option<Self> {
        Some(match code {
            PhysicalKeyCode::KeyW | PhysicalKeyCode::ArrowUp => Self::Forward,
            PhysicalKeyCode::KeyS | PhysicalKeyCode::ArrowDown => Self::Back,
            PhysicalKeyCode::KeyA | PhysicalKeyCode::ArrowLeft => Self::Left,
            PhysicalKeyCode::KeyD | PhysicalKeyCode::ArrowRight => Self::Right,
            PhysicalKeyCode::Space => Self::Jump,
            PhysicalKeyCode::KeyE => Self::Interact,
            PhysicalKeyCode::KeyF => Self::Flashlight,
            PhysicalKeyCode::KeyV => Self::Goggles,
            PhysicalKeyCode::KeyQ => Self::Drop,
            PhysicalKeyCode::Enter | PhysicalKeyCode::NumpadEnter => Self::Start,
            PhysicalKeyCode::F5 => Self::Restart,
            _ => return None,
        })
    }

    /// The game key a logical key event names, for hosts that report no physical position
    /// (scripted and headless input).
    pub fn from_logical(event: &KeyEvent) -> Option<Self> {
        Some(match &event.key {
            Key::Up => Self::Forward,
            Key::Down => Self::Back,
            Key::Left => Self::Left,
            Key::Right => Self::Right,
            Key::Enter => Self::Start,
            Key::Function(5) => Self::Restart,
            Key::Text(text) => match text.as_str() {
                "w" | "W" => Self::Forward,
                "s" | "S" => Self::Back,
                "a" | "A" => Self::Left,
                "d" | "D" => Self::Right,
                " " => Self::Jump,
                "e" | "E" => Self::Interact,
                "f" | "F" => Self::Flashlight,
                "v" | "V" => Self::Goggles,
                "q" | "Q" => Self::Drop,
                _ => return None,
            },
            _ => return None,
        })
    }
}

/// What a game controller (or the touchscreen's stick and Use button) holds, as last read.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadHeld {
    /// Movement `[strafe, forward]`, each `-1..=1`, already past the walk dead zone.
    pub walk: [f32; 2],
    /// The raw look stick, `+x` right and `+y` up; shaped per tick by [`Look`].
    pub look: [f32; 2],
    /// Sprint is held (or latched by a click of the walk stick).
    pub sprint: bool,
    /// The use button is held.
    pub interact: bool,
}

/// What is held, and what happened since the last tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Controls {
    forward: bool,
    back: bool,
    left: bool,
    right: bool,
    sprint: bool,
    /// E is down.
    interact_key: bool,
    /// V is down.
    goggles_key: bool,
    /// The left mouse button is down.
    interact_button: bool,
    /// The game controller's held state.
    pad: PadHeld,
    /// The touchscreen's held state: its stick and the Use button.
    touch: PadHeld,
    /// The look stick's response between ticks.
    look: Look,
    /// The reticle is on something usable: the look stick slows down.
    on_target: bool,
    /// Edges and mouse motion gathered since the last tick.
    pending: Input,
}

impl Controls {
    /// A key went down (`down`) or up. An auto-repeat of a held key is not a new press.
    pub fn key(&mut self, key: GameKey, down: bool, repeat: bool) {
        let pressed = down && !repeat;
        match key {
            GameKey::Forward => self.forward = down,
            GameKey::Back => self.back = down,
            GameKey::Left => self.left = down,
            GameKey::Right => self.right = down,
            GameKey::Jump => self.pending.jump |= pressed,
            GameKey::Interact => {
                self.interact_key = down;
                self.pending.interact |= pressed;
            }
            GameKey::Flashlight => self.pending.flashlight |= pressed,
            GameKey::Goggles => {
                self.goggles_key = down;
                self.pending.goggles |= pressed;
            }
            GameKey::Drop => self.pending.drop |= pressed,
            GameKey::Start => self.pending.start |= pressed,
            GameKey::Restart => self.pending.restart |= pressed,
        }
    }

    /// Shift is held or not.
    pub fn set_sprint(&mut self, held: bool) {
        self.sprint = held;
    }

    /// The mouse moved by `(dx, dy)` points while captured; right and down are positive.
    pub fn look(&mut self, dx: f32, dy: f32) {
        self.look_scaled(dx, dy, 1.0, false);
    }

    /// Mouse look scaled by user `sensitivity` multiplier and optional `invert_y`.
    pub fn look_scaled(&mut self, dx: f32, dy: f32, sensitivity: f32, invert_y: bool) {
        let scale = MOUSE_SENSITIVITY * sensitivity.clamp(0.1, 4.0);
        let y_sign = if invert_y { -1.0 } else { 1.0 };
        self.pending.look_yaw -= dx * scale;
        self.pending.look_pitch -= dy * scale * y_sign;
    }

    /// The left mouse button went down or up while the mouse was captured: it is a second E.
    pub fn primary_button(&mut self, down: bool) {
        self.interact_button = down;
        self.pending.interact |= down;
    }

    /// The right mouse button went down while the mouse was captured: throw.
    pub fn secondary_button(&mut self) {
        self.pending.throw = true;
    }

    /// The game controller's held state, read once per frame.
    pub fn set_pad(&mut self, held: PadHeld) {
        self.pad = held;
    }

    /// The touchscreen's held state, set whenever a finger on the stick or the Use button moves.
    pub fn set_touch(&mut self, held: PadHeld) {
        self.touch = held;
    }

    /// A finger dragged `(dx, dy)` points across the look side of the screen; right and down
    /// are positive.
    pub fn touch_look(&mut self, dx: f32, dy: f32) {
        self.pending.look_yaw -= dx * TOUCH_SENSITIVITY;
        self.pending.look_pitch -= dy * TOUCH_SENSITIVITY;
    }

    /// The game controller's use button, or the on-screen Use button, went down: an E press.
    pub fn pad_interact(&mut self) {
        self.pending.interact = true;
    }

    /// Whether the reticle is on something usable, for the look stick's aim assist.
    pub fn set_on_target(&mut self, on_target: bool) {
        self.on_target = on_target;
    }

    /// Enter was pressed, or the window was clicked, at the title.
    pub fn start(&mut self) {
        self.pending.start = true;
    }

    /// Lets go of everything: the window lost focus or the game was paused.
    pub fn release_all(&mut self) {
        *self = Self::default();
    }

    /// The input for the next tick of `dt` seconds. Edges and mouse motion are handed out once;
    /// the look stick turns by its rate times `dt`.
    pub fn tick(&mut self, dt: f32) -> Input {
        let axis = |plus: bool, minus: bool| f32::from(u8::from(plus)) - f32::from(u8::from(minus));
        let [stick_yaw, stick_pitch] = self.look.step(self.pad.look, self.on_target, dt);
        let (pad, touch) = (self.pad, self.touch);
        let input = Input {
            forward: (axis(self.forward, self.back) + pad.walk[1] + touch.walk[1]).clamp(-1.0, 1.0),
            strafe: (axis(self.right, self.left) + pad.walk[0] + touch.walk[0]).clamp(-1.0, 1.0),
            look_yaw: self.pending.look_yaw + stick_yaw,
            look_pitch: self.pending.look_pitch + stick_pitch,
            sprint: self.sprint || pad.sprint || touch.sprint,
            interact_held: self.interact_key
                || self.interact_button
                || pad.interact
                || touch.interact,
            goggles_held: self.goggles_key,
            ..self.pending
        };
        self.pending = Input::default();
        input
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 120.0;

    #[test]
    fn held_keys_are_levels_and_presses_are_single_edges() {
        let mut controls = Controls::default();
        controls.key(GameKey::Forward, true, false);
        controls.key(GameKey::Left, true, false);
        controls.key(GameKey::Interact, true, false);
        controls.key(GameKey::Interact, true, true); // auto-repeat
        controls.set_sprint(true);
        let first = controls.tick(DT);
        assert_eq!((first.forward, first.strafe), (1.0, -1.0));
        assert!(first.sprint && first.interact && first.interact_held);
        let second = controls.tick(DT);
        assert_eq!(second.forward, 1.0, "W is still held");
        assert!(!second.interact, "E was one press");
        assert!(second.interact_held, "but it is still down");
        controls.key(GameKey::Interact, false, false);
        controls.primary_button(true);
        let third = controls.tick(DT);
        assert!(
            third.interact && third.interact_held,
            "a click is a second E"
        );
        controls.primary_button(false);
        controls.secondary_button();
        let fourth = controls.tick(DT);
        assert!(!fourth.interact_held && fourth.throw);
        controls.key(GameKey::Forward, false, false);
        controls.key(GameKey::Back, true, false);
        assert_eq!(controls.tick(DT).forward, -1.0);
    }

    #[test]
    fn a_repeat_without_a_press_is_not_an_edge() {
        let mut controls = Controls::default();
        controls.key(GameKey::Jump, true, true);
        assert!(!controls.tick(DT).jump);
    }

    #[test]
    fn mouse_motion_accumulates_until_the_tick_and_turns_the_right_way() {
        let mut controls = Controls::default();
        controls.look(10.0, 0.0);
        controls.look(10.0, -5.0);
        let input = controls.tick(DT);
        assert!(
            (input.look_yaw + 20.0 * MOUSE_SENSITIVITY).abs() < 1e-6,
            "right turns right"
        );
        assert!(input.look_pitch > 0.0, "up looks up");
        assert_eq!(controls.tick(DT).look_yaw, 0.0);
    }

    #[test]
    fn losing_focus_lets_go_of_everything() {
        let mut controls = Controls::default();
        controls.key(GameKey::Forward, true, false);
        controls.key(GameKey::Start, true, false);
        controls.release_all();
        assert_eq!(controls.tick(DT), Input::default());
    }

    #[test]
    fn the_pad_walks_turns_and_holds_alongside_the_keys() {
        let mut controls = Controls::default();
        controls.set_pad(PadHeld {
            walk: [0.0, 0.5],
            look: [0.8, 0.0],
            sprint: true,
            interact: true,
        });
        controls.key(GameKey::Forward, true, false);
        let input = controls.tick(DT);
        assert_eq!(
            input.forward, 1.0,
            "W and the stick together stay within one"
        );
        assert!(input.look_yaw < 0.0 && input.sprint && input.interact_held);
        assert!(!input.interact, "holding is not pressing");
        controls.pad_interact();
        assert!(controls.tick(DT).interact);
        // On a target the same stick turns slower.
        let free = controls.tick(DT).look_yaw;
        controls.set_on_target(true);
        for _ in 0..60 {
            controls.tick(DT);
        }
        assert!(controls.tick(DT).look_yaw.abs() < free.abs() * 0.6);
        controls.release_all();
        assert_eq!(
            controls.tick(DT),
            Input::default(),
            "letting go lets go of the pad too"
        );
    }

    #[test]
    fn the_touch_stick_walks_and_a_drag_turns_alongside_the_pad() {
        let mut controls = Controls::default();
        controls.set_touch(PadHeld {
            walk: [0.5, 0.25],
            sprint: true,
            interact: true,
            ..PadHeld::default()
        });
        controls.set_pad(PadHeld {
            walk: [0.0, 0.5],
            ..PadHeld::default()
        });
        controls.touch_look(100.0, -20.0);
        let input = controls.tick(DT);
        assert_eq!((input.strafe, input.forward), (0.5, 0.75));
        assert!(input.sprint && input.interact_held && !input.interact);
        assert!((input.look_yaw + 100.0 * TOUCH_SENSITIVITY).abs() < 1e-6);
        assert!(input.look_pitch > 0.0, "dragging up looks up");
        assert_eq!(controls.tick(DT).look_yaw, 0.0, "a drag is handed out once");
        controls.release_all();
        assert_eq!(controls.tick(DT), Input::default());
    }

    #[test]
    fn keys_map_by_position_and_by_name() {
        assert_eq!(
            GameKey::from_physical(PhysicalKeyCode::KeyW),
            Some(GameKey::Forward)
        );
        assert_eq!(
            GameKey::from_physical(PhysicalKeyCode::KeyQ),
            Some(GameKey::Drop)
        );
        assert_eq!(GameKey::from_physical(PhysicalKeyCode::KeyZ), None);
        let typed = |text: &str| KeyEvent::from(Key::Text(text.into()));
        assert_eq!(GameKey::from_logical(&typed("E")), Some(GameKey::Interact));
        assert_eq!(GameKey::from_logical(&typed(" ")), Some(GameKey::Jump));
        assert_eq!(
            GameKey::from_logical(&KeyEvent::from(Key::Enter)),
            Some(GameKey::Start)
        );
    }
}
