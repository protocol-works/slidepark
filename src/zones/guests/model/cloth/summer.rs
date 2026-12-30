//! The cloth of August 1988, on a sheet of its own. Loose cloth lies flat but where somebody would
//! bend or where something pulls at it: folds run down askew from the shoulder and out from between
//! the legs, gather in the crook of an elbow, behind a knee, over a band and over a hem, and no two
//! are alike. Most of that is in the way the cloth leans; the broadest of it is in the shape as well
//! ([`Piece::lies`]).

use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

use relic::prelude::*;

use super::{Piece, hung, line, noise, piece, smooth, weave};
use crate::interact::kit::plain;

/// How much deeper the broad folds are cut than they are drawn: nobody fills these clothes.
const DEEP: f32 = 1.5;
/// The sheet in metres, and its texels to a metre.
const SHEET: (f32, f32) = (2.62, 1.96);
const FINE: f32 = 568.0;

/// What a piece is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    Jersey,
    Blouson,
    Hips,
    /// Of a leg of trousers down to the knee, and from there.
    Denim,
    Shank,
    /// Of a sleeve down to the elbow, and from there.
    Upper,
    Forearm,
    /// Of what one sees up a sleeve or down a neck: from its edge in.
    Within,
    /// Of a trainer, and of a sock.
    Trainer,
    Sock,
}

const fn of(cut: Cut, at: (f32, f32), size: (f32, f32)) -> Piece {
    piece(super::Cut::Summer(cut), at, size)
}

/// A shirt and a blouson from [`HEM`] up.
pub const JERSEY: Piece = of(Cut::Jersey, (0.0, 0.0), (1.28, 0.74));
pub const BLOUSON: Piece = of(Cut::Blouson, (1.32, 0.0), (1.28, 0.74));
/// How far it is round a sleeve, and where the crook of the arm is.
pub const ARM: f32 = 0.47;
const CROOK: f32 = ARM * 0.75;
/// Halves of limbs, from the top of the round end down. They are sewn at the sides: a quarter of the
/// way across is what is behind, and three quarters are what is in front.
pub const DENIM: Piece = of(Cut::Denim, (0.0, 0.78), (0.6, 0.6));
pub const SHANK: Piece = of(Cut::Shank, (0.64, 0.78), (0.5, 0.54));
pub const UPPER: Piece = of(Cut::Upper, (1.18, 0.78), (0.5, 0.42));
pub const FOREARM: Piece = of(Cut::Forearm, (1.72, 0.78), (0.5, 0.42));
pub const WITHIN: Piece = of(Cut::Within, (2.26, 0.78), (0.34, 0.4));
/// The seat of trousers, from the waist down.
pub const HIPS: Piece = of(Cut::Hips, (0.0, 1.42), (0.66, 0.36));
pub const TRAINER: Piece = of(Cut::Trainer, (0.70, 1.42), (0.5, 0.5));
pub const SOCK: Piece = of(Cut::Sock, (1.24, 1.42), (0.42, 0.42));
/// How high over the floor the two that go round the body begin.
pub const HEM: f32 = 0.84;

const ALL: [Piece; 10] = [
    JERSEY, BLOUSON, DENIM, SHANK, UPPER, FOREARM, WITHIN, HIPS, TRAINER, SOCK,
];

impl Piece {
    /// How far the cloth stands out at `(x, y)` metres of this piece, in metres, if it is one of
    /// that summer: its broad folds, for the shape of it.
    pub fn lies(&self, x: f32, y: f32) -> f32 {
        match self.cut {
            // A shirt hangs on nobody even more than the rest does.
            super::Cut::Summer(Cut::Jersey) => 2.1 * Cut::Jersey.broad(x, y) * Cut::Jersey.taut(x, y),
            super::Cut::Summer(cut) => DEEP * cut.broad(x, y) * cut.taut(x, y),
            _ => 0.0,
        }
    }
}

