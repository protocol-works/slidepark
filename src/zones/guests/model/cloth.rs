//! What the guests' clothes are of. All of them are cut from one sheet of four by four metres: a
//! map of how dark cloth is under a hat, under an arm, below a lapel and between two rows of seats,
//! and of how it hangs in folds. Over that lies a herringbone fine enough for an arm's length and
//! broad enough to be seen from ten rows off. Both are worked out here when the first guest is
//! made; nothing is loaded for them.

use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

use relic::core::DETAIL_NEUTRAL;
use relic::core::math::hash;
use relic::prelude::*;

use crate::interact::kit::{Parts, plain};

/// The side of the sheet in metres, and in texels.
const SHEET: f32 = 4.0;
const SIDE: u32 = 768;
/// The same of the weave.
const TILE: f32 = 0.16;
const THREADS: u32 = 256;
/// White cotton of gloves and shirts, which has been to many evenings.
const COTTON: u32 = 0xe2ddd0;

/// A piece of the sheet: where it lies, and how large it is, in metres.
#[derive(Clone, Copy, Debug)]
pub(super) struct Piece {
    cut: Cut,
    at: (f32, f32),
    size: (f32, f32),
    /// Metres to one unit of a shape's own coordinates.
    scale: f32,
}

/// What a piece is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cut {
    Coat,
    Gown,
    Lining,
    Lapel,
    Skirt,
    Thigh,
    Lap,
    Shin,
    Sleeve,
    Fore,
    Shirt,
    Collar,
    Glove,
    Stocking,
    Knob,
    Felt,
    Jersey,
    Blouson,
    Denim,
    Hips,
}

const fn piece(cut: Cut, at: (f32, f32), size: (f32, f32)) -> Piece {
    Piece {
        cut,
        at,
        size,
        scale: 1.0,
    }
}

/// Round the body, up from the floor.
pub(super) const COAT: Piece = piece(Cut::Coat, (0.0, 0.0), (1.28, 1.56));
pub(super) const LINING: Piece = piece(Cut::Lining, (1.32, 0.0), (1.28, 1.56));
pub(super) const GOWN: Piece = piece(Cut::Gown, (2.64, 0.0), (1.28, 1.56));
/// Over the lap and down from the knees.
pub(super) const SKIRT: Piece = piece(Cut::Skirt, (0.0, 1.6), (1.28, 0.95));
/// The upper half of a leg that stands, and of one that sits.
pub(super) const THIGH: Piece = piece(Cut::Thigh, (1.32, 1.6), (0.62, 0.5));
pub(super) const LAP: Piece = piece(Cut::Lap, (1.98, 1.6), (0.62, 0.5));
pub(super) const SHIN: Piece = piece(Cut::Shin, (1.32, 2.14), (0.5, 0.48));
pub(super) const SLEEVE: Piece = piece(Cut::Sleeve, (1.86, 2.14), (0.52, 0.48));
pub(super) const FORE: Piece = piece(Cut::Fore, (2.42, 2.14), (0.42, 0.48));
pub(super) const LAPEL: Piece = piece(Cut::Lapel, (2.64, 1.6), (0.14, 0.45));
pub(super) const SHIRT: Piece = piece(Cut::Shirt, (2.82, 1.6), (0.26, 0.42));
pub(super) const STOCKING: Piece = piece(Cut::Stocking, (2.88, 2.14), (0.4, 0.48));
pub(super) const COLLAR: Piece = piece(Cut::Collar, (0.0, 2.7), (0.6, 0.08));
/// A hat, from the inside of its brim out over that and up.
pub(super) const FELT: Piece = piece(Cut::Felt, (0.64, 2.7), (1.02, 0.5));
/// Balls come with coordinates of `0.0..=1.0`: a shoulder or a knee, and a hand.
pub(super) const KNOB: Piece = Piece {
    scale: 0.4,
    ..piece(Cut::Knob, (3.15, 1.6), (0.42, 0.42))
};
pub(super) const GLOVE: Piece = Piece {
    scale: 0.3,
    ..piece(Cut::Glove, (3.34, 2.14), (0.32, 0.32))
};

