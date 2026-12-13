//! Headless images of the game with its HUD: the scripted playthrough composited by Rune, and
//! the tour of every HUD element.
//!
//! Both run the same Rune app as the window, on Rune's headless stepper, so the screenshots
//! show exactly what the window composites: the Relic scene with the Rune HUD over it.

use std::path::Path;

use rune::tooling::{HeadlessStepper, HeadlessStepperConfig};

use crate::app::playthrough::{Playthrough, Route, TICK};
use crate::app::shell::{Shell, Staged};
use crate::app::window;
use crate::game::Game;
use crate::hud::demo;
use crate::render::write_png;
use crate::world::World;
use crate::zone::BuildResult;

/// Frame step of the HUD tour, seconds.
const TOUR_STEP: f64 = 1.0 / 30.0;

fn stepper(shell: Shell, size: (u32, u32)) -> BuildResult<HeadlessStepper<Shell>> {
    let config = HeadlessStepperConfig {
        size: Some((size.0 as f32, size.1 as f32)),
        scale: 1.0,
        gpu_timestamps: false,
        ..HeadlessStepperConfig::default()
    };
    Ok(window::app(shell).headless_stepper(config)?)
}

fn save(stepper: &mut HeadlessStepper<Shell>, path: &Path) -> BuildResult<()> {
    let frame = stepper.read_rgba_buffer()?;
    write_png(path, frame.width, frame.height, &frame.bytes)
}

/// Plays `route` and writes `NN-<scene>-<mark>.png` into `out` at every marked moment, with
/// the HUD composited over each frame.
pub fn playthrough(world: World, route: Route, out: &Path, size: (u32, u32)) -> BuildResult<()> {
    let run = Playthrough::new(world, route)?;
    let mut stepper = stepper(Shell::scripted(run, size), size)?;
    let mut count = 0;
    loop {
        let tick = stepper.state_mut().advance_script()?;
        // The HUD advances every tick; the scene is only drawn for the frames that are kept.
        stepper.state_mut().draw_scene = tick.shot.is_some();
        stepper.step_by(f64::from(TICK))?;
        if let Some(name) = tick.shot {
            count += 1;
            let path = out.join(format!("{count:02}-{name}.png"));
            save(&mut stepper, &path)?;
            let shell = stepper.state();
            println!(
                "{:>7.1}s  {}  ({} draws, {} tris)",
                shell.game().time(),
                path.display(),
                shell.meter.render.draw_calls,
                shell.meter.render.triangles
            );
        }
        if tick.done {
            break;
        }
    }
    let shell = stepper.state();
    for warning in shell.script_warnings() {
        eprintln!("warning: {warning}");
    }
    if !shell.script_warnings().is_empty() {
        return Err(
            "the playthrough finished, but some script steps timed out (see warnings)".into(),
        );
    }
    println!(
        "playthrough complete: {count} screenshots with the HUD, {:.0} s of game time, {} HUD rebuilds",
        shell.game().time(),
        shell.meter.view_builds.get()
    );
    Ok(())
}

/// Writes one screenshot per stage of the HUD tour into `out`.
pub fn tour(world: World, out: &Path, size: (u32, u32)) -> BuildResult<()> {
    let first = world
        .zones
        .iter()
        .position(Option::is_some)
        .ok_or("the tour needs at least one zone loaded")?;
    let game = Game::start_in_zone(world, first).ok_or("the starting zone is not loaded")?;
    let mut stepper = stepper(Shell::play(game, size, None), size)?;
    for stage in demo::stages() {
        {
            let shell = stepper.state_mut();
            // Fall back to the first loaded zone when the stage's own is not loaded.
            let zone = if shell.game().world.zone(stage.zone).is_some() {
                stage.zone
            } else {
                first
            };
            let (shot, look_at) = shell
                .game()
                .world
                .zone(zone)
                .map(|z| {
                    let shots = &z.zone.shots;
                    let shot = stage.shot.min(shots.len().saturating_sub(1));
                    (shot, shots.get(shot).map(|s| s.target))
                })
                .unwrap_or((0, None));
            shell.staged = Some(Staged {
                hud: stage.hud.clone(),
                backdrop: Some((zone, shot)),
                target: stage.target.zip(look_at).map(|(label, at)| (at, label)),
                ride_progress: stage.ride_progress,
            });
            shell.overlays = stage.overlays;
        }
        let frames = (f64::from(stage.settle) / TOUR_STEP).ceil().max(1.0) as usize;
        for _ in 0..frames {
            stepper.step_by(TOUR_STEP)?;
        }
        let path = out.join(format!("{}.png", stage.name));
        save(&mut stepper, &path)?;
        println!(
            "{}  ({} HUD rebuilds so far)",
            path.display(),
            stepper.state().meter.view_builds.get()
        );
    }
    Ok(())
}