/// Folds as high as `1.0` on cloth that is flat between them: they run along `(dx, dy)`, `close` of
/// them to a metre, each a few times as long as it is broad.
fn folds(x: f32, y: f32, (dx, dy): (f32, f32), close: f32, salt: i32) -> f32 {
    let length = dx.hypot(dy);
    let (dx, dy) = (dx / length, dy / length);
    let (along, across) = (x * dx + y * dy, y * dx - x * dy);
    // They bend, and some are closer to the next than others.
    let across = across + 0.016 * noise(along * 9.0, across * 7.0, salt + 100);
    let high = noise(along * close * 0.22, across * close, salt);
    smooth(-0.15, 0.55, high)
}

/// Where a joint bends: folds fan out from its middle to both sides.
fn fan(x: f32, y: f32, (cx, cy): (f32, f32), close: f32, salt: i32) -> f32 {
    let off = x - cx;
    // Drawn together in the crook, apart on the other side.
    let y = cy + (y - cy) / (1.0 + 26.0 * off * off);
    folds(x, y, (1.0, 0.10), close, salt)
}

/// The same where two run towards one another at `x == cx`, and pass over into one another there.
fn vee(x: f32, y: f32, cx: f32, (dx, dy): (f32, f32), close: f32, salt: i32) -> f32 {
    let k = smooth(-0.045, 0.045, x - cx);
    let side = |dx: f32, salt: i32| folds(x, y, (dx, dy), close, salt);
    match k {
        0.0 => side(dx, salt),
        1.0 => side(-dx, salt + 1),
        k => side(dx, salt) * (1.0 - k) + side(-dx, salt + 1) * k,
    }
}

/// How cloth that nobody irons lies between its folds: soft valleys that run any way, and a sharper
/// crease here and there.
fn rumpled(x: f32, y: f32, salt: i32) -> f32 {
    let bend = |s: i32| 0.35 * noise(x * 11.0, y * 11.0, salt + s);
    // More across than along: cloth hangs.
    let (x, y) = (x + y * 0.35, y - x * 0.25);
    let soft = noise(x * 17.0 + bend(1), y * 7.0 + bend(2), salt + 3);
    let line = 1.0 - noise(x * 19.0 + bend(4), y * 14.0 + bend(5), salt + 6).abs() * 2.6;
    0.85 * soft + 0.16 * line.max(0.0).powf(1.2)
}

/// Nothing at either edge of cloth that is `wide`, where it meets itself.
fn closed(x: f32, wide: f32) -> f32 {
    smooth(0.0, 0.045, x) * smooth(wide, wide - 0.045, x)
}

/// How unevenly a twill has been dyed and washed: patches, and threads that run down it.
fn dyed(x: f32, y: f32, salt: i32) -> f32 {
    0.05 * noise(x * 12.0, y * 5.0, salt)
        + 0.10 * noise(x * 230.0, y * 14.0, salt + 1)
        + 0.06 * noise(x * 90.0, y * 260.0, salt + 2)
}

/// A line of stitches at `at`, and the small puckers it draws.
fn stitched(x: f32, along: f32, at: f32) -> f32 {
    line(x, at, 0.0022) * (0.45 + 0.55 * smooth(-0.2, 0.2, (along * TAU * 180.0).sin()))
}

