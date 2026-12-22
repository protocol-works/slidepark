//! The pieces of the sheet that the clothes of August 1988 are cut from. Loose cloth lies flat but
//! where somebody would bend: folds run down askew from the shoulder and out from the hip, gather in
//! the crook of an elbow, behind a knee and over a hem, and no two are alike. They are here, in the
//! light on the cloth and the way it leans, and hardly in the shape of it.

use std::f32::consts::{PI, TAU};

use super::{Piece, line, noise, piece, smooth};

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
    /// Of what one sees up a sleeve: from its edge in.
    Within,
}

/// A shirt and a blouson from [`HEM`] up.
pub const JERSEY: Piece = piece(super::Cut::Summer(Cut::Jersey), (0.0, 3.24), (1.28, 0.74));
pub const BLOUSON: Piece = piece(super::Cut::Summer(Cut::Blouson), (1.32, 3.24), (1.28, 0.74));
/// The seat of trousers, from the waist down.
pub const HIPS: Piece = piece(super::Cut::Summer(Cut::Hips), (3.3, 3.24), (0.66, 0.36));
/// Halves of limbs, from the top of the round end down. The middle of each is what is in front.
pub const DENIM: Piece = piece(super::Cut::Summer(Cut::Denim), (2.64, 3.24), (0.6, 0.6));
pub const UPPER: Piece = piece(super::Cut::Summer(Cut::Upper), (1.70, 2.66), (0.5, 0.42));
pub const FOREARM: Piece = piece(super::Cut::Summer(Cut::Forearm), (2.24, 2.66), (0.5, 0.42));
pub const SHANK: Piece = piece(super::Cut::Summer(Cut::Shank), (2.78, 2.66), (0.5, 0.54));
pub const WITHIN: Piece = piece(super::Cut::Summer(Cut::Within), (0.0, 2.82), (0.5, 0.3));
/// How high over the floor the two that go round the body begin.
pub const HEM: f32 = 0.84;

/// Folds as high as `1.0` on cloth that is flat between them: they run along `(dx, dy)`, `close` of
/// them to a metre, each as long as a few of them are broad.
fn folds(x: f32, y: f32, (dx, dy): (f32, f32), close: f32, salt: i32) -> f32 {
    let length = dx.hypot(dy);
    let (dx, dy) = (dx / length, dy / length);
    let (along, across) = (x * dx + y * dy, y * dx - x * dy);
    // They bend, and some are closer to the next than others.
    let across = across + 0.014 * noise(along * 9.0, across * 7.0, salt + 100);
    let high = noise(along * close * 0.22, across * close, salt);
    smooth(0.0, 0.60, high)
}

/// Where a joint bends, `1.0` at its middle: folds fan out from there to both sides.
fn fan(x: f32, y: f32, (cx, cy): (f32, f32), close: f32, salt: i32) -> f32 {
    let off = x - cx;
    // Drawn together in the crook, apart on the other side.
    let y = cy + (y - cy) / (1.0 + 26.0 * off * off);
    folds(x, y, (1.0, 0.10), close, salt)
}

impl Cut {
    /// See [`super::Cut::tone`].
    pub fn tone(self, x: f32, y: f32) -> f32 {
        let dark = |by: f32| 1.0 - by.clamp(0.0, 1.0);
        let a = x / 0.2;
        let side = a.sin().abs().powi(3);
        // It is darker beside a fold than on it.
        let deep = |by: f32, most: f32| dark(by * (1.0 - self.height(x, y) / most).clamp(0.0, 1.0));
        match self {
            Self::Within => 0.04 + 0.42 * (-y / 0.022).exp(),
            Self::Jersey => {
                // Under the arms, and a hem and two seams.
                let shade = deep(0.10, 0.004);
                let y = y + HEM;
                let beneath = side * smooth(0.95, 1.2, y) * dark(smooth(1.32, 1.42, y));
                let seams = line(a, PI * 0.5, 0.03) + line(a, PI * 1.5, 0.03);
                shade
                    * dark(0.30 * beneath)
                    * dark(0.25 * seams)
                    * dark(0.35 * line(y, 0.905, 0.004))
            }
            Self::Blouson => {
                let shade = deep(0.20, 0.005);
                let y = y + HEM;
                let beneath = side * smooth(0.95, 1.2, y) * dark(smooth(1.32, 1.42, y));
                // A zip up the front, two slanting pockets, and it is gathered over the band.
                let zip = line(a, 0.0, 0.035) + line(a, TAU, 0.035);
                let pocket = |at: f32| {
                    let slant = (a - at) - (y - 1.06) * 1.6 * (PI - at).signum();
                    line(slant, 0.0, 0.03) * smooth(0.98, 1.0, y) * smooth(1.14, 1.12, y)
                };
                let gathers = 0.5 + 0.5 * (a * 26.0 + 2.0 * noise(a * 3.0, y * 9.0, 32)).sin();
                shade
                    * dark(0.30 * beneath)
                    * dark(0.55 * zip)
                    * dark(0.5 * (pocket(0.85) + pocket(TAU - 0.85)))
                    * dark(0.28 * gathers * smooth(1.04, 0.96, y))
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
                deep(0.16, 0.004)
                    * dark(0.35 * front * smooth(0.20, 0.17, y))
                    * dark(0.35 * (hip(0.14) + hip(0.86)))
                    * dark(0.30 * (seat(0.38) + seat(0.62)))
                    * dark(0.45 * line(y, 0.035, 0.004))
                    * dark(0.25 * smooth(0.18, 0.32, y))
            }
            Self::Denim => {
                // Paler on top of the leg, where it is worn, and a seam down each side.
                let worn = line(y, 0.34, 0.16) * line(x, 0.30, 0.10);
                deep(0.20, 0.005)
                    * dark(0.16 - 0.16 * worn)
                    * dark(0.32 * (line(x, 0.15, 0.004) + line(x, 0.45, 0.004)))
            }
            Self::Shank => {
                let worn = line(y, 0.06, 0.07) * line(x, 0.25, 0.08);
                deep(0.20, 0.005)
                    * dark(0.16 - 0.16 * worn)
                    * dark(0.32 * (line(x, 0.125, 0.004) + line(x, 0.375, 0.004)))
                    // The hem, turned up once and stitched.
                    * dark(0.40 * line(y, 0.445, 0.005))
                    * dark(0.18 * line(y, 0.472, 0.003))
            }
            Self::Upper => {
                // A seam along the arm behind, and the edge it is sewn to the lower half with.
                deep(0.18, 0.005)
                    * dark(0.30 * line(y, 0.348, 0.004))
                    * dark(0.25 * (line(x, 0.0, 0.006) + line(x, 0.47, 0.006)))
            }
            Self::Forearm => {
                let gathers = 0.5 + 0.5 * (x * 190.0 + 1.6 * noise(x * 20.0, y * 14.0, 52)).sin();
                deep(0.18, 0.005)
                    * dark(0.25 * (line(x, 0.0, 0.006) + line(x, 0.47, 0.006)))
                    * dark(0.30 * gathers * smooth(0.235, 0.275, y))
                    * dark(0.35 * line(y, 0.288, 0.004))
            }
        }
    }

