//! The rope of the trolley pole: the first tug already brings the pole down a little, with what it has caught, and it
//! springs back. The second brings it down for good, and so does holding on.

/// How many tugs it takes.
const TUGS: u8 = 2;
/// How fast a tug sets it off, how far down somebody gets it who holds on, and the spring that has it back: how
/// stiff it is and how soon it is still.
const JERK: f32 = 2.5;
const HELD: f32 = 0.26;
const SPRING: (f32, f32) = (70.0, 5.5);

/// How the rope gives.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tug {
    /// How often it was pulled at.
    count: u8,
    /// Whether a hand is on it.
    held: bool,
    /// How much of the way down the pole is, and how fast it goes.
    at: f32,
    speed: f32,
}

impl Tug {
    /// How much of the way down the pole is pulled now.
    pub fn gives(self) -> f32 {
        self.at.clamp(-0.03, 0.5)
    }

    /// Whether that is enough for it to come down.
    pub fn done(self) -> bool {
        self.count >= TUGS
    }

    /// Moves on, with a hand on the rope or not. Returns whether it has just been pulled at.
    pub fn step(&mut self, dt: f32, held: bool) -> bool {
        let tugs = held && !self.held;
        self.held = held;
        if tugs {
            self.count = self.count.saturating_add(1);
            self.speed += JERK;
        }
        let to = if held { HELD } else { 0.0 };
        self.speed += ((to - self.at) * SPRING.0 - self.speed * SPRING.1) * dt;
        self.at += self.speed * dt;
        tugs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// One tap is seen at once and dies down, the second is enough, and so is none without a hand.
    #[test]
    fn the_rope_gives_at_the_first_touch() {
        let mut tug = Tug::default();
        assert!(tug.step(DT, true));
        let mut most = 0.0_f32;
        for _ in 0..12 {
            assert!(!tug.step(DT, false));
            most = most.max(tug.gives());
        }
        assert!((0.12..0.4).contains(&most), "{most}");
        for _ in 0..180 {
            tug.step(DT, false);
        }
        assert!(tug.gives().abs() < 0.005 && !tug.done());
        assert!(tug.step(DT, true) && tug.done());
    }
}
