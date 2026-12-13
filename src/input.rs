//! One tick of player input, produced by the keyboard and mouse or by a script.

/// Everything the game reads from the player for one simulation tick.
///
/// Held controls are levels; `jump`, `interact` and `flashlight` are edges that are true for
/// the single tick in which the key went down.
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
}
