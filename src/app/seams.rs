//! Looking at the seams: every change of scene, measured and written out frame by frame.
//!
//! ```text
//! cargo run --release -- --seams out/seams                 # all four rides, eight seams
//! cargo run --release -- --seams out/seams --link slide-cinema-depot
//! ```
//!
//! For each ride the game is started at the slide mouth (or the tram) and played to the next
//! room with no input. Around each change of scene, three seconds of frames are written at
//! thirty a second, and the change itself is measured in two ways: the picture of the old
//! scene against the picture of the new one from the same eye at the same instant (inside the
//! shared tube, or with the shared door leaf filling the view), and the last frame before the change against the first one
//! after, next to the same difference one tick earlier for comparison.
//!
//! The frames are drawn in sequence as the window draws them, temporal anti-aliasing carrying
//! on from frame to frame, so that what TAA does across a change shows. The two scenes at
//! the same instant are each drawn fresh and settled, so they compare like for like.

use std::path::Path;

use crate::game::{Event, Game};
use crate::input::Input;
use crate::links::LINKS;
use crate::quality::Rendering;
use crate::render::{Draw, Headless, write_png};
use crate::world::World;
use crate::zone::BuildResult;

/// The fixed tick of the capture, seconds.
const TICK: f32 = 1.0 / 60.0;
/// Ticks written before and after each change of scene.
const AROUND: usize = 90;
/// Ticks written at the start of a ride and at its end.
const EDGE: usize = 240;
/// Longest ride, in ticks.
const LIMIT: usize = 60 * 240;

/// How much two pictures differ, in 8-bit levels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Difference {
    /// Mean absolute difference over every channel of every pixel.
    pub mean: f32,
    /// Largest difference of any channel.
    pub max: u8,
    /// Share of pixels with a channel more than eight levels apart.
    pub changed: f32,
}

/// The difference between two RGBA8 pictures of the same size.
pub fn difference(a: &[u8], b: &[u8]) -> Difference {
    let (mut sum, mut max, mut changed, mut pixels) = (0u64, 0u8, 0u64, 0u64);
    for (p, q) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0.iter()) {
        let mut worst = 0;
        for c in 0..3 {
            let d = p[c].abs_diff(q[c]);
            sum += u64::from(d);
            worst = worst.max(d);
        }
        max = max.max(worst);
        changed += u64::from(worst > 8);
        pixels += 1;
    }
    let pixels = pixels.max(1) as f32;
    Difference {
        mean: sum as f32 / (pixels * 3.0),
        max,
        changed: changed as f32 / pixels,
    }
}

/// One change of scene, measured.
#[derive(Clone, Debug, PartialEq)]
pub struct Seam {
    /// `<link>-out` or `<link>-in`.
    pub name: String,
    /// Seconds into the ride at which the scene changed.
    pub at: f32,
    /// The old scene against the new one from the same eye at the same instant, where the
    /// game can draw both (every joined ride).
    pub same_instant: Option<Difference>,
    /// The last frame of the old scene against the first frame of the new one.
    pub across: Difference,
    /// The two frames before the change against each other: ordinary motion, for scale.
    pub before: Difference,
}

/// Plays `ride` from its first room to its second and returns the tick at which each change
/// of scene happened and the number of ticks played.
fn rehearse(game: &mut Game, ride: usize, zones: usize) -> BuildResult<(Vec<usize>, usize)> {
    let mut changes = Vec::new();
    let mut stage = game.stage();
    let arrival = (ride + 1) % zones;
    let mut done = None;
    for tick in 0..LIMIT {
        let event = game.step(TICK, &Input::default());
        if game.stage() != stage {
            stage = game.stage();
            changes.push(tick);
        }
        if event == Some(Event::Arrived(arrival)) {
            done = Some(tick);
        }
        // A second of standing in the new room after the arrival.
        if done.is_some_and(|at| tick >= at + 60) {
            return Ok((changes, tick + 1));
        }
    }
    Err(format!("the ride on {} did not arrive", LINKS[ride].name).into())
}

