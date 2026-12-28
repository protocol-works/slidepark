//! How bright a room has its baked light.

/// What a room makes of its baked light: some turn it down and up again. A room knows only the light
/// it was built with, so what it writes is a share of `full`, that of today.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Level {
    pub(super) full: f32,
    pub(super) share: f32,
    left: f32,
}

impl Level {
    pub(super) const fn new(full: f32) -> Self {
        Self {
            full,
            share: 1.0,
            left: full,
        }
    }

    /// Reads what is there `now`. Whether the room has written it since [`Self::write`].
    pub(super) fn read(&mut self, now: f32) -> bool {
        let fresh = now.to_bits() != self.left.to_bits();
        if fresh {
            self.share = now / self.full.max(1e-6);
            self.left = now;
        }
        fresh
    }

    /// What to put there for a light as strong as `full` with this `share` of it. For the light of
    /// 1936 it is the number next to it, which no room writes itself: a room that goes back to all
    /// of its light would write just what is there, and seem to have written nothing.
    pub(super) fn write(&mut self, full: f32, share: f32, film: bool) -> f32 {
        let level = full * share;
        self.left = if film { level.next_up() } else { level };
        self.left
    }
}
