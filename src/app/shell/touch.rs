//! The touchscreen in the shell: fingers on the scene walk and look, fingers on the on-screen
//! buttons press them, and on a phone the game pauses while it is held upright.

use rune::{TouchEvent, TouchPhase, Tx};

use super::Shell;
use crate::app::controls::GameKey;
use crate::app::touch::TouchButton;
use crate::hud::Layout;
use crate::hud::model::Device;

/// What the view learned about the window when it was last built: its size and safe area, and
/// whether its primary pointer is a finger. The shell reads it between builds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    /// Size in points.
    pub size: (f32, f32),
    /// Safe-area insets in points, `[top, right, bottom, left]`.
    pub safe: [f32; 4],
    /// The primary pointer is a finger (a phone or tablet).
    pub touch: bool,
    /// An element holds the pointer lock ([`super::Capture::Element`]; always `false` with
    /// [`super::Capture::PointerMode`]).
    pub locked: bool,
}

impl Screen {
    /// What `cx` says about its window.
    pub fn of<S>(cx: &rune::Cx<S>) -> Self {
        Self {
            size: cx.window_size(),
            safe: cx.safe_area(),
            touch: cx.touch_controls(),
            locked: cx.pointer_locked(),
        }
    }

    /// Where the HUD's canvas sits on this screen.
    pub fn layout(&self) -> Layout {
        Layout::new(self.size, self.safe)
    }
}

/// How far an on-screen button dips while a finger is on it.
const PRESSED_SCALE: f32 = 0.9;

impl Shell {
    /// A finger was used: the HUD switches to touch, and sound opens if it waits for a
    /// gesture. Returns whether the view must be rebuilt.
    fn use_touch(&mut self) -> bool {
        self.wake_sound();
        let switched = self.overlays.device != Device::Touch;
        self.overlays.device = Device::Touch;
        switched
    }

    /// A finger on the scene (its `on_touch`), in the view's points. The left side walks, the
    /// rest looks. Returns whether the view must be rebuilt.
    pub fn touch_scene(&mut self, event: &TouchEvent) -> bool {
        let rebuild = self.use_touch();
        let at = [event.x, event.y];
        match event.phase {
            TouchPhase::Started => {
                self.touch.down(event.id, at, event.w);
            }
            TouchPhase::Moved => {
                let [dx, dy] = self.touch.moved(event.id, at);
                self.controls.touch_look(dx, dy);
            }
            TouchPhase::Ended => {
                let [dx, dy] = self.touch.moved(event.id, at);
                self.controls.touch_look(dx, dy);
                self.touch.up(event.id);
            }
            TouchPhase::Cancelled => self.touch.up(event.id),
        }
        self.sync_touch();
        rebuild
    }

    /// A finger on on-screen `button` went down, moved or lifted. Returns whether the view
    /// must be rebuilt.
    pub fn touch_button(&mut self, button: TouchButton, phase: TouchPhase) -> bool {
        let mut rebuild = self.use_touch();
        let down = phase == TouchPhase::Started;
        let up = matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled);
        if down || up {
            self.live.pressed[button.index()].set(if down { PRESSED_SCALE } else { 1.0 });
        }
        match button {
            TouchButton::Use if down || up => {
                self.use_held = down;
                if down {
                    self.controls.pad_interact();
                }
                self.sync_touch();
            }
            TouchButton::Drop if down => self.controls.key(GameKey::Drop, true, false),
            TouchButton::Throw if down => self.controls.secondary_button(),
            TouchButton::Jump if down => self.controls.key(GameKey::Jump, true, false),
            TouchButton::Torch if down => self.controls.key(GameKey::Flashlight, true, false),
            TouchButton::Goggles if down || up => self.controls.key(GameKey::Goggles, down, false),
            TouchButton::Pause if down && self.in_control() => {
                self.toggle_pause();
                rebuild = true;
            }
            _ => {}
        }
        rebuild
    }

    /// Lets go of every key, button and finger: the game paused or the window lost focus.
    pub fn let_go(&mut self) {
        self.controls.release_all();
        self.touch.release_all();
        self.use_held = false;
        for pressed in &self.live.pressed {
            pressed.set(1.0);
        }
        self.sync_touch();
    }

    /// Hands the stick and the Use button to the controls and moves the drawn stick.
    fn sync_touch(&mut self) {
        let mut held = self.touch.held();
        held.interact = self.use_held;
        self.controls.set_touch(held);
        let live = &self.live;
        match self.touch.view() {
            Some(stick) => {
                // The stick is drawn on the HUD's canvas.
                let scale = self.screen.get().layout().scale;
                let canvas = |p: [f32; 2]| [p[0] / scale, p[1] / scale];
                live.stick_at.set(canvas(stick.origin));
                live.stick_knob.set(canvas(stick.knob));
                live.stick_alpha.set(1.0);
                live.stick_rest.set(0.0);
                live.stick_run.set(if stick.run { 1.0 } else { 0.0 });
            }
            None => {
                live.stick_alpha.set(0.0);
                live.stick_rest.set(1.0);
                live.stick_run.set(0.0);
            }
        }
    }
}

/// Once per frame: a phone held upright pauses the game (the card over it asks for the phone to
/// be turned), and the display stays awake while a touchscreen plays.
pub fn poll(s: &mut Shell, tx: &mut Tx) {
    let touch = s.overlays.device == Device::Touch;
    let portrait = s.screen.get().layout().portrait;
    if touch && portrait && s.staged.is_none() && s.in_control() && !s.overlays.paused {
        s.toggle_pause();
    }
    let awake = touch && s.wants_pointer();
    if awake != s.keep_awake {
        s.keep_awake = awake;
        tx.set_keep_awake(awake);
    }
}