/// Plays ride `ride` and measures its two seams, writing frames under `out` when given.
fn capture_ride(
    world: World,
    ride: usize,
    headless: &mut Headless,
    out: Option<&Path>,
) -> BuildResult<(World, Vec<Seam>)> {
    let zones = world.zones.len().max(1);
    let name = LINKS[ride].name;
    let mut game = Game::start_at_exit(world, ride).ok_or("the ride's first zone is not loaded")?;
    let (changes, ticks) = rehearse(&mut game, ride, zones)?;
    let mut game = Game::start_at_exit(game.into_world(), ride).ok_or("the zone is gone")?;
    let aspect = headless.aspect();

    let mut seams = Vec::new();
    // The two frames before the one being drawn, newest last.
    let mut recent: Vec<Vec<u8>> = Vec::new();
    let mut stage = game.stage();
    // The tick last drawn: a longer gap than two ticks breaks the sequence.
    let mut drawn: Option<usize> = None;
    for tick in 0..ticks {
        game.step(TICK, &Input::default());
        // Also written: getting in at the start and getting out at the end.
        let (boarding, alighting) = (tick < EDGE, tick + EDGE >= ticks);
        let near = changes
            .iter()
            .enumerate()
            .find(|(_, change)| tick + AROUND >= **change && tick <= **change + AROUND);
        let edge_frame = out.is_some() && near.is_none() && tick.is_multiple_of(2);
        if near.is_none() && !(edge_frame && (boarding || alighting)) {
            recent.clear();
            stage = game.stage();
            continue;
        }
        if drawn.is_none_or(|last| tick > last + 2) {
            headless.break_sequence();
        }
        drawn = Some(tick);
        if let (Some(out), None) = (out, near) {
            game.prepare_frame();
            let view = game.view(aspect).ok_or("nothing to draw")?;
            let (dir, frame) = if boarding {
                (format!("{name}-board"), tick / 2)
            } else {
                (format!("{name}-alight"), (tick + EDGE - ticks) / 2)
            };
            let path = out.join(dir).join(format!("f{frame:03}.png"));
            let rgba = headless.capture_as(&view, Draw::Live)?;
            write_png(&path, headless.width(), headless.height(), &rgba)?;
        }
        let Some((index, change)) = near else {
            recent.clear();
            stage = game.stage();
            continue;
        };
        let label = format!("{name}-{}", if index == 0 { "out" } else { "in" });
        game.prepare_frame();
        let view = game.view(aspect).ok_or("nothing to draw")?;
        // The scene that was on screen a tick ago, drawn from where the eye is now, against
        // the new one: each drawn on its own, before the sequence goes on.
        let mut same_instant = None;
        if tick == *change && recent.len() >= 2 {
            same_instant = match game.view_of(stage, aspect) {
                Some(old) => {
                    let old_rgba = headless.capture_as(&old, Draw::Aside)?;
                    let new_rgba = headless.capture_as(&view, Draw::Aside)?;
                    if let Some(out) = out {
                        let (dir, w, h) = (out.join(&label), headless.width(), headless.height());
                        write_png(&dir.join("swap-old-scene.png"), w, h, &old_rgba)?;
                        write_png(&dir.join("swap-new-scene.png"), w, h, &new_rgba)?;
                    }
                    Some(difference(&old_rgba, &new_rgba))
                }
                _ => None,
            };
        }
        let rgba = headless.capture_as(&view, Draw::Live)?;
        if let Some(out) = out
            && (tick + AROUND - change).is_multiple_of(2)
        {
            let frame = (tick + AROUND - change) / 2;
            let path = out.join(&label).join(format!("f{frame:03}.png"));
            write_png(&path, headless.width(), headless.height(), &rgba)?;
        }
        if tick == *change && recent.len() >= 2 {
            seams.push(Seam {
                name: label,
                at: tick as f32 * TICK,
                same_instant,
                across: difference(&recent[recent.len() - 1], &rgba),
                before: difference(&recent[recent.len() - 2], &recent[recent.len() - 1]),
            });
        }
        recent.push(rgba);
        if recent.len() > 2 {
            recent.remove(0);
        }
        stage = game.stage();
    }
    Ok((game.into_world(), seams))
}