/// Of the summer of 1988: a shirt and a blouson from [`HEM`] up, a leg from the hip down, and the
/// seat of the trousers round the hips.
pub(super) const JERSEY: Piece = piece(Cut::Jersey, (0.0, 3.24), (1.28, 0.74));
pub(super) const BLOUSON: Piece = piece(Cut::Blouson, (1.32, 3.24), (1.28, 0.74));
pub(super) const DENIM: Piece = piece(Cut::Denim, (2.64, 3.24), (0.6, 0.74));
pub(super) const HIPS: Piece = piece(Cut::Hips, (3.3, 3.24), (0.66, 0.36));
/// How high over the floor the two that go round the body begin.
pub(super) const HEM: f32 = 0.84;

const ALL: [Piece; 20] = [
    COAT, LINING, GOWN, SKIRT, THIGH, LAP, SHIN, SLEEVE, FORE, LAPEL, SHIRT, STOCKING, COLLAR,
    FELT, KNOB, GLOVE, JERSEY, BLOUSON, DENIM, HIPS,
];

impl Piece {
    /// The place on the sheet of `uv`, in metres of the piece.
    fn place(&self, uv: [f32; 2]) -> [f32; 2] {
        [
            self.at.0 + (uv[0] * self.scale).clamp(0.0, self.size.0),
            self.at.1 + (uv[1] * self.scale).clamp(0.0, self.size.1),
        ]
    }

    /// Metres to one unit of a shape's own coordinates.
    pub const fn scale(&self) -> f32 {
        self.scale
    }

