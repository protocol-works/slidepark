//! Headless image output: the numbered screenshots of the scripted playthrough and the sheet
//! of every scene's named shots. Both draw through the same renderer and post chain as the
//! window.

use std::path::Path;

use crate::app::playthrough::{Playthrough, Route};
use crate::game::shot_camera;
use crate::links::Rider;
use crate::look;
use crate::render::{FrameView, Headless};
use crate::world::World;
use crate::zone::BuildResult;

/// Plays `route` and writes `NN-<scene>-<mark>.png` into `out` at every marked moment.
pub fn playthrough(world: World, route: Route, out: &Path, size: (u32, u32)) -> BuildResult<()> {
    let mut headless = Headless::new(size.0, size.1)?;
    let mut run = Playthrough::new(world, route)?;
    let mut count = 0;
    loop {
        let tick = run.advance()?;
        if let Some(name) = tick.shot {
            count += 1;
            run.game.prepare_frame();
            let view = run.game.view(headless.aspect()).ok_or("nothing to draw")?;
            let path = out.join(format!("{count:02}-{name}.png"));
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

/// Writes `<scene>-<shot>.png` into `out` for every named shot of every loaded zone and link.
pub fn shots(mut world: World, out: &Path, size: (u32, u32)) -> BuildResult<()> {
    let mut headless = Headless::new(size.0, size.1)?;
    let aspect = headless.aspect();
    for loaded in world.zones.iter_mut().flatten() {
        if let Some(animate) = &mut loaded.zone.animate {
            animate(&mut loaded.zone.scene, 0.0);
        }
        for shot in &loaded.zone.shots {
            let view = FrameView {
                scene: &loaded.zone.scene,
                camera: shot_camera(shot, aspect),
                post: look::for_frame(loaded.zone.post, 1.0, 0),
                slot: 0,
                next: None,
            };
            let path = out.join(format!("{}-{}.png", loaded.name, shot.name));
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
            };
            let path = out.join(format!("{}-{}.png", loaded.name, shot.name));
            headless.capture_to(&view, &path)?;
            println!("{}", path.display());
        }
    }
    Ok(())
}
