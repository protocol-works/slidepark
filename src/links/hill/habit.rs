//! How each kind of tree grows: the numbers `tree.rs` builds a trunk, limbs and crown from.

use super::tree::Kind;

/// How a species grows. Lengths are fractions of the tree's height.
pub(super) struct Habit {
    /// Where the crown starts.
    pub(super) crown_base: f32,
    /// Radius of the trunk at the ground.
    pub(super) girth: f32,
    /// Whether the trunk runs on to the top with limbs along it, or breaks up into limbs.
    pub(super) leader: bool,
    pub(super) limbs: u32,
    /// Angle of a limb from the vertical where it leaves the trunk: least and most.
    pub(super) pitch: (f32, f32),
    pub(super) limb_length: f32,
    /// Children per branch at each level below the trunk.
    pub(super) kids: [u32; 2],
    /// How much a branch wanders, and how it turns up (or, negative, hangs).
    pub(super) wobble: f32,
    pub(super) lift: f32,
    /// Size of a spray of leaves in metres, and of a section of crown.
    pub(super) spray: f32,
    pub(super) bough: f32,
    /// How far the last twigs hang: `1.0` straight down.
    pub(super) weep: f32,
}

pub(super) fn habit(kind: Kind) -> Habit {
    match kind {
        Kind::Oak => Habit {
            crown_base: 0.26,
            girth: 0.03,
            leader: false,
            limbs: 6,
            pitch: (0.3, 1.2),
            limb_length: 0.33,
            kids: [4, 4],
            wobble: 0.2,
            lift: 0.09,
            spray: 1.45,
            bough: 5.2,
            weep: 0.1,
        },
        Kind::Birch => Habit {
            crown_base: 0.36,
            girth: 0.016,
            leader: true,
            limbs: 10,
            pitch: (0.5, 0.85),
            limb_length: 0.27,
            kids: [3, 3],
            wobble: 0.1,
            lift: 0.04,
            spray: 1.15,
            bough: 3.6,
            weep: 0.8,
        },
        Kind::Pine => Habit {
            crown_base: 0.5,
            girth: 0.016,
            leader: true,
            limbs: 10,
            pitch: (1.0, 1.4),
            limb_length: 0.19,
            kids: [3, 3],
            wobble: 0.12,
            lift: 0.1,
            spray: 1.45,
            bough: 4.2,
            weep: 0.0,
        },
        Kind::Thorn => Habit {
            crown_base: 0.22,
            girth: 0.03,
            leader: false,
            limbs: 5,
            pitch: (0.3, 1.25),
            limb_length: 0.38,
            kids: [4, 3],
            wobble: 0.3,
            lift: 0.02,
            spray: 0.95,
            bough: 2.9,
            weep: 0.2,
        },
    }
}
