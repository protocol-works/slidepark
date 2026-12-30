//! One tick of player input, produced by the keyboard and mouse or by a script.

/// Everything the game reads from the player for one simulation tick.
///
/// Held controls are levels; `jump`, `interact`, `drop`, `throw`, `start`, `flashlight` and
/// `goggles` are edges that are true for the single tick in which the key went down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// Forward (`1`) or backward (`-1`) movement.
    pub forward: f32,
    /// Strafe right (`1`) or left (`-1`).
    pub strafe: f32,
    /// Heading change this tick in radians; positive turns left.
    pub look_yaw: f32,
    /// Pitch change this tick in radians; positive looks up.
    pub look_pitch: f32,
    /// Sprint is held.
    pub sprint: bool,
    /// Jump was pressed this tick.
    pub jump: bool,
    /// Interact (E) was pressed this tick.
    pub interact: bool,
    /// The flashlight key (F) was pressed this tick.
    pub flashlight: bool,
    /// Interact (E or the left mouse button) is held down.
    pub interact_held: bool,
    /// Drop (Q) was pressed this tick: the carried thing is put down.
    pub drop: bool,
    /// Throw (the right mouse button) was pressed this tick: the carried thing is thrown.
    pub throw: bool,
    /// The goggles key (V) was pressed this tick.
    pub goggles: bool,
    /// The goggles key (V) is held down.
    pub goggles_held: bool,
    /// Start (Enter, or a click) was pressed this tick: leaves the title.
    pub start: bool,
    /// Restart (F5) was pressed this tick: a new game, from the title.
    pub restart: bool,
}
