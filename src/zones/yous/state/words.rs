//! What there is to say: one sentence for what there is to do now or why it does not go on, and what the hint key
//! answers, which goes by the first thing that is still missing.

use relic::prelude::*;

use super::turns::Kept;
use super::{LASTS, Time, Worth, Yous};
use crate::zones::yous::bath::LIES;
use crate::zones::yous::plan::{BOWL, CAGE, DOOR, HALF, MOAT, Side, on_plate};

/// Three lines about one state, the plainest last.
type Hints = [&'static str; 3];

/// Seconds it is said that the attempt before was the better one, and who one is now.
const DROPPED: f32 = 6.5;
const WHO: f32 = 3.5;
/// Until when after that it is said how one begins again.
const HINTS: f32 = DROPPED + 6.0;
/// Seconds of their time somebody needs from the cage's opening on, and from the bridge's coming down.
const FROM_CAGE: f32 = 12.0;
const FROM_BRIDGE: f32 = 6.0;
/// Seconds somebody stands before a cage that was open until they are told how to try again.
const STANDS: f32 = 5.0;

/// Who one is, by [`Side`].
const NOW: [&str; 3] = [
    "Pink now. The others do it all again.",
    "Green now. Pink does it all again.",
    "Blue now. The others do it all again.",
];
const AGAIN: [&str; 3] = ["Pink again.", "Green again.", "Blue again."];
/// And that nothing happens as long as they stay in their cabin.
const WAITS: [&str; 3] = [
    "Pink now. It begins when we step out.",
    "Green now. It begins when we step out.",
    "Blue now. It begins when we step out.",
];

/// The attempt before was the better one: because it got more done, or because it ended on the plate. For somebody who
/// has another go at it, and for the next one.
const MORE: [[&str; 3]; 2] = [
    [
        "We did more of it the time before. That one stays. Pink again.",
        "We did more of it the time before. That one stays. Green again.",
        "We did more of it the time before. That one stays. Blue again.",
    ],
    [
        "We did more of it the time before. That one stays. Pink now.",
        "We did more of it the time before. That one stays. Green now.",
        "We did more of it the time before. That one stays. Blue now.",
    ],
];
const ENDED: [[&str; 3]; 2] = [
    [
        "That one ended on the plate. This one did not. The old one stays. Pink again.",
        "That one ended on the plate. This one did not. The old one stays. Green again.",
        "That one ended on the plate. This one did not. The old one stays. Blue again.",
    ],
    [
        "That one ended on the plate. This one did not. The old one stays. Pink now.",
        "That one ended on the plate. This one did not. The old one stays. Green now.",
        "That one ended on the plate. This one did not. The old one stays. Blue now.",
    ],
];

/// Who is not where they should be at the end.
const MISSING: [&str; 3] = [
    "Pink is not on their plate.",
    "Green is not on their plate.",
    "Blue is not on their plate.",
];

/// The hints for what one of the three has to get done, for themselves and for the others.
const WHEEL: [Hints; 2] = [
    [
        "Somebody has to hold that cage open.",
        "Pink has a wheel, and a pipe that goes to the cage.",
        "Hold E at the wheel until the weight is at the top, then stand on the pink plate.",
    ],
    [
        "Somebody has to hold that cage open.",
        "Pink has a wheel, and a pipe that goes to the cage.",
        "Press V until we are pink. Hold E at the wheel until the weight is at the top, then stand on the pink plate.",
    ],
];
const BOWL_LACKS: [Hints; 2] = [
    [
        "The bowl is painted like a ball.",
        "A ball hops on green's wall, by the cabin.",
        "Pick up the ball that hops by our cabin. Take it into the cage while it is open, look at the bowl and \
         press E, then stand on the green plate.",
    ],
    [
        "The bowl is painted like a ball.",
        "A ball hops on green's wall, by the cabin.",
        "Press V until we are green. Take the ball that hops by the cabin into the cage while it is open, look at \
         the bowl and press E, then stand on the green plate.",
    ],
];
/// For green, with a ball in the hand before and after the cage is open, and after the one by the cabin has gone.
const CARRIES: Hints = [
    "Something round, for something hollow.",
    "The bowl is in the cage, and the cage opens when pink turns the wheel.",
    "Hold E at the tap by our cabin until the cage is open. Go in, look at the bowl and press E, then stand on the green \
     plate.",
];
const CARRIES_IN: Hints = [
    "Something round, for something hollow.",
    "The bowl is in the cage, and the cage is open.",
    "Go into the cage, look at the bowl and press E, then stand on the green plate.",
];
const ASTRAY: Hints = [
    "The bowl is painted like a ball.",
    "Our ball is back on its wall when our turn begins again.",
    "Go back into our cabin, and our turn begins again. Then pick up the ball that hops beside it, and take it to the \
     bowl.",
];
const BRIDGE_UP: [Hints; 2] = [
    [
        "The bridge waits for the bowl.",
        "It comes down when green has filled it.",
        "Hold E at the tap by our cabin until the bridge is down, cross it, and stand on the blue plate.",
    ],
    [
        "The bridge waits for the bowl.",
        "It comes down when green has filled it.",
        "Press V until we are blue. Hold E at the tap by the cabin until the bridge is down, cross it, and stand on the \
         blue plate.",
    ],
];
const BRIDGE_DOWN: Hints = [
    "There is a way over the water now.",
    "The blue plate is on the island.",
    "Cross the bridge, and stay on the blue plate until all three lamps burn.",
];

/// The hints for somebody who has got their part done and is not on their plate, for themselves and for the others.
const PLATE: [Hints; 3] = [
    [
        "Our part is done, but our lamp does not burn.",
        "Where we end is where we stay.",
        "Stand on the pink plate beside our cabin, and press V there.",
    ],
    [
        "Our part is done, but our lamp does not burn.",
        "Where we end is where we stay.",
        "Stand on the green plate beside our cabin, and press V there.",
    ],
    BRIDGE_DOWN,
];
const PLATE_OF: [Hints; 3] = [
    [
        "One of us did not go to their plate.",
        "Pink turned the wheel, and stayed somewhere else.",
        "Press V until we are pink. Turn the wheel once more, then stand on the pink plate and press V there.",
    ],
    [
        "One of us did not go to their plate.",
        "Green filled the bowl, and stayed somewhere else.",
        "Press V until we are green. Fill the bowl once more, then stand on the green plate and press V there.",
    ],
    BRIDGE_UP[1],
];
/// All of it has been done, and the last of us only has to wait.
const STAY: Hints = [
    "All three lamps have to burn at the same time.",
    "The others are still on their way to their plates.",
    "Stay on the plate until all three lamps burn.",
];

/// The cage was open and is shut again, opens too late, and the bridge comes too late.
const OVER: Hints = [
    "The cage has been open already.",
    "Every turn of pink's wheel keeps it open for ten seconds or so.",
    "Go back into our cabin: our turn begins again. Go straight to the cage then. If that is not enough, pink has to \
     turn the wheel for longer.",
];
const LATE_CAGE: Hints = [
    "It opens, but not in time for us.",
    "Pink could be sooner at the wheel.",
    "Press V until we are pink. Go straight to the wheel, hold E until the weight is at the top, then stand on the pink \
     plate.",
];
const LATE_BRIDGE: Hints = [
    "It comes down, but not in time for us.",
    "Green could be sooner with the bowl.",
    "Press V until we are green. Take the ball straight to the bowl, then stand on the green plate.",
];

const UP: Hints = [
    "Our time is up, and what we did stays.",
    "Everybody has the same three quarters of a minute.",
    "Wait a moment, or press V: the next one of us steps out.",
];

/// The room is open: for pink and green, for blue, and for whoever is through the drain.
const LEAVES: Hints = [
    "Everybody goes down the drain now.",
    "The water in the middle of our floor goes up to it.",
    "Walk into the water that rises in the middle. It carries us up and through the drain.",
];
const LEAVES_BLUE: Hints = [
    "Everybody goes down the drain now.",
    "It is in the middle of our island.",
    "Walk to the middle of the island and into the drain.",
];
const OUT: Hints = [
    "They are ahead of us already.",
    "The way on is a slide.",
    "Walk to the mouth of the slide, and press E.",
];

/// The first thing that is missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lacks {
    /// What somebody has to move for the next one; for blue it is the way to their plate.
    Deed(Side),
    /// Somebody has done that, but did not end on their plate.
    Plate(Side),
    /// Nothing: everybody only has to get there.
    Nothing,
}

