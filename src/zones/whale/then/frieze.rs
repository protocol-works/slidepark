//! What the sign painter made of the bands: they are the top of the sea. Under them the walls are
//! water down to the tiles, with whatever swims in it, and above there is weather.

use super::walls::{DADO, Kind, Run, band};
use super::*;

/// The motifs in `frieze.webp`: left, top, width and height of each.
const CUTS: [[f32; 4]; 27] = [
    [195.0, 495.0, 208.0, 173.0],
    [152.0, 679.0, 203.0, 165.0],
    [550.0, 495.0, 204.0, 171.0],
    [483.0, 854.0, 218.0, 105.0],
    [259.0, 854.0, 216.0, 107.0],
    [762.0, 495.0, 245.0, 170.0],
    [8.0, 279.0, 234.0, 208.0],
    [780.0, 8.0, 127.0, 223.0],
    [250.0, 279.0, 170.0, 208.0],
    [600.0, 279.0, 217.0, 178.0],
    [8.0, 495.0, 179.0, 176.0],
    [8.0, 854.0, 243.0, 128.0],
    [666.0, 679.0, 135.0, 156.0],
    [809.0, 679.0, 199.0, 140.0],
    [411.0, 495.0, 131.0, 172.0],
    [8.0, 679.0, 136.0, 167.0],
    [709.0, 854.0, 130.0, 89.0],
    [847.0, 854.0, 140.0, 71.0],
    [363.0, 679.0, 129.0, 157.0],
    [825.0, 279.0, 90.0, 178.0],
    [8.0, 8.0, 139.0, 263.0],
    [301.0, 8.0, 144.0, 253.0],
    [612.0, 8.0, 160.0, 250.0],
    [155.0, 8.0, 138.0, 254.0],
    [453.0, 8.0, 151.0, 253.0],
    [428.0, 279.0, 164.0, 195.0],
    [500.0, 679.0, 158.0, 157.0],
];
/// Their names. The first two, the red one, the turtle and the gulls but the last look to the right.
const BLUE: usize = 0;
const CORAL: usize = 1;
const ANGEL: usize = 2;
const SPRAT: usize = 3;
const MULLET: usize = 4;
const TURTLE: usize = 5;
const OCTOPUS: usize = 6;
const SEAHORSE: usize = 7;
const JELLY: usize = 8;
const CRAB: usize = 9;
const STAR: usize = 10;
const RAY: usize = 11;
const GULLS: [usize; 4] = [12, 13, 14, 15];
const CLOUDS: [usize; 2] = [16, 17];
const BOAT: usize = 18;
const KITE: usize = 19;
const WEEDS: [usize; 5] = [20, 21, 22, 23, 24];
const REEFS: [usize; 2] = [25, 26];

/// What is painted on one wall: which motif, how far along, how high, how wide, how far it leans;
/// one that is to look the other way has a width below nothing.
type Brush = (usize, f32, f32, f32, f32);

