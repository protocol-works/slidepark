//! The park progress strip: the four stops as enamel roundels on a line, like a tram map.
//!
//! A solid brass line is a ride that runs; a dashed one is still shut. The current stop is the
//! filled roundel, with its puzzle pips beneath; during a ride a marker travels the line.

use rune::{El, Transition, col, el, row, text};

use crate::hud::model::{HudLive, HudModel};
use crate::hud::theme::{Halo, brass, cream, enamel, ink, label, pasted, verdigris};
use crate::hud_state::{Chapter, Phase, STOP_COUNT};
use crate::zones::{GREENHOUSE, OBSERVATORY};

/// Distance between neighbouring stops, in points.
pub const STEP: f32 = 116.0;
/// Diameter of a roundel.
const ROUNDEL: f32 = 20.0;
/// Gap between a roundel and the line.
const CLEAR: f32 = 7.0;
/// Width of the whole strip.
pub const WIDTH: f32 = STEP * STOP_COUNT as f32;
/// How far off the line the marker strays under the hill.
const ASTRAY: f32 = 34.0;
/// Height of the whole strip.
pub const HEIGHT: f32 = 54.0;

const NAMES: [&str; STOP_COUNT] = ["OBSERVATORY", "GREENHOUSE", "CINEMA", "DEPOT"];
/// The stops in the order in which the line forgets their names, one for every right mouth found
/// under the hill: in the end all of them are the greenhouse.
const FORGOTTEN: [usize; STOP_COUNT - 1] = [2, 3, OBSERVATORY];

/// How many names the line has forgotten at this point of the story.
pub fn forgotten((chapter, depth): (Chapter, u8)) -> u8 {
    match chapter {
        Chapter::Astray => depth.min(FORGOTTEN.len() as u8),
        _ => 0,
    }
}

/// Whether stop `i` is among the `lost` whose names are forgotten.
pub fn is_renamed(i: usize, lost: u8) -> bool {
    FORGOTTEN
        .iter()
        .take(usize::from(lost))
        .any(|stop| *stop == i)
}

/// What stop `i` is called once `lost` names are forgotten.
fn name(i: usize, lost: u8) -> &'static str {
    NAMES[if is_renamed(i, lost) { GREENHOUSE } else { i }]
}

/// How each label sits that has been pasted over a name: nobody does that quite straight.
pub const CROOKED: [f32; STOP_COUNT] = [-0.035, 0.0, 0.03, -0.02];

/// The names on the line. They change in front of the player, letter by letter like the flaps of
/// a departure board, so that nobody takes it for a mistake of the sign writer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Signs {
    /// How many names are forgotten.
    pub lost: u8,
    /// While the names are turning: how many will be forgotten then, and how many flaps have
    /// fallen so far, up to [`FLAPS`].
    pub turn: Option<(u8, u8)>,
}

/// Flaps that fall at each letter before it settles.
const FALLS: usize = 4;
/// Flaps until the last letter of the longest name has settled.
pub const FLAPS: u8 = (NAMES[GREENHOUSE].len() + 1 + FALLS) as u8;

impl Signs {
    /// What stop `i` says, and whether it is changing.
    pub fn read(self, i: usize) -> (String, bool) {
        let old = name(i, self.lost);
        match self.turn {
            Some((to, flap)) if name(i, to) != old => {
                (turning(old, name(i, to), usize::from(flap)), true)
            }
            _ => (old.to_owned(), false),
        }
    }
}

/// `old` on its way to `new`, `flap` flaps after the first letter began to turn.
fn turning(old: &str, new: &str, flap: usize) -> String {
    let at = |word: &str, k: usize| word.as_bytes().get(k).map_or(' ', |b| char::from(*b));
    let letters: String = (0..old.len().max(new.len()))
        .map(|k| match flap.checked_sub(k) {
            None | Some(0) => at(old, k),
            Some(fallen) if fallen <= FALLS && at(new, k) != ' ' => {
                char::from(b'A' + ((flap * 7 + k * 11 + fallen * 5 + old.len() * 3) % 26) as u8)
            }
            Some(_) => at(new, k),
        })
        .collect();
    letters.trim().to_owned()
}

const STOP_KEYS: [&str; STOP_COUNT] = ["stop-0", "stop-1", "stop-2", "stop-3"];
const LINE_KEYS: [&str; STOP_COUNT - 1] = ["line-0", "line-1", "line-2"];
const DASH_KEYS: [&str; STOP_COUNT - 1] = ["dashes-0", "dashes-1", "dashes-2"];

/// Offset of the travelling marker from its departure stop, `progress` of the way along the ride
/// out of `zone`. The last stop's is the tram, which runs the whole line back to the first. On the
/// second lap the first slide leaves the line, and under the hill the marker goes round above the
/// stop it is at, clear of the names, and comes back to it.
pub fn ride_offset(zone: usize, chapter: Chapter, progress: f32) -> [f32; 2] {
    const LAST: usize = STOP_COUNT - 1;
    let progress = progress.clamp(0.0, 1.0);
    let round = std::f32::consts::TAU * progress;
    match zone {
        OBSERVATORY if chapter == Chapter::Astray => {
            let fall = progress * progress;
            [
                progress * STEP,
                -0.5 * ASTRAY * (fall + 0.5 * round.sin().abs()),
            ]
        }
        0..LAST => [progress * STEP, 0.0],
        LAST => [-progress * STEP * LAST as f32, 0.0],
        _ => [ASTRAY * round.sin(), -0.5 * ASTRAY * (1.0 - round.cos())],
    }
}

