//! What changes in the scene when something happens: when it starts, and what it does.

use relic::prelude::*;

/// When an [`Effect`] starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    /// When this puzzle step is completed.
    Step(usize),
    /// When the puzzle is solved.
    Solved,
    /// How far the fixture at this index has been worked, followed exactly (a wheel that turns as
    /// long as the key is down), forwards and back. Stays at the end once the step is done.
    Holding(usize),
    /// Each time something hits the [`Mark`] at this index; a new hit starts the effect again.
    Struck(usize),
    /// Each time the [`Toy`] at this index is used; a new use starts the effect again.
    Used(usize),
    /// Each time something falls into the [`Water`] at this index.
    Splash(usize),
    /// While the [`Toy`] is in this state.
    Toy {
        /// Index into [`Gameplay::toys`].
        toy: usize,
        /// The state.
        state: u8,
    },
    /// While the goggles show the park as it was.
    Then,
    /// While they do not: whatever else they show. [`Self::Present`] is today and nothing else.
    Now,
    /// While the park keeps to its map.
    Park,
    /// While it has stopped doing so: the second lap.
    Astray,
    /// While nothing shuts a way out again that was open: the goggles, which lie about on the
    /// second lap, do until they are picked up.
    Unbarred,
    /// While the Landing Hall waits for its choice number `.0`, from `0`.
    Pick(usize),
    /// While the goggles show the summer the park never had: the player is back from under the
    /// hill, and the sea stands over the park.
    Drowned,
    /// While they do not.
    Dry,
    /// While this mouth of the Landing Hall is the right one for this choice.
    Right {
        /// Which choice, from `0`.
        pick: usize,
        /// Index of the mouth.
        mouth: usize,
    },
    /// While this mouth of the hall is the right one, whichever choice it is.
    Lit(usize),
    /// While this mouth is a wrong one for this choice.
    Wrong {
        /// Which choice, from `0`.
        pick: usize,
        /// Index of the mouth.
        mouth: usize,
    },
    /// While the hall is being kind to a player who keeps missing.
    Mercy,
    /// While the goggles show either summer: for what was as new in 1936 as in 1988.
    Past,
    /// While they show nothing but the room as it is.
    Present,
    /// While the goggles show the summer of 1936.
    Film,
    /// While they do not: whatever else they show.
    Unfilmed,
    /// While the goggles show the world next door.
    Beside,
    /// While they do not: whatever else they show.
    Here,
    /// While the room's machine has this flag up ([`crate::interact::film::Acts::flags`]).
    Flag(u32),
    /// While this spot of the film set is in colour, its own or leaked.
    Warm(usize),
    /// While this spot of the film set has colour of its own.
    Given(usize),
    /// While the two of this swap have changed places.
    Swapped(usize),
}

impl Trigger {
    /// Whether it holds when somebody first comes in, without the goggles.
    pub const fn is_today(self) -> bool {
        matches!(
            self,
            Self::Now | Self::Present | Self::Park | Self::Unfilmed | Self::Here
        )
    }

    /// Whether it is a state that holds or does not, rather than a moment. An effect on one runs
    /// forwards while it holds and back again when it stops.
    pub const fn is_state(self) -> bool {
        matches!(
            self,
            Self::Toy { .. }
                | Self::Then
                | Self::Now
                | Self::Past
                | Self::Present
                | Self::Park
                | Self::Astray
                | Self::Unbarred
                | Self::Drowned
                | Self::Dry
                | Self::Pick(_)
                | Self::Right { .. }
                | Self::Lit(_)
                | Self::Wrong { .. }
                | Self::Mercy
                | Self::Film
                | Self::Unfilmed
                | Self::Beside
                | Self::Here
                | Self::Flag(_)
                | Self::Warm(_)
                | Self::Given(_)
                | Self::Swapped(_)
        )
    }
}