/// By the pipes: clear of the tube, the gong, the shelves and the name of the place.
const PIPES: &[Brush] = &[
    (TURTLE, 1.9, 3.15, 1.75, 0.10),
    (MULLET, 4.35, 2.75, 0.62, 0.05),
    (MULLET, 3.75, 2.40, 0.56, 0.02),
    (MULLET, 4.95, 2.42, 0.52, 0.06),
    (STAR, 10.55, 3.55, 0.50, 0.3),
    (RAY, 11.95, 3.50, 1.50, -0.06),
    (BLUE, 14.15, 2.62, 0.78, 0.06),
    (OCTOPUS, 18.05, 2.75, 1.60, 0.0),
    (ANGEL, 19.85, 3.40, 0.92, 0.05),
    (CORAL, 19.60, 2.25, 0.60, 0.04),
    (SPRAT, 22.00, 3.05, 0.64, 0.03),
    (SPRAT, 22.85, 2.80, 0.60, -0.02),
    (SPRAT, 22.35, 2.50, 0.56, 0.02),
    (SPRAT, 23.30, 3.22, 0.58, 0.05),
    (SPRAT, 23.65, 2.55, 0.52, 0.0),
    (SEAHORSE, 25.05, 2.70, 0.72, 0.0),
    (JELLY, 28.10, 3.05, 0.95, 0.08),
    (CORAL, 29.15, 2.20, -0.62, 0.0),
];
/// Behind the rock, under and beside the mosaic.
const ROCK: &[Brush] = &[
    (CORAL, 2.2, 2.75, 1.10, 0.05),
    (BLUE, 1.2, 2.10, 0.62, 0.0),
    (MULLET, 4.9, 3.15, 0.60, 0.05),
    (MULLET, 5.7, 2.90, 0.56, 0.03),
    (MULLET, 5.1, 2.60, 0.54, 0.0),
    (RAY, 9.6, 3.66, 1.35, 0.05),
    (ANGEL, 13.1, 3.65, 0.72, 0.0),
    (JELLY, 17.2, 2.45, 0.85, -0.06),
    (SEAHORSE, 18.7, 2.35, -0.62, 0.0),
    (TURTLE, 21.9, 3.05, -1.55, -0.08),
    (SPRAT, 23.1, 2.15, 0.56, 0.0),
];
/// Round the tube one comes by.
const FRONT: &[Brush] = &[
    (ANGEL, 2.1, 2.85, 1.05, 0.04),
    (ANGEL, 3.25, 2.35, 0.70, 0.0),
    (STAR, 1.0, 1.55, 0.46, 0.5),
    (RAY, 6.4, 3.15, -1.60, 0.08),
    (SPRAT, 8.3, 2.55, 0.62, 0.0),
    (SPRAT, 9.0, 2.85, 0.58, 0.04),
    (SPRAT, 9.35, 2.35, 0.54, 0.0),
    (SPRAT, 8.65, 2.12, 0.50, -0.03),
    (OCTOPUS, 11.7, 2.75, 1.55, 0.05),
    (CORAL, 15.7, 2.75, 1.25, 0.04),
    (BLUE, 16.75, 2.10, 0.62, 0.0),
    (STAR, 21.0, 3.45, 0.50, 0.2),
    (JELLY, 23.3, 2.75, 0.90, 0.05),
    (TURTLE, 26.6, 2.85, 1.60, 0.08),
    (MULLET, 28.6, 2.35, 0.58, 0.0),
    (MULLET, 29.1, 2.75, 0.54, 0.04),
];
/// Behind the stairs, under the deck and over it.
const DECK: &[Brush] = &[
    (BLUE, 1.5, 2.75, 1.05, 0.05),
    (ANGEL, 7.7, 2.15, 0.70, 0.0),
    (MULLET, 9.6, 2.35, 0.55, 0.03),
    (MULLET, 10.4, 2.05, 0.55, 0.0),
    (OCTOPUS, 13.5, 2.05, 1.30, 0.0),
    (RAY, 17.8, 2.20, 1.25, 0.04),
    (CORAL, 21.8, 2.05, 0.95, 0.0),
    (SPRAT, 11.2, 3.78, 0.56, 0.0),
    (SPRAT, 12.1, 3.95, 0.52, 0.03),
    (CRAB, 17.7, 3.42, 0.62, 0.0),
    (SEAHORSE, 22.6, 3.75, 0.40, 0.0),
];

/// Paints it all.
pub(super) fn frieze(past: &mut Past<'_>, props: &Props) {
    let (mut sea, mut life) = (Batch::new(), Batch::new());
    let mut rng = Rng::new(1988);
    for (run, brushes) in Run::all().iter().zip([PIPES, ROCK, FRONT, DECK]) {
        water(&mut sea, run);
        for (what, s, y, wide, lean) in brushes {
            let high = wide.abs() * CUTS[*what][3] / CUTS[*what][2];
            motif(&mut life, run, *what, (*s, clear(*y, high)), *wide, *lean);
        }
        garden(&mut life, run, &mut rng);
        weather(&mut life, run, &mut rng);
    }
    let sea = past.add(sea, props.green.sea, "then-sea");
    let life = past.add(life, props.green.life, "then-life");
    kit::shadowless(past.scene, &sea);
    kit::shadowless(past.scene, &life);
}

/// The water on one wall, from a hand below the red band down to the tiles.
fn water(into: &mut Batch, run: &Run) {
    for (s0, s1, kind, _) in run.stretches() {
        // The piers stayed white.
        if kind == Kind::Pier {
            continue;
        }
        let low = if kind == Kind::Panel {
            2.505
        } else {
            DADO + 0.043
        };
        let cells = ((s1 - s0) / 0.42).ceil().max(3.0) as u32;
        let coat = |u: f32, v: f32| {
            let s = s0 + (s1 - s0) * u;
            let whole = band(run.gone + s, 3.0);
            let top = if kind == Kind::Mosaic {
                whole.min(3.40)
            } else {
                whole
            };
            let y = top + (low - top) * v;
            let deep = (whole - y) / (whole - DADO);
            (
                run.at(s, y, 0.0045),
                [(run.gone + s) / 5.4, deep.clamp(0.004, 0.996)],
            )
        };
        into.add(&towards(sheet(cells, 4, coat), run.out), Mat4::IDENTITY);
    }
}

/// The beams round the walls stand out from them: lower and upper edge of each, with some air.
const BEAMS: [(f32, f32); 2] = [(3.13, 3.43), (6.33, 6.63)];