impl Cut {
    /// The broad folds, in metres.
    fn broad(self, x: f32, y: f32) -> f32 {
        // What pulls down and in from under both arms, a quarter of the way round to either side.
        let drags = |salt: i32| {
            let under = |at: f32, salt: i32| {
                let near = line(x, at, 0.17) * line(y + HEM, 1.18, 0.14);
                if near < 0.02 {
                    return 0.0;
                }
                near * vee(x, y, at, (-0.75, -1.0), 19.0, salt)
            };
            under(0.05 * TAU, salt) + under(0.15 * TAU, salt + 5)
        };
        let round = 0.2 * TAU;
        match self {
            Self::Within | Self::Trainer | Self::Sock => 0.0,
            Self::Jersey => {
                // It hangs from the shoulders, and is a little too long.
                closed(x, round)
                    * (0.0070 * folds(x, y, (0.14, 1.0), 9.0, 34) * smooth(0.50, 0.16, y)
                        + 0.0062 * drags(31)
                        + 0.0036 * folds(x, y, (1.0, 0.25), 17.0, 35) * line(y, 0.17, 0.08))
            }
            Self::Blouson => {
                // Thin stuff that is held in below and falls over that.
                closed(x, round)
                    * (0.0075 * folds(x, y, (0.35, 1.0), 13.0, 36) * line(y, 0.17, 0.09)
                        + 0.0060 * folds(x, y, (1.0, 0.3), 17.0, 40) * line(y, 0.24, 0.07)
                        + 0.0078 * drags(37)
                        + 0.0036 * folds(x, y, (0.2, 1.0), 10.0, 41) * line(y, 0.48, 0.10))
            }
            // Out from between the legs, round to the sides.
            Self::Hips => {
                let between = vee(x, y, 0.33, (1.0, 0.5), 20.0, 39);
                0.0045 * closed(x, 0.66) * between * smooth(0.08, 0.20, y)
            }
            Self::Denim => {
                let hip = vee(x, y, 0.45, (1.0, 0.55), 19.0, 33);
                let behind = 0.25 + 0.75 * line(x, 0.15, 0.13);
                let knee = behind * fan(x, y, (0.15, 0.47), 25.0, 42);
                closed(x, 0.60)
                    * (0.0078 * hip * line(y, 0.17, 0.08)
                        + 0.0070 * knee * line(y, 0.43, 0.05)
                        + 0.0034 * folds(x, y, (0.25, 1.0), 9.0, 44) * line(y, 0.30, 0.09))
            }
            Self::Shank => {
                // A leg that is a little too long breaks over the shoe.
                let behind = 0.25 + 0.75 * line(x, 0.125, 0.11);
                let knee = behind * fan(x, y, (0.125, 0.10), 25.0, 45);
                let breaks = folds(x, y, (1.0, 0.24), 21.0, 47);
                closed(x, 0.50)
                    * (0.0070 * knee * line(y, 0.13, 0.045)
                        + 0.0088 * breaks * line(y, 0.375, 0.055) * smooth(0.447, 0.43, y)
                        + 0.0040 * folds(x, y, (0.2, 1.0), 9.0, 48) * line(y, 0.25, 0.08))
            }
            Self::Upper => {
                // From the seam down askew to either side, and close together in the crook.
                let crook = 0.3 + 0.7 * line(x, CROOK, 0.12);
                closed(x, ARM)
                    * (0.0070 * vee(x, y, CROOK, (0.55, 1.0), 17.0, 49) * line(y, 0.14, 0.075)
                        + 0.0070 * crook * fan(x, y, (CROOK, 0.34), 26.0, 50) * line(y, 0.30, 0.05))
            }
            Self::Forearm => {
                let crook = 0.3 + 0.7 * line(x, CROOK, 0.12);
                closed(x, ARM)
                    * (0.0066 * crook * fan(x, y, (CROOK, 0.06), 26.0, 51) * line(y, 0.10, 0.045)
                        + 0.0072 * folds(x, y, (1.0, 0.35), 20.0, 53) * line(y, 0.225, 0.045)
                        + 0.0034 * folds(x, y, (0.3, 1.0), 12.0, 54) * line(y, 0.16, 0.06))
            }
        }
    }

    /// How much of its folds cloth keeps: over a knee-cap, where both halves of a leg meet, it is taut.
    fn taut(self, x: f32, y: f32) -> f32 {
        let (front, knee) = match self {
            Self::Denim => (0.45, 0.47),
            Self::Shank => (0.375, 0.10),
            _ => return 1.0,
        };
        1.0 - (-((y - knee) / 0.075).powi(4)).exp() * line(x, front, 0.13)
    }

