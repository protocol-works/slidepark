//! The places that keep their colour in a film.

use relic::prelude::*;

/// Smallest share of a patch's radius that fades, so that its edge always has a slope.
const MIN_SOFTNESS: f32 = 1e-3;

/// `value` within `0.0..=1.0`, and `0.0` when it is not a number.
pub(super) fn unit(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// `value` within `-1.0..=1.0`, and `0.0` when it is not a number.
fn signed_unit(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

/// A soft sphere in the world in which a [`super::Film`] keeps the colour of the scene, or, with a
/// negative strength, one that stays grey inside the patches that keep it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilmPatch {
    /// World-space centre.
    pub center: Vec3,
    /// Radius in metres, at which the last colour is gone. `0.0` turns the patch off.
    pub radius: f32,
    /// Share of the radius over which the colour fades out (`0.0..=1.0`): at `0.0` the edge is
    /// hard, at `1.0` the colour fades from the centre on.
    pub softness: f32,
    /// How much colour the patch keeps (`0.0..=1.0`). A negative strength (`-1.0..0.0`) takes that
    /// share of the colour away again that other patches keep there.
    pub strength: f32,
}

impl FilmPatch {
    /// A patch that keeps no colour.
    pub const NONE: Self = Self {
        center: Vec3::ZERO,
        radius: 0.0,
        softness: 0.0,
        strength: 0.0,
    };

    /// A patch of full strength whose outer half fades (`softness` `0.5`).
    pub const fn new(center: Vec3, radius: f32) -> Self {
        Self {
            center,
            radius,
            softness: 0.5,
            strength: 1.0,
        }
    }

    /// A patch that takes all colour away inside the patches that keep it, for an object that is to
    /// stay grey wherever it is. Where nothing keeps colour it changes nothing.
    pub const fn drain(center: Vec3, radius: f32) -> Self {
        Self::new(center, radius).with_strength(-1.0)
    }

    /// Sets the share of the radius that fades (`0.0..=1.0`).
    #[must_use]
    pub const fn with_softness(mut self, softness: f32) -> Self {
        self.softness = softness;
        self
    }

    /// Sets how much colour the patch keeps (`0.0..=1.0`) or takes away (`-1.0..0.0`).
    #[must_use]
    pub const fn with_strength(mut self, strength: f32) -> Self {
        self.strength = strength;
        self
    }

    /// Whether the patch changes anything: it has a finite centre, a radius and a strength.
    pub fn is_active(&self) -> bool {
        self.center.is_finite()
            && self.radius.is_finite()
            && self.radius > 0.0
            && signed_unit(self.strength) != 0.0
    }

    /// Metres over which the colour fades out at the edge.
    fn fade_distance(&self) -> f32 {
        self.radius * unit(self.softness).max(MIN_SOFTNESS)
    }

    /// How much colour the patch keeps at `p` (`0.0..=1.0`), or takes away (`-1.0..=0.0`).
    pub fn weight_at(&self, p: Vec3) -> f32 {
        if !self.is_active() {
            return 0.0;
        }
        let t = ((self.radius - p.distance(self.center)) / self.fade_distance()).clamp(0.0, 1.0);
        signed_unit(self.strength) * t * t * (3.0 - 2.0 * t)
    }

    /// What the shader reads of a patch that is active. It has no use for the softness itself, which
    /// is there for [`Self::from_values`].
    pub(super) fn values(&self) -> [[f32; 4]; 2] {
        [
            self.center.extend(self.radius).to_array(),
            [
                1.0 / self.fade_distance(),
                signed_unit(self.strength),
                unit(self.softness),
                0.0,
            ],
        ]
    }

    /// The patch that [`Self::values`] were made of; [`Self::NONE`] of zeroes.
    pub(super) fn from_values(
        &[[x, y, z, radius], [_, strength, softness, _]]: &[[f32; 4]; 2],
    ) -> Self {
        Self {
            center: Vec3::new(x, y, z),
            radius,
            softness,
            strength,
        }
    }
}

impl Default for FilmPatch {
    fn default() -> Self {
        Self::NONE
    }
}
