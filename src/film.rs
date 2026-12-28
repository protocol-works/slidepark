//! The black-and-white film of 1936: everything in a scene is grey, but for a few soft spheres that
//! keep their colour.
//!
//! The engine knows nothing of it. The look is WGSL of the game's (`film/film.wgsl`), a colour hook
//! that every shader calls with the colour and the place of what it draws, so that the headset,
//! which has no picture to work on afterwards, shows it too. It has two halves, and one alone does
//! nothing:
//!
//! - a renderer has the code. Whatever draws the park is made by a [`Stock`], which puts it in;
//!   a renderer made without one would show 1936 in colour, so a test looks for them;
//! - a scene has the values: a [`Film`], set with [`Filmed::set_film`].
//!
//! The hook does not reach the light that post-processing adds. The shafts of light take the colour
//! of their lamps, which are white in a room of the film, and the flares of the lens go out with
//! the colours ([`crate::goggles::Goggles::film`]).

mod patch;
mod stock;
#[cfg(test)]
mod tests;

use relic::prelude::*;

pub use patch::FilmPatch;
use patch::unit;
pub use stock::Stock;

/// Rec. 709 luminance weights of linear RGB.
const LUMA: Vec3 = Vec3::new(0.2126, 0.7152, 0.0722);
/// Linear grey that [`Film::contrast`] leaves where it is.
const PIVOT: f32 = 0.18;
/// How many `vec4`s the shader reads: two for the film, and two for each patch.
const VALUES: usize = 2 + 2 * Film::MAX_PATCHES;

/// How a scene is drawn in neutral grey, except inside its [`FilmPatch`]es.
///
/// Every surface is graded by its place in the world, before exposure and tone mapping. Patches
/// that overlap do not add up: the strongest counts at each point, less what the strongest
/// [`FilmPatch::drain`] takes away there. The sky and the background are
/// [`Self::SKY_DISTANCE`] away, outside every patch of ordinary size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Film {
    /// How far colour is taken away outside the patches (`0.0..=1.0`). `0.0` changes nothing.
    pub grey: f32,
    /// **Linear** RGB the grey is multiplied by (`[1.0; 3]` is neutral).
    pub tint: [f32; 3],
    /// Strength of a faint grain on grey surfaces (`0.0..=1.0`). It is fixed to the world and does
    /// not move, and fades out within a few metres of the eye, where its cells would become smaller
    /// than a pixel.
    pub grain: f32,
    /// Contrast of the grey around a linear `0.18` (`1.0` leaves it as it is).
    pub contrast: f32,
    /// The places that keep their colour; unused entries are [`FilmPatch::NONE`].
    pub patches: [FilmPatch; Self::MAX_PATCHES],
}

impl Film {
    /// Most patches a film holds.
    pub const MAX_PATCHES: usize = 8;

    /// Distance in metres at which the sky and the background count: the engine's.
    pub const SKY_DISTANCE: f32 = 1.0e6;

    /// Neutral grey everywhere: no patches, no grain, unchanged contrast.
    pub const fn new() -> Self {
        Self {
            grey: 1.0,
            tint: [1.0; 3],
            grain: 0.0,
            contrast: 1.0,
            patches: [FilmPatch::NONE; Self::MAX_PATCHES],
        }
    }

    /// Sets how far colour is taken away outside the patches (`0.0..=1.0`).
    #[must_use]
    pub const fn with_grey(mut self, grey: f32) -> Self {
        self.grey = grey;
        self
    }

    /// Sets the **linear** RGB the grey is multiplied by.
    #[must_use]
    pub const fn with_tint(mut self, tint: [f32; 3]) -> Self {
        self.tint = tint;
        self
    }

    /// Sets the strength of the grain (`0.0..=1.0`).
    #[must_use]
    pub const fn with_grain(mut self, grain: f32) -> Self {
        self.grain = grain;
        self
    }

    /// Sets the contrast of the grey (`1.0` leaves it as it is).
    #[must_use]
    pub const fn with_contrast(mut self, contrast: f32) -> Self {
        self.contrast = contrast;
        self
    }

    /// Replaces all patches; entries beyond [`Self::MAX_PATCHES`] are dropped.
    #[must_use]
    pub fn with_patches(mut self, patches: &[FilmPatch]) -> Self {
        self.patches = [FilmPatch::NONE; Self::MAX_PATCHES];
        for (slot, patch) in self.patches.iter_mut().zip(patches) {
            *slot = *patch;
        }
        self
    }