    /// How high the cloth lies at `(x, y)`, with all its small folds, in metres.
    pub fn height(self, x: f32, y: f32) -> f32 {
        let a = x / 0.2;
        let pucker = |across: f32, along: f32, at: f32| {
            0.0010 * line(across, at, 0.012) * noise(along * 95.0, at * 7.0, 60)
                - 0.0011 * line(across, at, 0.0024)
        };
        let (rough, wide) = match self {
            Self::Within | Self::Trainer | Self::Sock => (0.0, 1.0),
            Self::Jersey => (0.0060, 0.2 * TAU),
            Self::Blouson => (0.0070, 0.2 * TAU),
            Self::Hips => (0.0016, 0.66),
            Self::Denim => (0.0046, 0.60),
            Self::Shank => (0.0046, 0.50),
            Self::Upper | Self::Forearm => (0.0056, ARM),
        };
        self.broad(x, y) * 1.9 * self.taut(x, y)
            + rough * closed(x, wide) * self.taut(x, y) * rumpled(x, y, 70)
            + match self {
                Self::Within => 0.0,
                Self::Jersey => {
                    0.0010 * noise(x * 30.0, y * 30.0, 38) + pucker(y, x, 0.065)
                        - 0.0010 * (line(a, PI * 0.5, 0.02) + line(a, PI * 1.5, 0.02))
                }
                Self::Blouson => {
                    let gathers = (a * 26.0 + 2.4 * noise(a * 3.0, (y + HEM) * 9.0, 32)).sin();
                    0.0024 * gathers * smooth(0.21, 0.13, y)
                        + pucker(x, y, 0.012)
                        + pucker(x, y, 1.245)
                }
                Self::Hips => 0.0006 * noise(x * 40.0, y * 40.0, 39),
                Self::Denim => {
                    // Whiskers over the lap, where it has been sat in for years.
                    let whiskers = folds(x, y, (1.0, (x - 0.45) * 1.6), 46.0, 55);
                    0.0014 * whiskers * line(x, 0.45, 0.08) * line(y, 0.17, 0.05)
                        + pucker(x, y, 0.004)
                        + pucker(x, y, 0.30)
                }
                Self::Shank => {
                    pucker(x, y, 0.004)
                        + pucker(x, y, 0.25)
                        + 0.0020 * smooth(0.443, 0.446, y)
                        + pucker(y, x, 0.472)
                }
                Self::Upper => pucker(y, x, 0.346) + pucker(x, y, 0.004) + pucker(x, y, 0.466),
                Self::Forearm => {
                    let gathers = (x * 190.0 + 1.8 * noise(x * 20.0, y * 14.0, 52)).sin();
                    0.0016 * gathers * smooth(0.245, 0.270, y)
                        + pucker(y, x, 0.288)
                        + pucker(x, y, 0.004)
                        + pucker(x, y, 0.466)
                }
                Self::Trainer => {
                    // Leather that has been bent across the toes, and a stitched edge.
                    0.0010 * folds(x, y, (1.0, 0.1), 80.0, 56) * line(y, 0.22, 0.05)
                        + pucker(x, y, 0.06)
                        + pucker(x, y, 0.24)
                }
                Self::Sock => 0.0012 * (x * TAU * 130.0).sin(),
            }
    }