    /// Adds what `make` makes to `onto`, cut from this piece.
    pub fn cut(&self, onto: &mut Parts, make: impl FnOnce(&mut Parts)) {
        let mut parts = Parts::new();
        make(&mut parts);
        let mut mesh = parts.mesh();
        for vertex in &mut mesh.vertices {
            vertex.uv = self.place(vertex.uv);
        }
        onto.add(&mesh, Mat4::IDENTITY);
    }
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let k = ((x - from) / (to - from)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// A soft line at `at`, `wide` to either side.
fn line(x: f32, at: f32, wide: f32) -> f32 {
    let d = (x - at) / wide;
    (-d * d).exp()
}

/// Noise of `-1.0..=1.0` with a knot at every whole number.
fn noise(x: f32, y: f32, salt: i32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let knot = |dx: f32, dy: f32| {
        let (i, j) = ((x0 + dx) as i32, (y0 + dy) as i32);
        hash(i + j * 1973, salt)
    };
    let (u, v) = (smooth(0.0, 1.0, x - x0), smooth(0.0, 1.0, y - y0));
    let low = knot(0.0, 0.0) + (knot(1.0, 0.0) - knot(0.0, 0.0)) * u;
    let high = knot(0.0, 1.0) + (knot(1.0, 1.0) - knot(0.0, 1.0)) * u;
    (low + (high - low) * v) * 2.0 - 1.0
}

/// Creases that run round a sleeve or a leg, a little askew, as deep as `1.0`.
fn creases(x: f32, y: f32, salt: i32) -> f32 {
    let askew = y + 0.045 * (x * 13.0).sin() + 0.02 * noise(x * 9.0, y * 9.0, salt);
    1.0 - noise(x * 4.0, askew * 30.0, salt).abs() * 2.0
}

impl Cut {
    /// How much light there is on the cloth at `(x, y)` metres of the piece, `1.0` for all of it.
    fn tone(self, x: f32, y: f32) -> f32 {
        let soft = 1.0 + 0.05 * noise(x * 7.0, y * 7.0, 3);
        let dark = |by: f32| 1.0 - by.clamp(0.0, 1.0);
        // Round the body, from the middle of the front.
        let a = x / 0.2;
        let side = a.sin().abs().powi(3);
        let beneath = side * smooth(0.78, 1.05, y) * dark(smooth(1.30, 1.42, y));
        soft * match self {
            Self::Coat => {
                // Under the arms, under the hat, towards the floor.
                let light = dark(0.42 * beneath)
                    * dark(0.38 * smooth(1.36, 1.47, y))
                    * (0.62 + 0.38 * smooth(0.25, 0.80, y));
                // Where one front lies over the other, and the seams down the back and the sides.
                let front = line(a, 0.05, 0.05) + line(a, TAU, 0.05);
                let seams = line(a, PI, 0.03) + line(a, 1.75, 0.03) + line(a, TAU - 1.75, 0.03);
                // Two pockets with flaps, and one on the chest.
                let flap = |at: f32| {
                    let within = smooth(0.36, 0.33, (a - at).abs());
                    within * (line(y, 0.86, 0.007) + 0.5 * line(y, 0.925, 0.004))
                };
                let chest = smooth(0.24, 0.21, (a - TAU + 0.78).abs()) * line(y, 1.255, 0.006);
                light
                    * dark(0.5 * front * smooth(1.12, 1.02, y))
                    * dark(0.3 * seams)
                    * dark(0.6 * (flap(0.95) + flap(TAU - 0.95) + chest))
            }
            Self::Gown => {
                let light = dark(0.36 * beneath) * dark(0.30 * smooth(1.33, 1.43, y));
                // The waist is taken in, and it is darker down in the folds than on them.
                let folds = 0.5 - 0.5 * self.height(x, y) / 0.012;
                light
                    * dark(0.35 * line(y, 1.12, 0.012))
                    * dark(0.30 * folds * smooth(1.05, 0.5, y))
                    * (0.68 + 0.32 * smooth(0.3, 0.8, y))
            }
            Self::Lining => 0.20 + 0.34 * smooth(1.36, 1.49, y),
            Self::Lapel => dark(0.35 * smooth(0.03, 0.0, x)) * dark(0.3 * smooth(0.30, 0.42, y)),
            Self::Skirt => {
                let folds = 0.5 - 0.5 * self.height(x, y) / 0.012;
                dark(0.34 * smooth(0.14, 0.0, y)) * dark(0.25 * folds) * dark(0.5 * y)
            }
            Self::Thigh => 0.62 + 0.2 * smooth(0.0, 0.35, y),
            // Dark where the coat lies over it and where the other leg is.
            Self::Lap => 0.50 + 0.48 * smooth(0.02, 0.30, y),
            // The next row is close, and the floor is dark.
            Self::Shin => {
                0.84 - 0.44 * smooth(0.0, 0.42, y) + 0.1 * line((x / 0.42).fract(), 0.5, 0.06)
            }
            Self::Sleeve => {
                dark(0.30 * smooth(0.10, 0.0, y))
                    * dark(0.18 * smooth(0.20, 0.32, y))
                    * dark(0.16 * creases(x, y, 11).max(0.0) * smooth(0.05, 0.3, y))
            }
            Self::Fore => {
                dark(0.18 * smooth(0.08, 0.0, y))
                    * dark(0.14 * creases(x, y, 12).max(0.0) * smooth(0.22, 0.0, y))
                    * dark(0.45 * line(y, 0.225, 0.006))
                    * dark(0.22 * smooth(0.17, 0.24, y))
            }
            Self::Shirt => {
                // Tucks down the front on either side of the buttons, and the shadow of the jacket on
                // both edges and of a chin at the top.
                let middle = (x - 0.125).abs();
                let tucks = (middle / 0.011).fract();
                let tuck = smooth(0.35, 0.0, tucks) * smooth(0.014, 0.02, middle);
                let edge = smooth(0.125, 0.045, middle);
                (0.46 + 0.42 * edge)
                    * dark(0.24 * tuck)
                    * dark(0.45 * smooth(0.27, 0.40, y))
                    * dark(0.30 * smooth(0.12, 0.0, y))
            }
            Self::Collar => 0.62 + 0.3 * smooth(0.0, 0.045, y),
            Self::Glove => 0.86 + 0.09 * noise(x * 16.0, y * 16.0, 21),
            Self::Stocking => 0.80 - 0.42 * smooth(0.0, 0.40, y),
            Self::Knob => 0.88,
            Self::Felt => {
                // Under the brim, and where the band is.
                (0.30 + 0.70 * smooth(0.035, 0.075, y)) * dark(0.35 * line(y, 0.125, 0.02))
            }
            Self::Jersey => {
                // Under the arms, and a hem and two seams.
                let y = y + HEM;
                let beneath = side * smooth(0.95, 1.2, y) * dark(smooth(1.32, 1.42, y));
                let seams = line(a, PI * 0.5, 0.03) + line(a, PI * 1.5, 0.03);
                dark(0.30 * beneath)
                    * dark(0.25 * seams)
                    * dark(0.35 * line(y, 0.905, 0.004))
                    * dark(0.12 * creases(x, y * 0.6, 31).max(0.0))
            }
            Self::Blouson => {
                let y = y + HEM;
                let beneath = side * smooth(0.95, 1.2, y) * dark(smooth(1.32, 1.42, y));
                // A zip up the front, two slanting pockets, and it is gathered over the band.
                let zip = line(a, 0.0, 0.035) + line(a, TAU, 0.035);
                let pocket = |at: f32| {
                    let slant = (a - at) - (y - 1.06) * 1.6 * (PI - at).signum();
                    line(slant, 0.0, 0.03) * smooth(0.98, 1.0, y) * smooth(1.14, 1.12, y)
                };
                let gathers = 0.5 + 0.5 * (a * 26.0 + 2.0 * noise(a * 3.0, y * 9.0, 32)).sin();
                dark(0.30 * beneath)
                    * dark(0.55 * zip)
                    * dark(0.5 * (pocket(0.85) + pocket(TAU - 0.85)))
                    * dark(0.28 * gathers * smooth(1.04, 0.96, y))
            }
            Self::Denim => {
                // Paler where it has been knelt in and sat on, and stitched down the outside.
                let worn = line(y, 0.40, 0.12) * line(x, 0.29, 0.10);
                dark(0.20 - 0.20 * worn)
                    * dark(0.30 * line(x, 0.02, 0.006))
                    * dark(0.16 * creases(x, y, 33).max(0.0))
                    * dark(0.40 * line(y, 0.70, 0.004))
            }
            Self::Hips => {
                // From the middle of the front round to it again: a fly and four pockets.
                let round = (x / 0.66).fract();
                let front = line(round, 0.0, 0.012) + line(round, 1.0, 0.012);
                let hip = |at: f32| line(round - at, 0.10 * (y - 0.12), 0.007);
                let seat = |at: f32| {
                    let inside = (round - at).abs();
                    let edge = line(inside, 0.075, 0.006) * smooth(0.21, 0.20, y);
                    let brim = line(y, 0.09, 0.005) * smooth(0.078, 0.074, inside);
                    (edge + brim) * smooth(0.085, 0.09, y)
                };
                dark(0.35 * front * smooth(0.20, 0.17, y))
                    * dark(0.35 * (hip(0.14) + hip(0.86)))
                    * dark(0.30 * (seat(0.38) + seat(0.62)))
                    * dark(0.45 * line(y, 0.035, 0.004))
                    * dark(0.25 * smooth(0.18, 0.32, y))
            }
        }
    }

    /// How high the cloth lies at `(x, y)`, in metres.
    fn height(self, x: f32, y: f32) -> f32 {
        let a = x / 0.2;
        match self {
            Self::Coat => {
                // It hangs from the waist in folds, and pulls towards the one button that is done up.
                let hangs = smooth(1.02, 0.7, y);
                let drape = noise(a * 2.3 + 0.35 * noise(a, y * 2.0, 5), y * 1.4, 6);
                let pull = noise((a - 0.4 * y) * 3.0, (y + 0.05 * a) * 15.0, 7);
                0.0075 * hangs * drape
                    + 0.0026 * pull * line(y, 1.05, 0.17)
                    + 0.0016 * noise(a * 4.0, y * 9.0, 8)
            }
            Self::Gown => {
                let hangs = 0.25 + 0.75 * smooth(1.10, 0.55, y);
                let fold = (a * 11.0 + 1.1 * noise(a * 1.6, y * 1.2, 9)).sin();
                0.006 * hangs * fold + 0.0022 * noise(a * 5.0, y * 12.0, 10)
            }
            Self::Skirt => {
                let fold = (a * 9.0 + 1.3 * noise(a * 1.3, y * 2.0, 13)).sin();
                0.005 * fold * (0.35 + y) + 0.002 * noise(a * 3.0, y * 11.0, 14)
            }
            Self::Sleeve => 0.0030 * creases(x, y, 11) * (0.35 + 0.65 * smooth(0.08, 0.28, y)),
            Self::Fore => 0.0030 * creases(x, y, 12) * (0.30 + 0.70 * smooth(0.18, 0.02, y)),
            Self::Lap => 0.0042 * creases(x, y, 15) * smooth(0.45, 0.02, y),
            Self::Thigh => 0.0030 * creases(x, y, 16) * smooth(0.25, 0.5, y),
            Self::Shin => {
                let breaks = smooth(0.12, 0.0, y) + smooth(0.28, 0.42, y);
                // And a crease that somebody has ironed.
                0.0030 * creases(x, y, 17) * breaks + 0.002 * line((x / 0.42).fract(), 0.5, 0.05)
            }
            Self::Shirt => {
                let middle = (x - 0.125).abs();
                0.0012 * (1.0 - (middle / 0.011).fract()) * smooth(0.014, 0.02, middle)
                    + 0.0012 * noise(x * 14.0, y * 14.0, 18)
            }
            Self::Glove => 0.0010 * noise(x * 42.0, y * 42.0, 22),
            Self::Felt => 0.0006 * noise(x * 24.0, y * 24.0, 19),
            Self::Jersey => {
                0.0055 * noise(a * 2.2 + 0.5 * noise(a, y * 3.0, 34), y * 2.6, 35)
                    + 0.0020 * creases(x, y * 0.7, 31)
            }
            Self::Blouson => {
                // Thin stuff that holds air, and every crease it was ever folded in.
                let gathers = (a * 26.0 + 2.0 * noise(a * 3.0, (y + HEM) * 9.0, 32)).sin();
                0.0028 * gathers * smooth(0.26, 0.10, y)
                    + 0.0068 * noise(a * 3.1 + 0.8 * noise(a * 1.7, y * 5.0, 36), y * 6.5, 37)
                    + 0.0020 * noise(a * 9.0, y * 17.0, 38)
            }
            Self::Denim => 0.0036 * creases(x, y, 33) * (0.45 + 0.55 * smooth(0.5, 0.7, y)),
            Self::Hips => 0.0024 * creases(x * 2.0, y, 39),
            Self::Lapel | Self::Lining | Self::Collar | Self::Stocking | Self::Knob => 0.0,
        }
    }
}

/// How light the cloth is all over the sheet, and which way it leans.
fn sheet() -> [Texture2D; 2] {
    let texels = (SIDE * SIDE) as usize;
    let mut tones = vec![[190_u8, 190, 190, 255]; texels];
    let mut leans = vec![[128_u8, 128, 255, 255]; texels];
    let metre = SIDE as f32 / SHEET;
    let step = 1.0 / metre;
    for piece in ALL {
        // A texel or two beyond its edge, for when it is seen from far off.
        let from = |at: f32| ((at * metre) as u32).saturating_sub(2);
        let to = |end: f32| ((end * metre) as u32 + 3).min(SIDE);
        for j in from(piece.at.1)..to(piece.at.1 + piece.size.1) {
            for i in from(piece.at.0)..to(piece.at.0 + piece.size.0) {
                let x = ((i as f32 + 0.5) * step - piece.at.0).clamp(0.0, piece.size.0);
                let y = ((j as f32 + 0.5) * step - piece.at.1).clamp(0.0, piece.size.1);
                let at = (j * SIDE + i) as usize;
                let tone = piece.cut.tone(x, y).clamp(0.0, 1.0);
                let byte = (tone.powf(1.0 / 2.2) * 255.0).round() as u8;
                let e = step * 0.75;
                let h = |dx: f32, dy: f32| piece.cut.height(x + dx, y + dy);
                let slope = Vec2::new(h(e, 0.0) - h(-e, 0.0), h(0.0, e) - h(0.0, -e)) / (2.0 * e);
                let lean = (-slope).extend(1.0).normalize_or(Vec3::Z);
                let code = |k: f32| ((k * 0.5 + 0.5) * 255.0).round() as u8;
                if let (Some(texel), Some(normal)) = (tones.get_mut(at), leans.get_mut(at)) {
                    *texel = [byte, byte, byte, 255];
                    *normal = [code(lean.x), code(lean.y), code(lean.z), 255];
                }
            }
        }
    }
    let done = |texture: Texture2D| {
        texture
            .with_wrap(TextureWrap::Repeat)
            .with_filter(TextureFilter::Linear)
            .with_anisotropy(4)
    };
    [
        done(Texture2D::from_rgba8(SIDE, SIDE, tones.into_flattened())),
        done(Texture2D::from_linear_rgba8(
            SIDE,
            SIDE,
            leans.into_flattened(),
        )),
    ]
}

/// Herringbone, packed as the engine wants a detail map: threads that lean to one side in one
/// stripe and to the other in the next, one of the two a little lighter.
fn weave() -> Texture2D {
    /// Stripes to a tile, and threads across a stripe's height.
    const STRIPES: f32 = 10.0;
    const RIBS: f32 = 52.0;
    let n = THREADS as f32;
    let high = |i: f32, j: f32| {
        let (u, v) = (i.rem_euclid(n) / n * STRIPES, j.rem_euclid(n) / n);
        let (stripe, across) = (u.floor(), u.fract());
        let leans = if (stripe as u32).is_multiple_of(2) {
            across
        } else {
            1.0 - across
        };
        let rib = (0.5 + 0.5 * ((v * RIBS + leans * 5.0) * TAU).sin()).powf(0.7);
        // No two threads are equally thick.
        let slub = hash(j.rem_euclid(n) as i32 / 3, stripe as i32 + 5);
        let gap = line(across, 0.0, 0.05) + line(across, 1.0, 0.05);
        (rib * (0.75 + 0.25 * slub) - 0.5 * gap, stripe as u32 % 2)
    };
    let mut rgba = Vec::with_capacity((THREADS * THREADS * 4) as usize);
    for j in 0..THREADS {
        for i in 0..THREADS {
            let (x, y) = (i as f32, j as f32);
            let (h, stripe) = high(x, y);
            let fleck = hash((i + j * THREADS) as i32, 17);
            let light = if stripe == 0 { 9.0 } else { -9.0 };
            let grey = f32::from(DETAIL_NEUTRAL) + light + 46.0 * (h - 0.5) + 16.0 * (fleck - 0.5);
            let dx = high(x + 1.0, y).0 - high(x - 1.0, y).0;
            let dy = high(x, y + 1.0).0 - high(x, y - 1.0).0;
            let lean = Vec3::new(-dx * 0.55, -dy * 0.55, 1.0).normalize_or(Vec3::Z);
            let code = |k: f32| (f32::from(DETAIL_NEUTRAL) + k * 127.0).round() as u8;
            rgba.extend([
                grey.clamp(0.0, 255.0) as u8,
                code(lean.x),
                code(lean.y),
                255,
            ]);
        }
    }
    Texture2D::from_linear_rgba8(THREADS, THREADS, rgba)
        .with_wrap(TextureWrap::Repeat)
        .with_filter(TextureFilter::Linear)
        .with_anisotropy(8)
}

/// Every guest anywhere is cut from the same cloth.
static BOLT: LazyLock<[Texture2D; 3]> = LazyLock::new(|| {
    let [tones, leans] = sheet();
    [tones, leans, weave()]
});

/// What everything on a guest is of, white.
#[derive(Clone, Copy, Debug)]
pub(in crate::zones::guests) struct Wardrobe {
    pub wool: StandardMaterial,
    /// Of a gown: finer, with a sheen.
    pub silk: StandardMaterial,
    pub cotton: StandardMaterial,
    pub felt: StandardMaterial,
    /// Of a summer shirt: cotton that somebody has dyed.
    pub jersey: StandardMaterial,
    /// Of a blouson: thin, with a shine.
    pub nylon: StandardMaterial,
}

impl Wardrobe {
    /// What somebody in `style` has round the body, white.
    pub const fn of(&self, style: super::Style) -> StandardMaterial {
        match style {
            super::Style::Gown => self.silk,
            _ => self.wool,
        }
    }

    /// Gets it out for `scene`, which has the sheet and the weave only once.
    pub fn open(scene: &mut Scene) -> Self {
        let [tones, leans, weave] = BOLT.each_ref().map(|texture| {
            let there = (scene.textures().iter())
                .position(|other| other.content_id() == texture.content_id());
            match there {
                Some(index) => TextureId::from_raw(index as u32),
                None => scene.add_texture(texture.clone()),
            }
        });
        let of = |hex: u32, roughness: f32, albedo: f32, normal: f32| {
            let detail = DetailMap::new(weave)
                .with_uv_scale(SHEET / TILE, SHEET / TILE)
                .with_albedo_strength(albedo)
                .with_normal_strength(normal);
            plain(hex, roughness, 0.0)
                .with_albedo_map(tones)
                .with_normal_map(leans)
                .with_uv_scale(1.0 / SHEET, 1.0 / SHEET)
                .with_detail_map(detail)
                .with_double_sided(true)
        };
        Self {
            wool: of(0xffffff, 0.88, 1.0, 0.8).with_sheen(0.10, 0.55, 0xc8c4bc),
            silk: of(0xffffff, 0.52, 0.22, 0.25).with_sheen(0.22, 0.35, 0xe0dcd8),
            cotton: of(COTTON, 0.86, 0.12, 0.3),
            jersey: of(0xffffff, 0.88, 0.10, 0.25),
            nylon: of(0xffffff, 0.40, 0.05, 0.1).with_sheen(0.25, 0.4, 0xf0ece8),
            // Felt has a nap that catches the light round its edge, or a dark hat is lost before a
            // dark wall.
            felt: of(0xffffff, 0.86, 0.20, 0.2)
                .with_sheen(0.45, 0.35, 0xb8b4ac)
                .with_rim(0.10),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_piece_lies_on_another_or_over_the_edge_of_the_sheet() {
        for (k, a) in ALL.iter().enumerate() {
            assert!(
                a.at.0 + a.size.0 <= SHEET && a.at.1 + a.size.1 <= SHEET,
                "{a:?}"
            );
            for b in &ALL[k + 1..] {
                let apart = |a: (f32, f32), b: (f32, f32)| a.0 >= b.1 + 0.03 || b.0 >= a.1 + 0.03;
                let span = |at: f32, size: f32| (at, at + size);
                assert!(
                    apart(span(a.at.0, a.size.0), span(b.at.0, b.size.0))
                        || apart(span(a.at.1, a.size.1), span(b.at.1, b.size.1)),
                    "{a:?} and {b:?}"
                );
            }
        }
    }

    #[test]
    fn cloth_is_neither_black_nor_burnt_anywhere() {
        for piece in ALL {
            for k in 0..900_u32 {
                let (x, y) = ((k % 30) as f32 / 29.0, (k / 30) as f32 / 29.0);
                let tone = piece.cut.tone(x * piece.size.0, y * piece.size.1);
                assert!((0.1..1.12).contains(&tone), "{piece:?} at {x} {y}: {tone}");
            }
        }
    }

    #[test]
    fn the_weave_neither_darkens_nor_lightens() {
        let weave = weave();
        let texels = weave.rgba().as_chunks::<4>().0;
        let mean = texels.iter().map(|t| f32::from(t[0])).sum::<f32>() / texels.len() as f32;
        assert!((mean - f32::from(DETAIL_NEUTRAL)).abs() < 6.0, "{mean}");
    }

    #[test]
    fn a_scene_has_the_cloth_only_once() {
        let mut scene = Scene::new();
        let first = Wardrobe::open(&mut scene);
        let count = scene.textures().len();
        assert_eq!(first.wool, Wardrobe::open(&mut scene).wool);
        assert_eq!(scene.textures().len(), count);
    }
}