    /// See [`super::Cut::height`].
    pub fn height(self, x: f32, y: f32) -> f32 {
        let a = x / 0.2;
        // What pulls down and in from under both arms: `turn` is how far round from the nearer one.
        let drags = |y: f32, salt: i32| {
            let turn = (a / PI).fract() - 0.5;
            let askew = if turn < 0.0 { -0.75 } else { 0.75 };
            let near = line(turn, 0.0, 0.26) * line(y, 1.20, 0.12);
            near * folds(x, y, (askew, -1.0), 26.0, salt)
        };
        match self {
            Self::Within => 0.0,
            Self::Jersey => {
                // It hangs from the shoulders, and is a little too long.
                0.0050 * folds(x, y, (0.12, 1.0), 9.0, 34) * smooth(0.46, 0.20, y)
                    + 0.0050 * drags(y + HEM, 31)
                    + 0.0014 * folds(x, y, (1.0, 0.2), 24.0, 35) * smooth(0.22, 0.10, y)
            }
            Self::Blouson => {
                // Thin stuff that is held in below and falls over that.
                let gathers = (a * 26.0 + 2.0 * noise(a * 3.0, (y + HEM) * 9.0, 32)).sin();
                0.0022 * gathers * smooth(0.24, 0.12, y)
                    + 0.0052 * folds(x, y, (1.0, 0.25), 22.0, 36) * line(y, 0.19, 0.07)
                    + 0.0058 * drags(y + HEM, 37)
                    + 0.0010 * noise(a * 9.0, y * 17.0, 38)
            }
            Self::Hips => {
                // Out from between the legs, round to the sides.
                let slant = if (x / 0.33).fract() < 0.5 { 0.5 } else { -0.5 };
                0.0048 * folds(x, y, (1.0, slant), 26.0, 39) * smooth(0.10, 0.22, y)
            }
            Self::Denim => {
                let askew = if x < 0.3 { -0.55 } else { 0.55 };
                let hip = folds(x, y, (1.0, askew), 22.0, 33);
                let knee = fan(x, y, (0.0, 0.49), 34.0, 40) + fan(x, y, (0.6, 0.49), 34.0, 41);
                0.0066 * hip * line(y, 0.15, 0.07) + 0.0056 * knee * smooth(0.38, 0.47, y)
            }
            Self::Shank => {
                // A leg that is a little too long breaks over the shoe.
                let knee = fan(x, y, (0.0, 0.08), 34.0, 42) + fan(x, y, (0.5, 0.08), 34.0, 43);
                let breaks = folds(x, y, (1.0, 0.22), 30.0, 44);
                0.0056 * knee * smooth(0.17, 0.08, y)
                    + 0.0068 * breaks * line(y, 0.38, 0.055) * smooth(0.445, 0.435, y)
                    + 0.0012 * smooth(0.443, 0.447, y)
            }
            Self::Upper => {
                // From the seam down askew to either side, and close together in the crook.
                let askew = if x < 0.235 { 0.55 } else { -0.55 };
                let hangs = folds(x, y, (askew, 1.0), 24.0, 45);
                let crook = 0.35 + 0.65 * line(x, 0.235, 0.13);
                0.0056 * hangs * smooth(0.04, 0.08, y) * smooth(0.24, 0.10, y)
                    + 0.0056 * crook * fan(x, y, (0.235, 0.35), 36.0, 46) * smooth(0.24, 0.32, y)
            }
            Self::Forearm => {
                let crook = 0.35 + 0.65 * line(x, 0.235, 0.13);
                let gathers = (x * 190.0 + 1.6 * noise(x * 20.0, y * 14.0, 52)).sin();
                0.0056 * crook * fan(x, y, (0.235, 0.06), 36.0, 47) * smooth(0.17, 0.08, y)
                    + 0.0050 * folds(x, y, (1.0, 0.3), 28.0, 48) * line(y, 0.23, 0.035)
                    + 0.0008 * gathers * smooth(0.25, 0.275, y)
            }
        }
    }
}