    /// How much light there is on it, `1.0` for all of it, but for what the folds take.
    pub fn tone(self, x: f32, y: f32) -> f32 {
        let dark = |by: f32| 1.0 - by.clamp(0.0, 1.0);
        let a = x / 0.2;
        let side = a.sin().abs().powi(3);
        let beneath = |y: f32| {
            dark(0.34 * side * smooth(0.95, 1.2, y) * dark(smooth(1.32, 1.42, y)))
                * (0.97 + 0.03 * noise(x * 6.0, y * 6.0, 61))
        };
        match self {
            // Half as light as outside at its edge, and three centimetres in a tenth.
            Self::Within => 0.055 + 0.44 * (-y / 0.013).exp(),
            Self::Jersey => {
                // Under the arms, two seams, and a hem with two rows of stitches.
                let seams = line(a, PI * 0.5, 0.02) + line(a, PI * 1.5, 0.02);
                let hem = stitched(y, x, 0.062) + stitched(y, x, 0.070);
                beneath(y + HEM) * dark(0.35 * seams) * dark(0.40 * hem)
            }
            Self::Blouson => {
                // A zip up the front with its tape, two slanting pockets with a piped edge.
                let zip = line(a, 0.0, 0.022) + line(a, TAU, 0.022);
                let teeth = 0.6 + 0.4 * (y * TAU * 260.0).sin();
                let tape = line(a, 0.075, 0.012) + line(a, TAU - 0.075, 0.012);
                let high = y + HEM;
                let pocket = |at: f32| {
                    let slant = (a - at) - (high - 1.06) * 1.6 * (PI - at).signum();
                    line(slant, 0.0, 0.026) * smooth(0.98, 1.0, high) * smooth(1.14, 1.12, high)
                };
                beneath(high)
                    * dark(0.72 * zip * teeth)
                    * dark(0.35 * tape)
                    * dark(0.62 * (pocket(0.85) + pocket(TAU - 0.85)))
                    * dark(0.30 * smooth(0.14, 0.11, y))
            }
            Self::Hips => {
                // From the middle of the front round to it again: a fly and four pockets, stitched.
                let round = (x / 0.66).fract();
                let front = line(round, 0.0, 0.010) + line(round, 1.0, 0.010);
                let hip = |at: f32| line(round - at, 0.10 * (y - 0.12), 0.006);
                let seat = |at: f32| {
                    let inside = (round - at).abs();
                    let edge = line(inside, 0.075, 0.005) * smooth(0.21, 0.20, y);
                    let brim = line(y, 0.09, 0.004) * smooth(0.078, 0.074, inside);
                    (edge + brim) * smooth(0.085, 0.09, y)
                };
                0.92 * dark(0.45 * front * smooth(0.20, 0.17, y))
                    * dark(0.45 * (hip(0.14) + hip(0.86)))
                    * dark(0.40 * (seat(0.38) + seat(0.62)))
                    * dark(0.50 * line(y, 0.035, 0.003))
                    * dark(0.30 * smooth(0.18, 0.32, y))
            }
            Self::Denim => {
                // Paler on top of the leg, where it is worn, and a felled seam down each side.
                let worn = line(y, 0.45, 0.20) * line(x, 0.45, 0.09);
                let whiskers = folds(x, y, (1.0, (x - 0.45) * 1.6), 46.0, 55);
                let faded = whiskers * line(x, 0.45, 0.08) * line(y, 0.17, 0.05);
                let seam = |at: f32| line(x, at, 0.003) + 0.6 * stitched(x, y, at + 0.009);
                (0.62 + 0.30 * worn + 0.16 * faded + dyed(x, y, 62))
                    * dark(0.45 * (seam(0.003) + seam(0.30)))
            }
            Self::Shank => {
                let worn = line(y, 0.08, 0.17) * line(x, 0.375, 0.075);
                let seam = |at: f32| line(x, at, 0.003) + 0.6 * stitched(x, y, at + 0.009);
                // The hem is turned up once: one sees the paler inside of the cloth.
                let turned = smooth(0.443, 0.446, y);
                (0.62 + 0.30 * worn + 0.24 * turned + dyed(x, y, 63))
                    * dark(0.45 * (seam(0.003) + seam(0.25)))
                    * dark(0.55 * line(y, 0.443, 0.004))
                    * dark(0.40 * stitched(y, x, 0.472))
            }
            Self::Upper => {
                let seam = line(x, 0.002, 0.004) + line(x, 0.468, 0.004);
                dark(0.40 * seam) * dark(0.45 * line(y, 0.346, 0.003))
            }
            Self::Forearm => {
                let seam = line(x, 0.002, 0.004) + line(x, 0.468, 0.004);
                dark(0.40 * seam)
                    * dark(0.45 * line(y, 0.288, 0.003))
                    * dark(0.25 * smooth(0.02, 0.06, y) * smooth(0.10, 0.07, y))
            }
            Self::Trainer => {
                // Three stripes on either side, a toe cap, and grooves round the sole.
                let across = (x - 0.15).abs();
                let slant = (y - 0.13 - across * 0.35) / 0.022;
                let on = smooth(0.062, 0.068, across) * smooth(0.135, 0.128, across);
                let stripe = smooth(0.30, 0.24, (slant.fract() - 0.5).abs());
                let stripes = on * stripe * f32::from((0.0..3.0).contains(&slant));
                let sole = f32::from(y > 0.36);
                let grooves = line(y, 0.395, 0.003) + line(y, 0.41, 0.003) + line(y, 0.448, 0.003);
                (0.95 + 0.05 * noise(x * 9.0, y * 9.0, 64))
                    * dark(0.62 * stripes)
                    * dark(0.35 * stitched(x, y, 0.06) + 0.35 * stitched(x, y, 0.24))
                    * dark(0.40 * line(y, 0.235, 0.003) * (1.0 - sole))
                    * dark(0.45 * sole * grooves + 0.10 * sole)
            }
            Self::Sock => 0.92 - 0.18 * smooth(0.12, 0.38, y),
        }
    }
}