/// Why somebody who is at the cage or at the water does not get on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Barred {
    /// Nobody will open it.
    Never,
    /// It has been open.
    Over,
    /// It will open, but there is not enough time left after that.
    Late,
    /// It will open.
    Later,
}

impl Yous {
    /// One sentence for what there is to do now, or why it does not go on.
    pub(super) fn says(&self) -> &'static str {
        let robes = Side::ALL.iter().filter(|side| self.hangs(**side)).count();
        let own = self.side as usize;
        if self.open() {
            let rises = self.side != Side::Blue && self.time != Time::Out;
            return if rises {
                "After them. The water goes up."
            } else {
                "After them."
            };
        }
        if matches!(self.time, Time::Up { .. }) {
            return "That was our time. It is somebody else's turn.";
        }
        if self.pours() {
            return "Time goes faster for all of us.";
        }
        // Who one is now, always, and at once whether what was done last counts.
        if self.dropped.is_some() && self.since < DROPPED {
            let why = match self.kept {
                Kept::More => MORE,
                Kept::Plate => ENDED,
            };
            return why[usize::from(!self.again)][own];
        }
        if self.hint && self.since < HINTS {
            return "Back into our cabin, and our turn begins again.";
        }
        if self.again && self.since < WHO {
            return AGAIN[own];
        }
        if robes > 0 && self.since < DROPPED {
            return NOW[own];
        }
        if robes > 0 && matches!(self.time, Time::Back { .. } | Time::Waits) {
            return WAITS[own];
        }
        match self.barred() {
            Some((Side::Green, why)) => {
                return match why {
                    Barred::Never => "Shut. The pink pipe goes back to a wheel.",
                    Barred::Over if self.barred > STANDS => {
                        "Back into our cabin, and our turn begins again."
                    }
                    Barred::Over => "It was open. Pink let go of the wheel too soon.",
                    Barred::Late => {
                        "The cage opens too late for us. Pink could be sooner at the wheel."
                    }
                    Barred::Later => {
                        "The cage opens later. The tap by our cabin hurries the others."
                    }
                };
            }
            Some((_, why)) => {
                return match why {
                    Barred::Late => {
                        "The bridge comes too late for us. Green could be sooner with the bowl."
                    }
                    Barred::Later => {
                        "The bridge comes down later. The tap by our cabin hurries the others."
                    }
                    Barred::Never | Barred::Over => "Whoever has the bowl has the bridge.",
                };
            }
            None => {}
        }
        if self.side == Side::Green && !self.bath.loaded() && self.before_bowl() {
            return if self.hand.is_some() {
                "Something round, for something hollow."
            } else if self.bath.untouched(LIES) {
                "An empty bowl, painted for a ball. One hops on the wall by our cabin."
            } else {
                "An empty bowl, painted for a ball."
            };
        }
        if matches!(self.time, Time::Runs { .. }) && self.lit < 3 {
            if on_plate(self.side, self.feet) {
                return self.on_the_plate(robes);
            }
            if self.score.did && robes < 2 {
                return "Whatever we do now, we will have done.";
            }
        }
        match robes {
            0 => "Three plates, and only one of us.",
            1 => "Two of us now. The other one does it all again.",
            _ => "All of us, on our plates, at the same time.",
        }
    }

    /// The same for somebody on their plate: whether it was worth it, and who else is missing.
    fn on_the_plate(&self, robes: usize) -> &'static str {
        let does = self.score.worked || self.worths[self.side as usize] == Some(Worth::All);
        match self.side {
            Side::Pink if !does => return "One lamp. Our wheel has not been turned.",
            Side::Green if !does => return "Our lamp burns. Our bowl is still empty.",
            _ => {}
        }
        let others = || Side::ALL.into_iter().filter(|side| *side != self.side);
        let worth = |side: Side| self.worths[side as usize];
        if let Some(side) = others().find(|side| worth(*side).is_some_and(|worth| !worth.lit())) {
            MISSING[side as usize]
        } else if robes < 2 {
            "We stay here. The goggles are the next of us."
        } else {
            "All of us, on our plates, at the same time."
        }
    }

    /// What the hint key says about the state the room is in.
    pub(super) fn hints(&self) -> Hints {
        match self.time {
            Time::Open { .. } if self.side == Side::Blue => return LEAVES_BLUE,
            Time::Open { .. } => return LEAVES,
            Time::Out => return OUT,
            Time::Up { .. } => return UP,
            Time::Back { .. } | Time::Waits | Time::Runs { .. } => {}
        }
        match self.barred() {
            Some((Side::Green, Barred::Over)) => return OVER,
            Some((Side::Green, Barred::Late)) => return LATE_CAGE,
            Some((_, Barred::Late)) => return LATE_BRIDGE,
            _ => {}
        }
        let lacks = self.lacks();
        let of = |side: Side| usize::from(side != self.side);
        match lacks {
            Lacks::Deed(side @ Side::Pink) => WHEEL[of(side)],
            Lacks::Deed(Side::Green) if self.side == Side::Green && self.hand.is_some() => {
                if self.bath.up >= 0.8 {
                    CARRIES_IN
                } else {
                    CARRIES
                }
            }
            Lacks::Deed(Side::Green) if self.side == Side::Green && !self.bath.untouched(LIES) => {
                ASTRAY
            }
            Lacks::Deed(side @ Side::Green) => BOWL_LACKS[of(side)],
            Lacks::Deed(Side::Blue) if self.side == Side::Blue && self.bath.down >= 1.0 => {
                BRIDGE_DOWN
            }
            Lacks::Deed(side @ Side::Blue) => BRIDGE_UP[of(side)],
            Lacks::Plate(side) if side == self.side => PLATE[side as usize],
            Lacks::Plate(side) => PLATE_OF[side as usize],
            Lacks::Nothing => STAY,
        }
    }

    /// What is missing first: what the player has begun, then what each of the three has to get done, in their order.
    /// The way of the blue one comes last, after the plates of the others: it is of no use without them.
    fn lacks(&self) -> Lacks {
        let own = self.lacks_now();
        if let Lacks::Plate(_) = own
            && !self.has_all(self.side)
        {
            return own;
        }
        let of = |side: Side| match self.worths[side as usize] {
            // What green did once is of no use if the cage is shut by now.
            Some(Worth::All)
                if side == Side::Green
                    && self.side == Side::Blue
                    && !self.arcs[1].contains(&true) =>
            {
                Lacks::Deed(side)
            }
            _ if self.has_all(side) => Lacks::Nothing,
            _ if side == self.side => own,
            Some(Worth::Worked) => Lacks::Plate(side),
            _ => Lacks::Deed(side),
        };
        let all = Side::ALL.map(of);
        let deed = |lacks: &&Lacks| matches!(lacks, Lacks::Deed(side) if *side != Side::Blue);
        (all.iter().find(deed))
            .or_else(|| all.iter().find(|lacks| matches!(lacks, Lacks::Plate(_))))
            .or_else(|| all.iter().find(|lacks| **lacks != Lacks::Nothing))
            .copied()
            // It has all been done, but never at the same time.
            .unwrap_or(own)
    }

    /// What is missing of the attempt that is under way.
    fn lacks_now(&self) -> Lacks {
        if !self.score.worked && self.side != Side::Blue {
            Lacks::Deed(self.side)
        } else if self.score.lit {
            Lacks::Nothing
        } else if self.side == Side::Blue {
            Lacks::Deed(self.side)
        } else {
            Lacks::Plate(self.side)
        }
    }

    /// Whether the best that `side` has done so far is all there is to do for them.
    fn has_all(&self, side: Side) -> bool {
        self.worths[side as usize]
            .is_some_and(|worth| worth == Worth::All || (side == Side::Blue && worth.lit()))
    }

    /// Whether the player stands before a cage that was open.
    pub(super) fn is_over(&self) -> bool {
        self.barred() == Some((Side::Green, Barred::Over))
    }

    /// Who the player is and why they do not get on, if they stand before the shut cage or at the water without a
    /// bridge.
    fn barred(&self) -> Option<(Side, Barred)> {
        let at = self.own_feet();
        let (arc, needs) = match self.side {
            Side::Green if self.bath.up < 0.8 && before_cage(at) && !self.bath.loaded() => {
                (0, FROM_CAGE)
            }
            // At the water's edge or in it, and there is no way over.
            Side::Blue if self.bath.down < 1.0 && at.x.abs().max(at.z.abs()) < MOAT + 1.2 => {
                (1, FROM_BRIDGE)
            }
            _ => return None,
        };
        let arc = &self.arcs[arc];
        let from = self.seconds() as usize;
        let why = match arc.iter().skip(from).position(|on| *on) {
            // How much of their time is left when it comes to that.
            Some(then) if LASTS - ((from + then) as f32) < needs => Barred::Late,
            Some(_) => Barred::Later,
            None if arc.contains(&true) => Barred::Over,
            None => Barred::Never,
        };
        Some((self.side, why))
    }

    /// Whether the player on the green floor has the bowl before them.
    fn before_bowl(&self) -> bool {
        let (own, [x, _, z]) = (self.own_feet(), BOWL);
        Vec2::new(own.x - x, own.z - z).length() < 2.6 && own.y < 1.0
    }

    /// The player's feet by their own floor.
    fn own_feet(&self) -> Vec3 {
        self.side.way(self.feet) + Vec3::Y * HALF.y
    }
}

/// Whether somebody who is at `own` on the green floor stands before the cage.
fn before_cage(own: Vec3) -> bool {
    own.y < 1.0
        && own.x > DOOR.0 - 1.0
        && own.x < DOOR.1 + 1.0
        && (0.0..2.6).contains(&(own.z - CAGE.4))
}
