//! `--pace`: the scripted route drawn as the window draws it, without one, and timed. Pictures
//! cannot say whether a room holds its frame rate while things move in it; this can. A window
//! could not say it reliably: the system hands out no frames while something covers it.

use crate::app::playthrough::{Playthrough, Route};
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

/// The timed run.
#[derive(Clone, Debug, Default)]
struct Pace {
    count2: usize,
    ab: Vec<(String, Vec<f32>, Vec<f32>)>,
    scenes: Vec<Scene>,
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
    while !done {
        let (name, then) = (run.scene_name(), run.game.goggles_on());
        let began = Stopwatch::start();
        for _ in 0..BATCH {
            for _ in 0..TICKS {
                done = done || run.advance()?.done;
            }
            run.game.prepare_frame();
            let view = run.game.view(headless.aspect()).ok_or("nothing to draw")?;
            headless.draw_live(&view);
        }
        headless.finish();
        pace.count2 += 1;
        if std::env::var("TRIAL_AB").is_ok() && pace.count2 % 5 == 0 {
            pace.trials(&mut headless, &mut run)?;
        }
        pace.count(name, then, (began.seconds() * 1000.0) as f32 / BATCH as f32);
    }
    println!("{}", pace.report());
    println!("{}", pace.ab());
    Ok(())
}

impl Pace {
    fn trials(&mut self, headless: &mut Headless, run: &mut Playthrough) -> BuildResult<()> {
        let names = std::env::var("TRIAL_AB").unwrap_or_default();
        let zone = crate::zones::TERMINUS;
        let time = |headless: &mut Headless, run: &Playthrough| -> BuildResult<f32> {
            for frames in [2, 5] {
                let began = Stopwatch::start();
                for _ in 0..frames {
                    let view = run.game.view(headless.aspect()).ok_or("nothing to draw")?;
                    headless.draw_live(&view);
                }
                headless.finish();
                if frames == 5 {
                    return Ok((began.seconds() * 1000.0) as f32 / 5.0);
                }
            }
            Ok(0.0)
        };
        for (k, name) in names.split(' ').enumerate() {
            if self.ab.len() <= k {
                self.ab.push((name.to_owned(), Vec::new(), Vec::new()));
            }
            let Some(loaded) = run.game.world.zones[zone].as_mut() else { return Ok(()) };
            let kept = crate::zones::terminus_kept(&loaded.zone);
            let a = time(headless, run)?;
            let Some(loaded) = run.game.world.zones[zone].as_mut() else { return Ok(()) };
            crate::zones::terminus_trial(&mut loaded.zone, name);
            let b = time(headless, run)?;
            let Some(loaded) = run.game.world.zones[zone].as_mut() else { return Ok(()) };
            crate::zones::terminus_back(&mut loaded.zone, kept);
            self.ab[k].1.push(a);
            self.ab[k].2.push(b);
        }
        Ok(())
    }

    fn ab(&self) -> String {
        let mid = |v: &[f32]| {
            let mut v = v.to_vec();
            v.sort_by(f32::total_cmp);
            (v[v.len() / 2], v[v.len() / 4])
        };
        self.ab
            .iter()
            .map(|(name, a, b)| {
                let off: Vec<f32> = a.iter().zip(b).map(|(a, b)| a - b).collect();
                format!("AB {name:<44} n {:>3}  with {:>5.2}  without {:>5.2}  saves {:>5.2}  quartile {:>5.2} -> {:>5.2}\n",
                    a.len(), mid(a).0, mid(b).0, mid(&off).0, mid(a).1, mid(b).1)
            })
            .collect()
    }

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