/// How light it is all over the sheet, and which way it leans.
fn sheet() -> [Texture2D; 2] {
    let (wide, high) = ((SHEET.0 * FINE) as usize, (SHEET.1 * FINE) as usize);
    let mut tones = vec![[190_u8, 190, 190, 255]; wide * high];
    let mut leans = vec![[128_u8, 128, 255, 255]; wide * high];
    let step = 1.0 / FINE;
    // How far to either side a texel looks to know that it lies in a fold: a centimetre.
    const REACH: usize = 7;
    // A few texels beyond its edge, for when it is seen from far off.
    const BEYOND: usize = 6;
    for piece in ALL {
        let super::Cut::Summer(cut) = piece.cut else {
            continue;
        };
        let span = |at: f32, size: f32, most: usize| {
            let from = ((at * FINE) as usize).saturating_sub(BEYOND);
            (from, (((at + size) * FINE) as usize + BEYOND).min(most))
        };
        let (i0, i1) = span(piece.at.0, piece.size.0, wide);
        let (j0, j1) = span(piece.at.1, piece.size.1, high);
        let (w, h) = (i1 - i0, j1 - j0);
        let place = |i: usize, j: usize| {
            (
                ((i + i0) as f32 + 0.5) * step - piece.at.0,
                ((j + j0) as f32 + 0.5) * step - piece.at.1,
            )
        };
        let mut lies = Vec::with_capacity(w * h);
        for j in 0..h {
            for i in 0..w {
                let (x, y) = place(i, j);
                lies.push(cut.height(x, y));
            }
        }
        let at = |i: usize, j: usize| lies[j.min(h - 1) * w + i.min(w - 1)];
        for j in 0..h {
            for i in 0..w {
                let (x, y) = place(i, j);
                let here = at(i, j);
                let (left, up) = (i.saturating_sub(1), j.saturating_sub(1));
                let slope = Vec2::new(at(i + 1, j) - at(left, j), at(i, j + 1) - at(i, up));
                let lean = (-slope / (2.0 * step)).extend(1.0).normalize_or(Vec3::Z);
                let (left, up) = (i.saturating_sub(REACH), j.saturating_sub(REACH));
                let about = at(i + REACH, j) + at(left, j) + at(i, j + REACH) + at(i, up);
                let sunk = (about * 0.25 - here) / 0.0020;
                let shade = 1.0 - 0.52 * sunk.clamp(-0.3, 1.0);
                let tone = (cut.tone(x, y) * shade).clamp(0.0, 1.0);
                let byte = (tone.powf(1.0 / 2.2) * 255.0).round() as u8;
                let code = |k: f32| ((k * 0.5 + 0.5) * 255.0).round() as u8;
                let texel = (j + j0) * wide + i + i0;
                tones[texel] = [byte, byte, byte, 255];
                leans[texel] = [code(lean.x), code(lean.y), code(lean.z), 255];
            }
        }
    }
    let done = |texture: Texture2D| {
        texture
            .with_wrap(TextureWrap::Repeat)
            .with_filter(TextureFilter::Linear)
            .with_anisotropy(8)
    };
    let size = (wide as u32, high as u32);
    [
        done(Texture2D::from_rgba8(
            size.0,
            size.1,
            tones.into_flattened(),
        )),
        done(Texture2D::from_linear_rgba8(
            size.0,
            size.1,
            leans.into_flattened(),
        )),
    ]
}

