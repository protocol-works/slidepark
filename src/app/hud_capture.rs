//! Headless images of the game with its HUD: the scripted playthrough composited by Rune, and
//! the tour of every HUD element.
//!
//! Both run the same Rune app as the window, on Rune's headless stepper, so the screenshots
//! show exactly what the window composites: the Relic scene with the Rune HUD over it.

use std::path::Path;

use relic::prelude::Vec3;
use rune::tooling::{HeadlessStepper, HeadlessStepperConfig};
use rune::{Key, KeyEvent, TouchEvent, TouchPhase};

use crate::app::controls::MOUSE_SENSITIVITY;
use crate::app::playthrough::{Playthrough, Route, TICK};
use crate::app::shell::{Shell, Staged};
use crate::app::touch::STICK_RADIUS;
use crate::app::window;
use crate::game::Game;
use crate::hud::demo;
use crate::hud::model::Device;
use crate::hud::theme::MARGIN;
use crate::quality::Quality;
use crate::render::write_png;
use crate::route::Later;
use crate::world::World;
use crate::zone::BuildResult;

/// Frame step of the HUD tour, seconds.
const TOUR_STEP: f64 = 1.0 / 30.0;

/// A headless stepper writing `size` pixels at `dpr` pixels per point.
pub(super) fn stepper(
    shell: Shell,
    size: (u32, u32),
    dpr: f32,
) -> BuildResult<HeadlessStepper<Shell>> {
    let config = HeadlessStepperConfig {
        size: Some((size.0 as f32 / dpr, size.1 as f32 / dpr)),
        scale: dpr,
        gpu_timestamps: false,
        ..HeadlessStepperConfig::default()
    };
    Ok(window::app(shell)?.headless_stepper(config)?)
}

pub(super) fn save(stepper: &mut HeadlessStepper<Shell>, path: &Path) -> BuildResult<()> {
    let frame = stepper.read_rgba_buffer()?;
    write_png(path, frame.width, frame.height, &frame.bytes)
}

