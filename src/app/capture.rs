//! Headless image output: the numbered screenshots of the scripted playthrough and the sheet
//! of every scene's named shots. Both draw through the same renderer and post chain as the
//! window.

use std::path::Path;

use crate::app::playthrough::{Playthrough, Route};
use crate::game::{Game, shot_camera};
use crate::goggles::{Goggles, View};
use crate::input::Input;
use crate::links::Rider;
use crate::quality::Rendering;
use crate::render::{FrameView, Headless};
use crate::route::Later;
use crate::world::World;
use crate::zone::BuildResult;
use crate::zones::{HOUSE, MINIATURE};
use crate::{interact, look};

/// Plays `route` and writes `NN-<scene>-<mark>.png` into `out` at every marked moment, drawn
/// with `rendering`. With `film`, the strips of key frames the scripts ask for as well.
pub fn playthrough(
    world: World,
    route: Route,
    out: &Path,
    size: (u32, u32),
    rendering: Rendering,
    (film, later): (bool, Option<Later>),
) -> BuildResult<()> {
    let mut headless = Headless::new(size.0, size.1, rendering)?;
    let mut run = Playthrough::new(world, route)?
        .with_film(film)
        .at_later(later);
    let mut count = 0;
    loop {
        let tick = run.advance()?;
        // Every tick, as in the window: springs, splashes and whatever else the rooms step from
        // one frame to the next would lag behind if only the pictures counted as frames.
        run.game.prepare_frame();
        if let Some(name) = tick.shot {
            count += 1;
            let mut view = run.game.view(headless.aspect()).ok_or("nothing to draw")?;
            if let Some((eye, target)) = tick.from {
                view.camera =
                    shot_camera(&crate::zone::Shot::new("", eye, target), headless.aspect());
            }
            let path = out.join(format!("{count:02}-{name}.png"));
            // A mirror that is drawn every second frame would show the picture before this one.
            headless.draw_live(&view);
            headless.capture_to(&view, &path)?;
            let stats = headless.stats();
            println!(
                "{:>7.1}s  {}  ({} draws, {} tris)",
                run.game.time(),
                path.display(),
                stats.draw_calls,
                stats.triangles
            );
        }
        if tick.done {
            break;
        }
    }
    for warning in run.warnings() {
        eprintln!("warning: {warning}");
    }
    if !run.warnings().is_empty() {
        return Err(
            "the playthrough finished, but some script steps timed out (see warnings)".into(),
        );
    }
    println!(
        "playthrough complete: {count} screenshots, {:.0} s of game time",
        run.game.time()
    );
    Ok(())
}

/// Writes `<scene>-<shot>.png` into `out` for every named shot of every loaded zone and link,
/// drawn with `rendering`; with `then`, the zones as the goggles show them.
pub fn shots(
    mut world: World,
    out: &Path,
    size: (u32, u32),
    rendering: Rendering,
    then: bool,
) -> BuildResult<()> {
    let mut headless = Headless::new(size.0, size.1, rendering)?;
    let aspect = headless.aspect();
    if then {
        world = film_stills(world, &mut headless, out, aspect)?;
    }
    for (zone, loaded) in world.zones.iter_mut().enumerate() {
        let Some(loaded) = loaded else { continue };
        if then && zone >= HOUSE {
            continue;
        }
        if let Some(animate) = &mut loaded.zone.animate {
            animate(&mut loaded.zone.scene, 0.0);
        }
        let mut post = loaded.zone.post;
        let mut suffix = "";
        if then {
            interact::show_then(&mut loaded.zone);
            // What moves goes by the light and the dirt of the year that is shown.
            if let Some(animate) = &mut loaded.zone.animate {
                animate(&mut loaded.zone.scene, 0.0);
            }
            post = Goggles::settled(View::Then).picture(post, 0.0, loaded.zone.then_gain);
            suffix = "-then";
        }
        for shot in &loaded.zone.shots {
            let view = FrameView {
                scene: &loaded.zone.scene,
                camera: shot_camera(shot, aspect),
                post: look::for_frame(post, 1.0, 0),
                slot: 0,
                next: None,
                cut: 0,
            };
            let path = out.join(format!("{}-{}{suffix}.png", loaded.name, shot.name));
            headless.capture_to(&view, &path)?;
            println!("{}", path.display());
        }
    }
    for loaded in world.links.iter_mut().flatten() {
        let link = &mut loaded.link;
        if let Some(animate) = &mut link.animate {
            animate(&mut link.scene, 0.0);
        }
        // Park the carriage part-way along so exterior shots show it.
        if let Some(car) = link.carriage {
            let mut rider = Rider::new(&link.ride);
            rider.s = link.rail.length() * 0.55;
            let (position, rotation) = rider.carriage_transform(&link.rail);
            if let Some(transform) = link.scene.transform_mut(car) {
                transform.position = position;
                transform.rotation = rotation;
            }
        }
        for shot in &link.shots {
            let view = FrameView {
                scene: &link.scene,
                camera: shot_camera(shot, aspect),
                post: look::for_frame(link.post, 1.0, 0),
                slot: 0,
                next: None,
                cut: 0,
            };
            let path = out.join(format!("{}-{}.png", loaded.name, shot.name));
            headless.capture_to(&view, &path)?;
            println!("{}", path.display());
        }
    }
    Ok(())
}