/// The sheet and the three weaves, which every guest of that summer shares.
static BOLT: LazyLock<[Texture2D; 5]> = LazyLock::new(|| {
    let [tones, leans] = sheet();
    [
        tones,
        leans,
        weave::twill(),
        weave::knit(),
        weave::crumple(),
    ]
});

/// What the clothes of that summer are of, white.
#[derive(Clone, Copy, Debug)]
pub(in crate::zones::guests) struct Summer {
    /// Cotton jersey: shirts, socks, bands.
    pub jersey: StandardMaterial,
    /// Thin nylon, that is all small creases and shines on the edges of them.
    pub nylon: StandardMaterial,
    /// A twill, blue or whatever it was dyed.
    pub denim: StandardMaterial,
    /// The leather of trainers.
    pub leather: StandardMaterial,
    /// What a print is seen to be woven like.
    pub thread: TextureId,
}

impl Summer {
    /// Gets it out for `scene`.
    pub fn open(scene: &mut Scene) -> Self {
        let [tones, leans, twill, knit, crumple] = BOLT.each_ref().map(|cloth| hung(scene, cloth));
        // `tile` is how large one of the weave is, in metres.
        let of = |weave, tile: f32, roughness: f32, albedo: f32, normal: f32| {
            let detail = DetailMap::new(weave)
                .with_uv_scale(SHEET.0 / tile, SHEET.1 / tile)
                .with_albedo_strength(albedo)
                .with_normal_strength(normal);
            plain(0xffffff, roughness, 0.0)
                .with_albedo_map(tones)
                .with_normal_map(leans)
                .with_uv_scale(1.0 / SHEET.0, 1.0 / SHEET.1)
                .with_detail_map(detail)
                .with_double_sided(true)
        };
        Self {
            jersey: of(knit, 0.030, 0.94, 0.8, 0.7).with_sheen(0.12, 0.7, 0xe8e4dc),
            nylon: of(crumple, 0.34, 0.46, 0.5, 0.42).with_sheen(0.18, 0.35, 0xffffff),
            denim: of(twill, 0.026, 0.93, 1.0, 0.8),
            leather: of(crumple, 0.10, 0.50, 0.2, 0.25),
            thread: twill,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_piece_of_that_summer_lies_on_another() {
        for (k, a) in ALL.iter().enumerate() {
            assert!(
                a.at.0 + a.size.0 <= SHEET.0 && a.at.1 + a.size.1 <= SHEET.1,
                "{a:?}"
            );
            for b in &ALL[k + 1..] {
                let apart = |a: f32, b: f32, c: f32, d: f32| a + b + 0.02 <= c || c + d + 0.02 <= a;
                assert!(
                    apart(a.at.0, a.size.0, b.at.0, b.size.0)
                        || apart(a.at.1, a.size.1, b.at.1, b.size.1),
                    "{a:?} and {b:?}"
                );
            }
        }
    }

    #[test]
    fn no_fold_is_deeper_than_a_sleeve_is_loose() {
        for piece in ALL {
            for k in 0..2500_u32 {
                let (x, y) = ((k % 50) as f32 / 49.0, (k / 50) as f32 / 49.0);
                let lies = piece.lies(x * piece.size.0, y * piece.size.1);
                assert!((0.0..0.034).contains(&lies), "{piece:?} at {x} {y}: {lies}");
            }
        }
    }
}
