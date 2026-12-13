//! The sheet of small pictures the exteriors are dressed with (`ext_atlas_albedo.png`, drawn
//! by `assets/links/tools/ext_textures.py`): signs, doors, windows, posters and the ragged
//! patches where render has fallen off its brick. Every picture from it goes into one mesh.

use relic::prelude::*;

use super::super::meshkit::Batch;
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult};

/// One picture on the sheet: column, row, width and height in eighths of the sheet.
#[derive(Clone, Copy, Debug)]
pub(super) struct Swatch(u8, u8, u8, u8);

pub(super) const SIGN: Swatch = Swatch(0, 0, 1, 4);
pub(super) const MARQUEE: Swatch = Swatch(1, 0, 4, 1);
pub(super) const POSTERS: [Swatch; 3] =
    [Swatch(5, 0, 1, 2), Swatch(6, 0, 1, 2), Swatch(7, 0, 1, 2)];
pub(super) const CINEMA_DOORS: Swatch = Swatch(1, 1, 2, 2);
pub(super) const SLOT: Swatch = Swatch(3, 1, 1, 3);
pub(super) const ARCH_WINDOW: Swatch = Swatch(4, 1, 1, 2);
pub(super) const OBS_DOOR: Swatch = Swatch(5, 2, 2, 2);
pub(super) const PORTHOLE: Swatch = Swatch(7, 2, 1, 1);
pub(super) const GRILLE: Swatch = Swatch(7, 3, 1, 1);
pub(super) const EXIT_DOOR: Swatch = Swatch(1, 3, 1, 2);
pub(super) const DARK: Swatch = Swatch(2, 3, 1, 1);
pub(super) const KIOSK: Swatch = Swatch(4, 3, 1, 1);
pub(super) const LETTERING: Swatch = Swatch(2, 4, 4, 1);
pub(super) const ENAMEL: Swatch = Swatch(6, 4, 2, 1);
pub(super) const TRAM: Swatch = Swatch(0, 5, 4, 1);
pub(super) const NEON: Swatch = Swatch(0, 4, 1, 1);
pub(super) const RING: Swatch = Swatch(0, 6, 2, 2);
pub(super) const PEEL: [Swatch; 2] = [Swatch(2, 6, 2, 2), Swatch(4, 6, 2, 2)];
pub(super) const SOFFIT: Swatch = Swatch(4, 5, 2, 1);
pub(super) const MOSS: Swatch = Swatch(6, 5, 2, 1);
pub(super) const RUST_PLATE: Swatch = Swatch(6, 6, 1, 1);
pub(super) const PLANKS: Swatch = Swatch(7, 6, 1, 1);
pub(super) const BOARDED: Swatch = Swatch(6, 7, 1, 1);
pub(super) const CRATE: Swatch = Swatch(7, 7, 1, 1);

impl Swatch {
    /// Texture coordinates of the corners: bottom left, bottom right, top right, top left.
    fn uv(self) -> [[f32; 2]; 4] {
        // Kept a few texels inside, so the neighbours do not bleed in at a distance.
        const INSET: f32 = 3.0 / 2048.0;
        let (u0, v0) = (self.0 as f32 / 8.0 + INSET, self.1 as f32 / 8.0 + INSET);
        let (u1, v1) = (
            (self.0 + self.2) as f32 / 8.0 - INSET,
            (self.1 + self.3) as f32 / 8.0 - INSET,
        );
        [[u0, v1], [u1, v1], [u1, v0], [u0, v0]]
    }
}

/// The picture `swatch` on a flat panel centred on `centre`, reaching `right` and `up` either
/// way, seen from the side `right x up` points to.
pub(super) fn panel(batch: &mut Batch, swatch: Swatch, centre: Vec3, right: Vec3, up: Vec3) {
    batch.quad(
        [
            centre - right - up,
            centre + right - up,
            centre + right + up,
            centre - right + up,
        ],
        swatch.uv(),
        right.cross(up).normalize_or(Vec3::Y),
    );
}

/// A box wearing `swatch` on all six faces: `centre`, half extents along the `rotation`'s axes.
pub(super) fn block(batch: &mut Batch, swatch: Swatch, centre: Vec3, half: Vec3, rotation: Quat) {
    let (x, y, z) = (
        rotation * Vec3::X * half.x,
        rotation * Vec3::Y * half.y,
        rotation * Vec3::Z * half.z,
    );
    panel(batch, swatch, centre + z, x, y);
    panel(batch, swatch, centre - z, -x, y);
    panel(batch, swatch, centre + x, -z, y);
    panel(batch, swatch, centre - x, z, y);
    panel(batch, swatch, centre + y, x, -z);
    panel(batch, swatch, centre - y, x, z);
}

/// A square bar of `swatch` from `a` to `b`, `width` thick.
pub(super) fn bar(batch: &mut Batch, swatch: Swatch, a: Vec3, b: Vec3, width: f32) {
    let along = b - a;
    let length = along.length();
    if length < 1e-4 {
        return;
    }
    block(
        batch,
        swatch,
        (a + b) * 0.5,
        Vec3::new(width * 0.5, length * 0.5, width * 0.5),
        Quat::from_rotation_arc(Vec3::Y, along / length),
    );
}

/// The material every picture of the sheet is drawn with.
pub(super) fn material(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<StandardMaterial> {
    let sheet = ctx.texture(scene, "ext_atlas_albedo.png", TexKind::Color)?;
    Ok(StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 0.86)
        .with_albedo_map(sheet)
        .with_alpha_cutoff(0.5)
        .with_alpha_to_coverage(true))
}

/// The picture `swatch` on any quad, its corners given as bottom left, bottom right, top
/// right, top left, seen from the side `normal` points to.
pub(super) fn quad(batch: &mut Batch, swatch: Swatch, corners: [Vec3; 4], normal: Vec3) {
    batch.quad(corners, swatch.uv(), normal);
}