/// The height nearest to `y` where something `high` is not cut by a beam.
fn clear(y: f32, high: f32) -> f32 {
    let half = high * 0.5;
    let Some((low, top)) = (BEAMS.into_iter()).find(|b| y + half > b.0 && y - half < b.1) else {
        return y;
    };
    // Over the lower one there is little room under the bands.
    let over = y > (low + top) * 0.5 && (high < 0.55 || low > 5.0);
    if over { top + half } else { low - half }
}

/// Motif `what` with its middle at `(s, y)`.
fn motif(into: &mut Batch, run: &Run, what: usize, (s, y): (f32, f32), wide: f32, lean: f32) {
    let [x0, y0, w, h] = CUTS[what];
    let high = wide.abs() * h / w;
    let (sin, cos) = lean.sin_cos();
    let card = |u: f32, v: f32| {
        let (a, b) = ((u - 0.5) * wide.abs(), (0.5 - v) * high);
        let part = if wide < 0.0 { 1.0 - u } else { u };
        (
            run.at(s + a * cos - b * sin, y + a * sin + b * cos, 0.0085),
            [(x0 + w * part) / 1024.0, (y0 + h * v) / 1024.0],
        )
    };
    into.add(&towards(sheet(1, 1, card), run.out), Mat4::IDENTITY);
}

/// Weed and coral along the tiles, in clumps, and a crab here and there.
fn garden(into: &mut Batch, run: &Run, rng: &mut Rng) {
    let mut s = rng.range(0.5, 1.1);
    while s < run.long - 0.5 {
        let bare = run
            .stretches()
            .iter()
            .any(|(a, b, kind, _)| *kind != Kind::Wall && (a - 0.45..b + 0.45).contains(&s));
        if !bare {
            let pick = rng.range(0.0, 1.0);
            let (what, high) = if pick < 0.72 {
                (WEEDS[rng.range(0.0, 4.99) as usize], rng.range(0.62, 1.25))
            } else if pick < 0.93 {
                (REEFS[rng.range(0.0, 1.99) as usize], rng.range(0.45, 0.72))
            } else {
                (CRAB, 0.36)
            };
            let [_, _, w, h] = CUTS[what];
            let wide = high * w / h * if rng.range(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
            motif(into, run, what, (s, DADO + 0.035 + high * 0.5), wide, 0.0);
        }
        // Two or three close together, then nothing for a while.
        s += if rng.range(0.0, 1.0) < 0.58 {
            rng.range(0.38, 0.62)
        } else {
            rng.range(1.5, 2.9)
        };
    }
}

/// Clouds, gulls, a kite, and boats on the top of the uppermost band.
fn weather(into: &mut Batch, run: &Run, rng: &mut Rng) {
    let empty = |s: f32, y: f32| {
        // The name of the place, the mosaic, and the boards behind the deck.
        let taken = [(0, 18.4, 5.5, 3.1), (1, 18.0, 5.0, 2.6), (3, 9.5, 6.2, 2.2)];
        let free = |t: &(usize, f32, f32, f32)| {
            t.0 != run.k() || (s - t.1).abs() > t.3 || (y - t.2).abs() > 2.0
        };
        taken.iter().all(free)
    };
    let mut s = rng.range(1.6, 2.6);
    while s < run.long - 1.4 {
        let y = rng.range(6.9, 8.3);
        if empty(s, y) {
            let wide = rng.range(1.7, 2.7);
            let y = clear(y, wide * 0.65);
            motif(
                into,
                run,
                CLOUDS[rng.range(0.0, 1.99) as usize],
                (s, y),
                wide,
                0.0,
            );
        }
        for _ in 0..2 {
            let (g, y) = (s + rng.range(1.2, 2.6), rng.range(5.6, 7.0));
            if g < run.long - 0.8 && empty(g, y) {
                let what = GULLS[rng.range(0.0, 3.99) as usize];
                let wide = rng.range(0.72, 1.25);
                let y = clear(y, wide * CUTS[what][3] / CUTS[what][2] + 0.15);
                motif(into, run, what, (g, y), wide, rng.jitter(0.16));
            }
        }
        s += rng.range(4.2, 5.8);
    }
    for (k, s, wide) in [
        (0, 11.3, 1.5),
        (0, 25.4, 1.15),
        (1, 5.2, 1.35),
        (2, 8.0, 1.6),
        (2, 24.4, 1.2),
        (3, 15.5, 1.3),
    ] {
        if k == run.k() {
            let on = |s: f32| band(run.gone + s, 0.0);
            let slope = ((on(s + 0.4) - on(s - 0.4)) / 0.8).atan();
            let high = wide * 157.0 / 129.0;
            motif(into, run, BOAT, (s, on(s) + high * 0.5 - 0.03), wide, slope);
        }
    }
    if run.k().is_multiple_of(2) {
        let s = [13.7, 0.0, 14.2, 0.0][run.k()];
        motif(into, run, KITE, (s, 7.8), 0.95, -0.1);
    }
}