/// The named shots of the rooms of the third lap in 1936, a few seconds after the goggles went on.
fn film_stills(
    mut world: World,
    headless: &mut Headless,
    out: &Path,
    aspect: f32,
) -> BuildResult<World> {
    const DT: f32 = 1.0 / 60.0;
    for zone in HOUSE..=MINIATURE {
        if world.zone(zone).is_none() {
            continue;
        }
        let mut game = Game::start_in_zone(world, zone)
            .ok_or("a room that is loaded can be started in")?
            .with_goggles_settled();
        for _ in 0..180 {
            game.step(DT, &Input::default());
        }
        game.prepare_frame();
        if let Some(loaded) = game.world().zone(zone) {
            for shot in &loaded.zone.shots {
                let Some(mut view) = game.view(aspect) else {
                    continue;
                };
                view.camera = shot_camera(shot, aspect);
                let path = out.join(format!("{}-{}-1936.png", loaded.name, shot.name));
                headless.capture_to(&view, &path)?;
                println!("{}", path.display());
            }
        }
        world = game.into_world();
    }
    Ok(world)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quality::{QualityPreset, TemporalAa, TemporalChoice};
    use crate::world::LoadOptions;

    /// Median frame time of every preset and TAA mode, drawn in sequence as the window
    /// draws: a walk on the observatory's title (the camera drifting) and the first slide.
    /// `cargo test --release frame_times -- --ignored --nocapture`; needs a GPU and the draft
    /// bakes.
    #[test]
    #[ignore = "a measurement: run by hand"]
    fn frame_times() {
        const FRAMES: usize = 480;
        const WARM: usize = 48;
        const BATCH: usize = 8;
        // The observatory, its slide and the greenhouse below.
        let mut world = World::load_ride(&LoadOptions::default(), 0).expect("the ride builds");
        // Windows within a 1600 x 900 pixel budget: at the budget, a little above it, and a
        // laptop's dense display, where the scene renders within the budget.
        let budget = 1600 * 900;
        for size in [(1600, 900), (1920, 1080), (2560, 1440)] {
            let within = (budget as f32 / (size.0 * size.1) as f32).sqrt().min(1.0);
            let automatic = TemporalChoice::Automatic.resolve(size, budget);
            for preset in QualityPreset::ALL {
                for temporal in TemporalAa::ALL {
                    let mut rendering = Rendering::of(preset, temporal);
                    rendering.settings.render_scale *= within;
                    rendering.settings.upscaled_scale *= within;
                    let Ok(mut headless) = Headless::new(size.0, size.1, rendering) else {
                        eprintln!("no GPU");
                        return;
                    };
                    let mut line = format!(
                        "{}x{} {:<8} {:<8}{}",
                        size.0,
                        size.1,
                        preset.label(),
                        temporal.label(),
                        if temporal == automatic {
                            " (automatic)"
                        } else {
                            "            "
                        }
                    );
                    for scene in 0..2 {
                        let mut game = match scene {
                            0 => Game::start_in_zone(world, 0).map(Game::with_title),
                            _ => Game::start_at_exit(world, 0),
                        }
                        .expect("starts");
                        // Frames in batches, as a window keeps the GPU fed: the time per
                        // frame of each batch is whichever of the CPU and GPU is slower.
                        let mut times = Vec::with_capacity(FRAMES / BATCH);
                        for batch in 0..(FRAMES + WARM) / BATCH {
                            let began = crate::clock::Stopwatch::start();
                            for _ in 0..BATCH {
                                game.step(1.0 / 60.0, &Input::default());
                                game.prepare_frame();
                                let view = game.view(headless.aspect()).expect("a view");
                                headless.draw_live(&view);
                            }
                            headless.finish();
                            if batch >= WARM / BATCH {
                                times.push(began.seconds() * 1000.0 / BATCH as f64);
                            }
                        }
                        times.sort_by(f64::total_cmp);
                        line.push_str(&format!(
                            "  {}: median {:5.2} ms p90 {:5.2} ms",
                            ["walk", "slide"][scene],
                            times[times.len() / 2],
                            times[times.len() * 9 / 10]
                        ));
                        world = game.into_world();
                    }
                    println!("{line}");
                }
            }
        }
    }
}