/// Plays `route` and writes `NN-<scene>-<mark>.png` into `out` at every marked moment, with
/// the HUD composited over each frame, drawn at `quality`.
pub fn playthrough(
    world: World,
    route: Route,
    out: &Path,
    size: (u32, u32),
    quality: Quality,
    (film, later): (bool, Option<Later>),
) -> BuildResult<()> {
    let run = Playthrough::new(world, route)?
        .with_film(film)
        .at_later(later);
    let shell = Shell::scripted(run, size).with_quality(quality);
    let mut stepper = stepper(shell, size, 1.0)?;
    let mut count = 0;
    loop {
        let tick = stepper.state_mut().advance_script()?;
        // The HUD advances every tick; the scene is only drawn for the frames that are kept.
        stepper.state_mut().draw_scene = tick.shot.is_some();
        stepper.step_by(f64::from(TICK))?;
        if tick.shot.is_none() {
            // Drawing is what moves the rooms. Springs and splashes step from frame to frame and
            // would lag behind if only the pictures counted as frames.
            stepper.state_mut().prepare_frame();
        }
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

/// Safe-area insets of a phone held sideways with its notch on the left, in points
/// (`[top, right, bottom, left]`), for the touch stages of a tour at a phone's density.
const PHONE_SAFE_AREA: [f32; 4] = [0.0, 47.0, 21.0, 47.0];

/// Writes one screenshot per stage of the HUD tour into `out`, `size` pixels at `dpr` pixels
/// per point. At a phone's density (`dpr` of 2 or more) the touch stages also have a phone's
/// safe area.
pub fn tour(world: World, out: &Path, size: (u32, u32), dpr: f32) -> BuildResult<()> {
    let first = world
        .zones
        .iter()
        .position(Option::is_some)
        .ok_or("the tour needs at least one zone loaded")?;
    let game = Game::start_in_zone(world, first).ok_or("the starting zone is not loaded")?;
    let mut stepper = stepper(Shell::play(game, size, None), size, dpr)?;
    for stage in demo::stages() {
        let phone = dpr >= 2.0 && stage.overlays.device == Device::Touch;
        stepper
            .runtime_mut()
            .set_safe_area(if phone { PHONE_SAFE_AREA } else { [0.0; 4] });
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
            thumb(shell, stage.thumb);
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
    live(&mut stepper, out)
}

/// Puts a thumb on the touchscreen's stick where it rests and pushes it `push` stick radii, or
/// lifts every finger for `None`, through the same path a finger on the scene takes.
fn thumb(shell: &mut Shell, push: Option<[f32; 2]>) {
    shell.let_go();
    let Some([dx, dy]) = push else {
        return;
    };
    let screen = shell.screen.get();
    let layout = screen.layout();
    let radius = STICK_RADIUS;
    // Where the faint ring rests (`hud::touch`), in points.
    let at = [
        (MARGIN + layout.safe[3]) * layout.scale + radius,
        screen.size.1 - (MARGIN + layout.safe[2]) * layout.scale - radius,
    ];
    let finger = |phase, at: [f32; 2]| {
        let mut event = TouchEvent::new(1, phase);
        (event.x, event.y, event.w, event.h) = (at[0], at[1], screen.size.0, screen.size.1);
        event
    };
    shell.touch_scene(&finger(TouchPhase::Started, at));
    shell.touch_scene(&finger(
        TouchPhase::Moved,
        [at[0] + dx * radius, at[1] + dy * radius],
    ));
}

/// Turns the player, through the same mouse path the window uses, to look `yaw_offset`
/// radians to the left of `target`.
fn aim(shell: &mut Shell, target: Vec3, yaw_offset: f32) {
    let player = shell.game().player();
    let to = (target - player.eye()).normalize_or_zero();
    let yaw = (-to.x).atan2(-to.z) + yaw_offset;
    let pitch = to.y.clamp(-1.0, 1.0).asin();
    let turn = (yaw - player.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    shell.controls.look(
        -turn / MOUSE_SENSITIVITY,
        -(pitch - player.pitch) / MOUSE_SENSITIVITY,
    );
}

/// The second half of the tour: the real game, no staging. The camera pans across the first
/// puzzle thing still waiting in the zone, so its label is seen tracking it across the frame,
/// then F1 and Esc go through Rune's key path as in the window.
fn live(stepper: &mut HeadlessStepper<Shell>, out: &Path) -> BuildResult<()> {
    {
        let shell = stepper.state_mut();
        shell.staged = None;
        shell.overlays = Default::default();
    }
    // Arriving from the staged depot brings the observatory's title card: let it pass.
    for _ in 0..(8.0 / TOUR_STEP) as usize {
        stepper.step_by(TOUR_STEP)?;
    }
    let target = {
        let game = stepper.state().game();
        let mut first = None;
        game.play()
            .markers(game.hud().zone_index, &game.world, |m| {
                first = first.or(Some(m.at));
            });
        first
    };
    let mut shots = vec![("16-live", None)];
    if let Some(at) = target {
        shots = [0.32_f32, 0.0, -0.32]
            .iter()
            .enumerate()
            .map(|(i, &offset)| {
                (
                    ["16-live-pan-1", "17-live-pan-2", "18-live-pan-3"][i],
                    Some((at, offset)),
                )
            })
            .collect();
    }
    for (name, aim_at) in shots {
        if let Some((at, offset)) = aim_at {
            aim(stepper.state_mut(), at, offset);
        }
        stepper.step_by(TOUR_STEP)?;
        // Let the label's fade settle.
        for _ in 0..30 {
            stepper.step_by(TOUR_STEP)?;
        }
        let path = out.join(format!("{name}.png"));
        save(stepper, &path)?;
        println!("{}", path.display());
    }
    stepper.runtime_mut().key(KeyEvent::from(Key::Function(1)));
    for _ in 0..45 {
        stepper.step_by(TOUR_STEP)?;
    }
    let path = out.join("19-live-stats.png");
    save(stepper, &path)?;
    println!("{}", path.display());
    stepper.runtime_mut().key(KeyEvent::from(Key::Escape));
    for _ in 0..40 {
        stepper.step_by(TOUR_STEP)?;
    }
    let path = out.join("20-live-paused.png");
    save(stepper, &path)?;
    println!("{}", path.display());
    Ok(())
}
