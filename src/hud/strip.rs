//! The park progress strip: the four stops as enamel roundels on a line, like a tram map.
//!
//! A solid brass line is a ride that runs; a dashed one is still shut. The current stop is the
//! filled roundel, with its puzzle pips beneath; during a ride a marker travels the line.

use rune::{El, Transition, col, el, row, text};

use crate::hud::model::{HudLive, HudModel};
use crate::hud::theme::{Halo, brass, cream, enamel, ink, label, verdigris};
use crate::hud_state::{Phase, ZONE_COUNT};

/// Distance between neighbouring stops, in points.
pub const STEP: f32 = 116.0;
/// Diameter of a roundel.
const ROUNDEL: f32 = 20.0;
/// Gap between a roundel and the line.
const CLEAR: f32 = 7.0;
/// Width of the whole strip.
pub const WIDTH: f32 = STEP * ZONE_COUNT as f32;
/// Height of the whole strip.
pub const HEIGHT: f32 = 54.0;

const NAMES: [&str; ZONE_COUNT] = ["OBSERVATORY", "GREENHOUSE", "CINEMA", "DEPOT"];
const STOP_KEYS: [&str; ZONE_COUNT] = ["stop-0", "stop-1", "stop-2", "stop-3"];
const LINE_KEYS: [&str; ZONE_COUNT - 1] = ["line-0", "line-1", "line-2"];
const DASH_KEYS: [&str; ZONE_COUNT - 1] = ["dashes-0", "dashes-1", "dashes-2"];

/// Offset of the travelling marker from its departure stop, `progress` of the way along ride
/// `link`. The last ride is the tram, which runs the whole line back to the first stop.
pub fn ride_offset(link: usize, progress: f32) -> [f32; 2] {
    let progress = progress.clamp(0.0, 1.0);
    if link + 1 < ZONE_COUNT {
        [progress * STEP, 0.0]
    } else {
        [-progress * STEP * (ZONE_COUNT - 1) as f32, 0.0]
    }
}

/// The strip for `model`.
pub fn strip(model: &HudModel, live: &HudLive) -> El {
    let riding = model.phase == Phase::Riding;
    let mut track = el().key("strip").size(WIDTH, HEIGHT);
    for i in 0..ZONE_COUNT - 1 {
        let left = STEP * (i as f32 + 0.5) + ROUNDEL / 2.0 + CLEAR;
        track =
            track.child(connector(i, model.puzzles[i].solved).absolute(left, ROUNDEL / 2.0 - 1.0));
    }
    for i in 0..ZONE_COUNT {
        track = track.child(stop(model, i, riding).absolute(STEP * i as f32, 0.0));
    }
    if riding {
        let at = STEP * (model.zone as f32 + 0.5) - 5.0;
        track = track.child(
            el().key("strip-rider")
                .absolute(at, ROUNDEL / 2.0 - 5.0)
                .size(10.0, 10.0)
                .radius(5.0)
                .fill(cream(1.0))
                .border(1.5, brass(1.0))
                .shadow(1.0, 6.0, ink(0.8))
                .transition(Transition::scale(0.4).combined(Transition::opacity()))
                .live_offset(&live.ride_at),
        );
    }
    track
}

/// The line from stop `i` to the next: solid when the ride runs, dashed while it is shut.
fn connector(i: usize, open: bool) -> El {
    let length = STEP - ROUNDEL - 2.0 * CLEAR;
    if open {
        return el()
            .key(LINE_KEYS[i])
            .size(length, 2.0)
            .radius(1.0)
            .fill(brass(0.95))
            .shadow(1.0, 4.0, ink(0.7));
    }
    let dash = 5.0;
    let count = 8;
    let gap = (length - dash * count as f32) / (count - 1) as f32;
    row()
        .key(DASH_KEYS[i])
        .size(length, 2.0)
        .gap(gap)
        .children((0..count).map(|_| {
            el().size(dash, 1.5)
                .fill(cream(0.5))
                .shadow(1.0, 3.0, ink(0.7))
        }))
}

/// One stop: its roundel, its name and, for the current stop, its puzzle pips.
fn stop(model: &HudModel, i: usize, riding: bool) -> El {
    let current = i == model.zone && !riding;
    let seen = model.seen[i];
    let puzzle = model.puzzles[i];
    let roundel = el()
        .size(ROUNDEL, ROUNDEL)
        .radius(ROUNDEL / 2.0)
        .center()
        .shadow(2.0, 8.0, ink(0.65));
    let roundel = if current {
        roundel
            .fill(cream(1.0))
            .border(2.0, brass(1.0))
            .child(el().size(8.0, 8.0).radius(4.0).fill(enamel(1.0)))
    } else if seen {
        roundel
            .fill(enamel(0.95))
            .border(2.0, cream(0.92))
            .child(el().size(6.0, 6.0).radius(3.0).fill(verdigris(1.0)))
    } else {
        roundel.fill(enamel(0.7)).border(1.5, cream(0.5))
    };
    let name = text(NAMES[i])
        .font(label(9.0))
        .color(cream(if current {
            1.0
        } else if seen {
            0.78
        } else {
            0.55
        }))
        .halo();
    let mut cell = col()
        .key(STOP_KEYS[i])
        .w(STEP)
        .items_center()
        .gap(7.0)
        .child(roundel)
        .child(name);
    if current && puzzle.total > 1 {
        cell = cell.child(
            row()
                .key("strip-pips")
                .gap(4.0)
                .children((0..puzzle.total).map(|n| {
                    let done = n < puzzle.done;
                    el().size(9.0, 3.0)
                        .radius(1.5)
                        .fill(if done { verdigris(1.0) } else { cream(0.32) })
                        .shadow(1.0, 3.0, ink(0.7))
                }))
                .transition(Transition::opacity()),
        );
    }
    cell
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slide_runs_one_stop_forward_and_the_tram_runs_the_line_back() {
        assert_eq!(ride_offset(0, 0.5), [STEP * 0.5, 0.0]);
        assert_eq!(ride_offset(2, 2.0), [STEP, 0.0]);
        assert_eq!(ride_offset(3, 1.0), [-STEP * 3.0, 0.0]);
    }
}
