//! `--pace`: the scripted route drawn as the window draws it, without one, and timed. Pictures
//! cannot say whether a room holds its frame rate while things move in it; this can. A window
//! could not say it reliably: the system hands out no frames while something covers it.

use crate::app::playthrough::{Playthrough, Route};
use crate::app::window::{KEEPS, two_years};
use crate::clock::Stopwatch;
use crate::quality::Rendering;
use crate::render::Headless;
use crate::route::Later;
use crate::world::World;
use crate::zone::BuildResult;

/// Ticks of the script for every frame drawn. The route takes over twenty minutes at its own
/// speed, and a frame costs what it costs however far the script has moved since the last.
const TICKS: u32 = 4;
/// Frames drawn before the GPU is waited for, so that it is kept fed as by a window: the time per
/// frame is that of the slower of the two.
const BATCH: u32 = 4;
/// Batches after a change of scene that are kept apart: the window has all that readied before
/// play starts.
const SETTLE: usize = 4;
/// The longest a frame may take for 60 fps, in milliseconds.
const DUE: f32 = 1000.0 / 60.0;

/// The frames of one scene, as it was seen: today's or the goggles'.
#[derive(Clone, Debug)]
struct Scene {
    name: &'static str,
    then: bool,
    /// Milliseconds per frame, one for every batch.
    frames: Vec<f32>,
}

/// A change of what the goggles show, with the room staying the same.
#[derive(Clone, Copy, Debug)]
struct Turn {
    name: &'static str,
    /// Frames since.
    since: u32,
    /// The slowest of them so far, in milliseconds: all of it, and what of that was the game's own work.
    worst: (f32, f32),
    /// Which of them that was.
    at: u32,
}

/// Frames after such a change that are timed one by one: whatever it holds up, it does so at once.
const TURNS: u32 = SETTLE as u32 * BATCH;

/// The timed run.
#[derive(Clone, Debug, Default)]
struct Pace {
    scenes: Vec<Scene>,
    turns: Vec<Turn>,
    /// The scene of the last batch and how many batches it has been on.
    current: Option<(usize, usize)>,
}

/// Plays `route` and prints how long the frames of every scene take, drawn with `rendering`.
pub fn pace(
    world: World,
    route: Route,
    size: (u32, u32),
    rendering: Rendering,
    later: Option<Later>,
) -> BuildResult<()> {
    let mut headless = Headless::new(size.0, size.1, rendering)?;
    let mut run = Playthrough::new(world, route)?.at_later(later);
    let mut pace = Pace::default();
    let mut done = false;
    let (mut frames, mut seen) = (0_u32, usize::MAX);
    let mut shown = (run.scene_name(), run.game.shown());
    while !done {
        let (name, then) = (run.scene_name(), run.game.goggles_on());
        // The window has a room ready before anybody comes in, and keeps the year of it that is not to be seen.
        if let Some(view) = run.game.view(headless.aspect())
            && std::mem::replace(&mut seen, view.slot) != view.slot
        {
            headless.warm(view.slot, view.scene);
            if let Some(other) = two_years(&run.game) {
                headless.warm(view.slot, other);
            }
        }
        let began = Stopwatch::start();
        for _ in 0..BATCH {
            let one = Stopwatch::start();
            for _ in 0..TICKS {
                done = done || run.advance()?.done;
            }
            let moved = one.seconds();
            let now = (run.scene_name(), run.game.shown());
            let before = std::mem::replace(&mut shown, now);
            if now.0 == before.0 && now.1 != before.1 {
                // The frames before it are not its own.
                headless.finish();
                pace.turns.push(Turn {
                    name: now.0,
                    since: 0,
                    worst: (0.0, 0.0),
                    at: 0,
                });
            }
            let drawn = Stopwatch::start();
            run.game.prepare_frame();
            let game = moved + drawn.seconds();
            if frames.is_multiple_of(KEEPS)
                && let Some(scene) = two_years(&run.game)
            {
                headless.keep_warm(seen, scene);
            }
            frames = frames.wrapping_add(1);
            let view = run.game.view(headless.aspect()).ok_or("nothing to draw")?;
            headless.draw_live(&view);
            if let Some(turn) = pace.turns.last_mut().filter(|turn| turn.since < TURNS) {
                headless.finish();
                let all = ((moved + drawn.seconds()) * 1000.0) as f32;
                turn.since += 1;
                if all > turn.worst.0 {
                    (turn.worst, turn.at) = ((all, (game * 1000.0) as f32), turn.since);
                }
            }
        }
        headless.finish();
        pace.count(name, then, (began.seconds() * 1000.0) as f32 / BATCH as f32);
    }
    println!("{}", pace.report());
    Ok(())
}

impl Pace {
    fn count(&mut self, name: &'static str, then: bool, millis: f32) {
        let known = (self.scenes.iter()).position(|s| s.name == name && s.then == then);
        let index = known.unwrap_or_else(|| {
            self.scenes.push(Scene {
                name,
                then,
                frames: Vec::new(),
            });
            self.scenes.len() - 1
        });
        let been = match self.current {
            Some((at, been)) if at == index => been + 1,
            _ => 0,
        };
        self.current = Some((index, been));
        if been >= SETTLE {
            self.scenes[index].frames.push(millis);
        }
    }

    /// One line for every scene: its usual frame, its slow ones, and how many were late.
    fn report(&self) -> String {
        let mut out = format!(
            "{:<32}{:>8}{:>9}{:>9}{:>9}{:>8}\n",
            "scene", "batches", "median", "1 in 20", "1 in 100", "late"
        );
        for scene in self.scenes.iter().filter(|s| !s.frames.is_empty()) {
            let mut sorted = scene.frames.clone();
            sorted.sort_by(f32::total_cmp);
            let at = |share: f32| sorted[((sorted.len() - 1) as f32 * share).round() as usize];
            let late = sorted.iter().filter(|ms| **ms > DUE).count();
            let name = format!("{}{}", scene.name, if scene.then { " (then)" } else { "" });
            out += &format!(
                "{name:<32}{:>8}{:>6.1} ms{:>6.1} ms{:>6.1} ms{:>7.1}%\n",
                sorted.len(),
                at(0.5),
                at(0.95),
                at(0.99),
                late as f32 * 100.0 / sorted.len() as f32,
            );
        }
        for (k, turn) in self.turns.iter().enumerate() {
            out += &format!(
                "{:<32}{:>8}{:>6.1} ms the slowest of {} frames after the goggles changed: no. {}, {:.1} ms of it the game\n",
                turn.name,
                k + 1,
                turn.worst.0,
                turn.since,
                turn.at,
                turn.worst.1,
            );
        }
        out.truncate(out.trim_end().len());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_has_its_own_line_and_a_change_is_not_held_against_it() {
        let mut pace = Pace::default();
        for k in 0..104 {
            pace.count("hall", false, if k == 0 { 90.0 } else { 10.0 });
        }
        for _ in 0..14 {
            pace.count("hall", true, 20.0);
        }
        let report = pace.report();
        let lines: Vec<&str> = report.lines().collect();
        assert_eq!(lines.len(), 3, "{report}");
        assert!(
            lines[1].starts_with("hall ") && lines[1].contains("100") && lines[1].ends_with("0.0%")
        );
        assert!(lines[2].starts_with("hall (then)") && lines[2].ends_with("100.0%"));
    }
}
