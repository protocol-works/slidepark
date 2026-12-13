//! Keyboard and mouse state between Rune's events and the game's fixed ticks.
//!
//! Rune delivers keys as they happen; the game wants one [`Input`] per tick. [`Controls`]
//! remembers what is held and collects the edges and mouse motion that arrived since the last
//! tick. It knows nothing about Rune beyond the key names, so it is tested directly.

use rune::{Key, KeyEvent, PhysicalKeyCode};

use crate::input::Input;

/// Radians of turn per point of raw mouse motion.
pub const MOUSE_SENSITIVITY: f32 = 0.0022;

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
                "q" | "Q" => Self::Drop,
                _ => return None,
            },
            _ => return None,
        })
    }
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
    /// The left mouse button is down.
    interact_button: bool,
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
        self.pending.look_yaw -= dx * MOUSE_SENSITIVITY;
        self.pending.look_pitch -= dy * MOUSE_SENSITIVITY;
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

    /// Enter was pressed, or the window was clicked, at the title.
    pub fn start(&mut self) {
        self.pending.start = true;
    }

    /// Lets go of everything: the window lost focus or the game was paused.
    pub fn release_all(&mut self) {
        *self = Self::default();
    }

    /// The input for the next tick. Edges and mouse motion are handed out once.
    pub fn tick(&mut self) -> Input {
        let axis = |plus: bool, minus: bool| f32::from(u8::from(plus)) - f32::from(u8::from(minus));
        let input = Input {
            forward: axis(self.forward, self.back),
            strafe: axis(self.right, self.left),
            sprint: self.sprint,
            interact_held: self.interact_key || self.interact_button,
            ..self.pending
        };
        self.pending = Input::default();
        input
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_keys_are_levels_and_presses_are_single_edges() {
        let mut controls = Controls::default();
        controls.key(GameKey::Forward, true, false);
        controls.key(GameKey::Left, true, false);
        controls.key(GameKey::Interact, true, false);
        controls.key(GameKey::Interact, true, true); // auto-repeat
        controls.set_sprint(true);
        let first = controls.tick();
        assert_eq!((first.forward, first.strafe), (1.0, -1.0));
        assert!(first.sprint && first.interact && first.interact_held);
        let second = controls.tick();
        assert_eq!(second.forward, 1.0, "W is still held");
        assert!(!second.interact, "E was one press");
        assert!(second.interact_held, "but it is still down");
        controls.key(GameKey::Interact, false, false);
        controls.primary_button(true);
        let third = controls.tick();
        assert!(
            third.interact && third.interact_held,
            "a click is a second E"
        );
        controls.primary_button(false);
        controls.secondary_button();
        let fourth = controls.tick();
        assert!(!fourth.interact_held && fourth.throw);
        controls.key(GameKey::Forward, false, false);
        controls.key(GameKey::Back, true, false);
        assert_eq!(controls.tick().forward, -1.0);
    }

    #[test]
    fn a_repeat_without_a_press_is_not_an_edge() {
        let mut controls = Controls::default();
        controls.key(GameKey::Jump, true, true);
        assert!(!controls.tick().jump);
    }

    #[test]
    fn mouse_motion_accumulates_until_the_tick_and_turns_the_right_way() {
        let mut controls = Controls::default();
        controls.look(10.0, 0.0);
        controls.look(10.0, -5.0);
        let input = controls.tick();
        assert!(
            (input.look_yaw + 20.0 * MOUSE_SENSITIVITY).abs() < 1e-6,
            "right turns right"
        );
        assert!(input.look_pitch > 0.0, "up looks up");
        assert_eq!(controls.tick().look_yaw, 0.0);
    }

    #[test]
    fn losing_focus_lets_go_of_everything() {
        let mut controls = Controls::default();
        controls.key(GameKey::Forward, true, false);
        controls.key(GameKey::Start, true, false);
        controls.release_all();
        assert_eq!(controls.tick(), Input::default());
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