/// What an [`Effect`] does as its progress `k` runs from `0` to `1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EffectKind {
    /// Moves a node from one position to another.
    Move {
        /// The node.
        node: NodeId,
        /// Position at `k = 0`.
        from: Vec3,
        /// Position at `k = 1`.
        to: Vec3,
    },
    /// Turns a node about a world-space axis through its own origin, from `base`.
    Turn {
        /// The node.
        node: NodeId,
        /// Orientation at `k = 0`.
        base: Quat,
        /// Unit axis.
        axis: Vec3,
        /// Angle at `k = 1`, radians.
        angle: f32,
    },
    /// Turns an item about a world-space axis, on top of wherever the item is (a wheel
    /// turning on its spindle). Progress is taken as it comes, not eased.
    TurnItem {
        /// Index into [`Gameplay::items`].
        item: usize,
        /// Unit axis.
        axis: Vec3,
        /// Angle at `k = 1`, radians.
        angle: f32,
    },
    /// Shifts an item from wherever it is (a reel riding up in a hoist).
    ShiftItem {
        /// Index into [`Gameplay::items`].
        item: usize,
        /// Offset at `k = 1`.
        by: Vec3,
    },
    /// Scales a node.
    Scale {
        /// The node.
        node: NodeId,
        /// Scale at `k = 0`.
        from: Vec3,
        /// Scale at `k = 1`.
        to: Vec3,
    },
    /// Shows a node once the effect has started (hidden before).
    Show(NodeId),
    /// Sets a material's emissive strength.
    Glow {
        /// The node.
        node: NodeId,
        /// Strength at `k = 0`.
        from: f32,
        /// Strength at `k = 1`.
        to: f32,
    },
    /// Scrolls a material's texture while the effect is on, `rate` UV units per second
    /// (running water).
    Scroll {
        /// The node.
        node: NodeId,
        /// UV units per second.
        rate: [f32; 2],
    },
    /// Scales the emissive strength the zone's own animation gave a material this frame (a
    /// lamp the zone flickers, held dark until the puzzle lights it).
    GlowScale {
        /// The node.
        node: NodeId,
        /// Factor at `k = 0`.
        from: f32,
        /// Factor at `k = 1`.
        to: f32,
    },
    /// Scales the intensity the zone's own animation gave the spot light at `index` this frame.
    SpotScale {
        /// Index among the scene's spot lights.
        index: usize,
        /// Factor at `k = 0`.
        from: f32,
        /// Factor at `k = 1`.
        to: f32,
    },
    /// Sets the intensity of the point light at `index` in the scene.
    PointLight {
        /// Index among the scene's point lights.
        index: usize,
        /// Intensity at `k = 0`.
        from: f32,
        /// Intensity at `k = 1`.
        to: f32,
    },
    /// Swings a node about a world-space axis through its own origin and lets it die down, as a
    /// struck bell or a bumped lamp does.
    Swing {
        /// The node.
        node: NodeId,
        /// Orientation at rest.
        base: Quat,
        /// Unit axis.
        axis: Vec3,
        /// Angle of the first swing, radians.
        angle: f32,
        /// Full swings in the effect's time.
        swings: f32,
    },
    /// Turns a node by a fixed angle for every use of a [`Toy`] (a dial, a tap).
    Dial {
        /// Index into [`Gameplay::toys`].
        toy: usize,
        /// The node.
        node: NodeId,
        /// Orientation in state `0`.
        base: Quat,
        /// Unit axis.
        axis: Vec3,
        /// Angle per state, radians.
        angle: f32,
    },
}

/// A change in the scene driven by the puzzle: a gate lifting, water starting, lamps coming on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effect {
    /// What starts it.
    pub trigger: Trigger,
    /// A state that must hold as well. The effect then follows both, forwards and back, and a
    /// `trigger` that is a moment counts as holding from then on.
    pub also: Option<Trigger>,
    /// Seconds after the trigger before it begins.
    pub delay: f32,
    /// Seconds it takes; `0.0` is instant.
    pub seconds: f32,
    /// What it does.
    pub kind: EffectKind,
}

impl Effect {
    /// An effect that starts at once and takes `seconds`.
    pub const fn new(trigger: Trigger, seconds: f32, kind: EffectKind) -> Self {
        Self {
            trigger,
            also: None,
            delay: 0.0,
            seconds,
            kind,
        }
    }

    /// Starts `delay` seconds after the trigger.
    pub const fn after(mut self, delay: f32) -> Self {
        self.delay = delay;
        self
    }

    /// Needs `state` to hold as well.
    pub const fn and(mut self, state: Trigger) -> Self {
        self.also = Some(state);
        self
    }

    /// Whether it runs forwards and back with a state, rather than once from a moment.
    pub const fn follows_state(&self) -> bool {
        self.trigger.is_state() || self.also.is_some()
    }
}