/// Measures the seams of `rides` in `world` drawn with `rendering`, writing the frames around
/// each under `out` when given, and prints one line per seam.
pub fn measure(
    mut world: World,
    rides: &[usize],
    out: Option<&Path>,
    size: (u32, u32),
    rendering: Rendering,
) -> BuildResult<Vec<Seam>> {
    let mut headless = Headless::new(size.0, size.1, rendering)?;
    let mut all = Vec::new();
    for ride in rides {
        let (back, seams) = capture_ride(world, *ride, &mut headless, out)?;
        world = back;
        for seam in &seams {
            let same = seam.same_instant.map_or_else(
                || "            n/a".to_owned(),
                |d| format!("mean {:5.3} max {:3}", d.mean, d.max),
            );
            println!(
                "seam {:<34} at {:5.1}s  both scenes at once: {same}   across: mean {:5.3} max {:3}   the tick before: mean {:5.3} max {:3}",
                seam.name,
                seam.at,
                seam.across.mean,
                seam.across.max,
                seam.before.mean,
                seam.before.max,
            );
        }
        all.extend(seams);
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::BakeQuality;
    use crate::quality::{QualityPreset, TemporalAa};
    use crate::world::LoadOptions;

    #[test]
    fn the_difference_of_a_picture_with_itself_is_nothing() {
        let a = vec![10u8, 20, 30, 255, 40, 50, 60, 255];
        let mut b = a.clone();
        assert_eq!(difference(&a, &a), Difference::default());
        b[1] = 40;
        let d = difference(&a, &b);
        assert_eq!(d.max, 20);
        assert!((d.mean - 20.0 / 6.0).abs() < 1e-4 && (d.changed - 0.5).abs() < 1e-6);
    }

    /// Largest mean difference, in 8-bit levels, allowed between the two scenes of a change
    /// drawn from the same eye at the same instant.
    const SAME_MEAN: f32 = 0.3;
    /// The same with TAA, settled on each side. The two scenes place the shared tube or door
    /// at different world positions, up to 200 m from the origin, and Relic builds TAA's
    /// reprojection in single precision: a still camera there reprojects its history up to a
    /// tenth of a pixel off (480 x 270; at the depot, near the origin, a thousandth), so each
    /// side's settled image is softened by an amount that depends on where its scene sits.
    /// Measured: 0.12 to 0.72 with TAA where SMAA and MSAA give 0.03 to 0.12, the farther
    /// scene the softer, while the share of pixels that differ, which a real seam raises, is
    /// the same. Back to [`SAME_MEAN`] once Relic reprojects in double precision.
    const TAA_SAME_MEAN: f32 = 1.0;
    /// Largest share of pixels allowed to differ by more than eight levels there.
    const SAME_CHANGED: f32 = 0.003;

    /// Every change of scene, the tram's included, shows the same picture on both sides, and
    /// the picture moves no more across it than between two ordinary frames: drawn as shipped
    /// (TAA) and with TAA off. Needs a GPU; skipped without one.
    #[test]
    fn every_change_of_scene_shows_the_same_picture() {
        for (temporal, same_mean) in [
            (TemporalAa::default(), TAA_SAME_MEAN),
            (TemporalAa::Off, SAME_MEAN),
        ] {
            let rendering = Rendering::of(QualityPreset::High, temporal);
            if Headless::new(8, 8, rendering).is_err() {
                eprintln!("no GPU: the seams are not measured");
                return;
            }
            let world = World::load(&LoadOptions {
                quality: BakeQuality::Off,
                cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
                only_zone: None,
                only_link: None,
                ..LoadOptions::default()
            })
            .expect("every zone and link builds");
            let rides: Vec<usize> = (0..LINKS.len()).collect();
            let seams =
                measure(world, &rides, None, (480, 270), rendering).expect("every ride arrives");
            assert_eq!(seams.len(), 8, "{seams:?}");
            for seam in &seams {
                let same = seam
                    .same_instant
                    .unwrap_or_else(|| panic!("{}: the two scenes were not compared", seam.name));
                assert!(
                    same.mean < same_mean && same.changed < SAME_CHANGED,
                    "{} ({temporal:?}): the two scenes differ at the change: {same:?}",
                    seam.name
                );
                // The change of scene is no more of a jump than the frames around it.
                assert!(
                    seam.across.mean < seam.before.mean * 2.0 + 1.0,
                    "{} ({temporal:?}): the picture jumps at the change: {seam:?}",
                    seam.name
                );
            }
        }
    }
}