    /// How much of its colour the scene keeps at `p`: `1.0` in the middle of a full-strength patch,
    /// `1.0 - grey` outside all of them. The shaders use the same weight.
    pub fn colour_at(&self, p: Vec3) -> f32 {
        let (kept, lost) = self
            .patches
            .iter()
            .fold((0.0_f32, 0.0_f32), |(kept, lost), patch| {
                let weight = patch.weight_at(p);
                (kept.max(weight), lost.max(-weight))
            });
        1.0 - unit(self.grey) * (1.0 - kept * (1.0 - lost))
    }

    /// The **linear** `rgb` as the film shows it at `p`, without the grain.
    pub fn grade(&self, rgb: [f32; 3], p: Vec3) -> [f32; 3] {
        let film = 1.0 - self.colour_at(p);
        if film <= 0.0 {
            return rgb;
        }
        let rgb = Vec3::from_array(rgb);
        let mut luma = rgb.dot(LUMA).max(0.0);
        let contrast = self.effective_contrast();
        if contrast != 1.0 {
            luma = PIVOT * (luma / PIVOT).powf(contrast);
        }
        rgb.lerp(self.effective_tint() * luma, film).to_array()
    }

    /// The **linear** `rgb` of the sky or the background as the film shows it.
    pub fn grade_sky(&self, rgb: [f32; 3]) -> [f32; 3] {
        self.grade(rgb, Vec3::X * Self::SKY_DISTANCE)
    }

    /// [`Self::contrast`] as the shaders use it: positive, and `1.0` when it is not a number.
    fn effective_contrast(&self) -> f32 {
        if self.contrast.is_finite() {
            self.contrast.clamp(0.1, 8.0)
        } else {
            1.0
        }
    }

    /// [`Self::tint`] as the shaders use it: finite and not negative.
    fn effective_tint(&self) -> Vec3 {
        Vec3::from_array(
            self.tint
                .map(|c| if c.is_finite() { c.max(0.0) } else { 1.0 }),
        )
    }

    /// What `film.wgsl` reads. Patches that change nothing are left out, since every pixel asks
    /// each of them.
    fn values(&self) -> ColorHookValues {
        let mut values = [[0.0; 4]; VALUES];
        let mut count = 0;
        for patch in self.patches.iter().filter(|patch| patch.is_active()) {
            [values[2 + 2 * count], values[3 + 2 * count]] = patch.values();
            count += 1;
        }
        values[0] = [
            unit(self.grey),
            count as f32,
            unit(self.grain),
            self.effective_contrast(),
        ];
        values[1] = self.effective_tint().extend(0.0).to_array();
        ColorHookValues::new(values)
    }

    /// The film that [`Self::values`] were made of, as the shaders show it: numbers out of range
    /// come back within it, and the patches that do something first.
    fn from_values(values: &ColorHookValues) -> Option<Self> {
        let [head, tint, patches @ ..] = values.as_slice() else {
            return None;
        };
        let [grey, _, grain, contrast] = *head;
        let mut film = Self::new()
            .with_grey(grey)
            .with_tint([tint[0], tint[1], tint[2]])
            .with_grain(grain)
            .with_contrast(contrast);
        for (patch, packed) in film.patches.iter_mut().zip(patches.as_chunks().0) {
            *patch = FilmPatch::from_values(packed);
        }
        Some(film)
    }
}

impl Default for Film {
    fn default() -> Self {
        Self::new()
    }
}

/// A scene that may be shown as the film of 1936. The values are the scene's own, so what has only
/// a scene can ask it for its film. Nothing here allocates.
pub trait Filmed {
    /// Shows the scene in `film`, or in its own colours. Its plain background is graded as the sky.
    fn set_film(&mut self, film: Option<Film>);

    /// The film it is shown in, as the shaders see it (patches that do nothing come last, as
    /// [`FilmPatch::NONE`]).
    fn film(&self) -> Option<Film>;

    /// Whether it is shown in a film.
    fn in_film(&self) -> bool;

    /// Has `patches` keep their colour, and nothing else. Does nothing to a scene without a film.
    fn set_film_patches(&mut self, patches: &[FilmPatch]) {
        if let Some(film) = self.film() {
            self.set_film(Some(film.with_patches(patches)));
        }
    }
}

impl Filmed for Scene {
    fn set_film(&mut self, film: Option<Film>) {
        let background = self.background;
        self.set_color_hook_values(film.map(|film| film.values()));
        self.set_clear_color(film.map(|film| film.grade_sky(background)));
    }

    fn film(&self) -> Option<Film> {
        self.color_hook.as_ref().and_then(Film::from_values)
    }

    fn in_film(&self) -> bool {
        self.color_hook.is_some()
    }
}