/// The reels of the film, and how many of them never got lost.
pub const REELS: u8 = 10;
const KEPT: u8 = 7;
const REEL_KEYS: [&str; REELS as usize] = [
    "reel-1", "reel-2", "reel-3", "reel-4", "reel-5", "reel-6", "reel-7", "reel-8", "reel-9",
    "reel-10",
];

/// Whether reel number `n`, from 1, is there once `back` of the lost ones have been brought back.
pub fn has_reel(n: u8, back: u8) -> bool {
    n <= KEPT + back
}

/// In the summer of 1936 there is no line yet: the strip counts the reels of the film. The one that
/// was brought back last stands out, and so do the gaps.
fn reels(back: u8) -> El {
    let reel = |n: u8| {
        let has = has_reel(n, back);
        let latest = back > 0 && n == KEPT + back;
        let disc = el()
            .size(ROUNDEL, ROUNDEL)
            .radius(ROUNDEL / 2.0)
            .center()
            .shadow(2.0, 8.0, ink(0.65));
        let disc = if latest {
            disc.fill(brass(1.0))
                .border(2.0, cream(1.0))
                .shadow(0.0, 14.0, brass(0.9))
                .child(el().size(7.0, 7.0).radius(3.5).fill(ink(0.85)))
        } else if has {
            disc.fill(cream(0.92))
                .border(2.0, ink(0.85))
                .child(el().size(7.0, 7.0).radius(3.5).fill(ink(0.85)))
        } else {
            disc.fill(ink(0.55))
                .border(1.5, cream(0.45))
                .child(text("?").font(label(10.0)).color(cream(0.8)))
        };
        col()
            .key(REEL_KEYS[usize::from(n - 1)])
            .items_center()
            .gap(7.0)
            .child(disc)
            .child(
                text(n.to_string())
                    .font(label(9.0))
                    .color(if latest {
                        brass(1.0)
                    } else {
                        cream(if has { 0.95 } else { 0.6 })
                    })
                    .halo(),
            )
    };
    row()
        .key("strip-reels")
        .size(WIDTH, HEIGHT)
        .center()
        .gap(18.0)
        .children((1..=REELS).map(reel))
}

/// The strip for `model`.
pub fn strip(model: &HudModel, live: &HudLive) -> El {
    if let (Chapter::Summer, back) = model.story {
        return reels(back);
    }
    let riding = model.phase == Phase::Riding;
    let mut track = el().key("strip").size(WIDTH, HEIGHT);
    for i in 0..STOP_COUNT - 1 {
        let left = STEP * (i as f32 + 0.5) + ROUNDEL / 2.0 + CLEAR;
        track =
            track.child(connector(i, model.puzzles[i].solved).absolute(left, ROUNDEL / 2.0 - 1.0));
    }
    for i in 0..STOP_COUNT {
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
    let (says, changing) = model.signs.read(i);
    let name = text(says).font(label(9.0));
    let name = if changing {
        name.color(brass(1.0)).halo()
    } else if is_renamed(i, model.signs.lost) {
        // Somebody has been round with a pot of paste: a slip of paper, over the old name.
        pasted(name, CROOKED[i], [6.0, 1.5])
    } else {
        let shown = if current {
            1.0
        } else if seen {
            0.78
        } else {
            0.55
        };
        name.color(cream(shown)).halo()
    };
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
        let park = Chapter::Park;
        assert_eq!(ride_offset(0, park, 0.5), [STEP * 0.5, 0.0]);
        assert_eq!(ride_offset(2, park, 2.0), [STEP, 0.0]);
        assert_eq!(ride_offset(3, park, 1.0), [-STEP * 3.0, 0.0]);
    }

    #[test]
    fn the_last_three_reels_are_missing_until_they_are_brought_back() {
        let there = |back| (1..=REELS).filter(|n| has_reel(*n, back)).count();
        assert_eq!([0, 1, 2, 3].map(there), [7, 8, 9, 10]);
    }

    #[test]
    fn under_the_hill_the_marker_leaves_the_line_and_comes_back_to_it() {
        let astray = Chapter::Astray;
        assert!(ride_offset(OBSERVATORY, astray, 0.8)[1] < -10.0);
        for zone in STOP_COUNT..STOP_COUNT + 4 {
            assert!(ride_offset(zone, astray, 0.5)[1] < -20.0);
            for end in [0.0, 1.0] {
                let [x, y] = ride_offset(zone, astray, end);
                assert!(x.abs() < 0.01 && y.abs() < 0.01);
            }
        }
    }

    #[test]
    fn the_line_forgets_its_stops_one_by_one() {
        let names = |depth: u8| {
            let lost = forgotten((Chapter::Astray, depth));
            [0, 1, 2, 3].map(|i| name(i, lost))
        };
        assert_eq!(names(0), NAMES);
        assert_eq!(names(1)[2], "GREENHOUSE");
        assert_eq!(names(3), ["GREENHOUSE"; STOP_COUNT]);
        assert_eq!(name(3, forgotten((Chapter::Home, 3))), "DEPOT");
    }

    #[test]
    fn a_name_turns_letter_by_letter_from_the_old_one_to_the_new() {
        for (old, new) in [("CINEMA", "GREENHOUSE"), ("GREENHOUSE", "DEPOT")] {
            assert_eq!(turning(old, new, 0), old);
            assert_eq!(turning(old, new, usize::from(FLAPS)), new);
            let half = turning(old, new, 5);
            assert!(half != old && half != new, "{half}");
            assert_eq!(half.as_bytes()[0], new.as_bytes()[0], "{half}");
        }
        let signs = Signs {
            lost: 0,
            turn: Some((1, 3)),
        };
        assert!(signs.read(2).1 && !signs.read(0).1 && !signs.read(3).1);
    }
}
