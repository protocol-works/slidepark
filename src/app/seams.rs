//! Looking at the seams: every change of scene, measured and written out frame by frame.
//!
//! ```text
//! cargo run --release -- --seams out/seams                 # all four rides, eight seams
//! cargo run --release -- --seams out/seams --link slide-cinema-depot
//! ```
//!
//! For each ride the game is started at the slide mouth (or the tram) and played to the next
//! room with no input. The late tram leaves by itself with whoever is in it, so there its shed is played first, by
//! somebody who gets in when they are asked to. Around each change of scene, three seconds of frames are written at
//! thirty a second, and the change itself is measured in two ways: the picture of the old
//! scene against the picture of the new one from the same eye at the same instant (inside the
//! shared tube, or with the shared door leaf filling the view), and the last frame before the change against the first one
//! after, next to the same difference one tick earlier for comparison. The late tram alone goes over from one car into
//! another that is only like it, while the lamps are out: its number says how much of that there is to see.
//!
//! The frames are drawn in sequence as the window draws them, temporal anti-aliasing carrying
//! on from frame to frame, so that what TAA does across a change shows. The two scenes at
//! the same instant are each drawn fresh and settled, so they compare like for like.

use std::path::Path;

use crate::game::{Event, Game, Mode};
use crate::input::Input;
use crate::links::{LATE_TRAM, LINKS};
use crate::quality::Rendering;
use crate::render::{Draw, Headless, write_png};
use crate::route::Later;
use crate::script::ScriptRunner;
use crate::world::World;
use crate::zone::{BuildResult, Visit};
use crate::zones::LAST_DOOR;

/// The fixed tick of the capture, seconds.
const TICK: f32 = 1.0 / 60.0;
/// Ticks written before and after each change of scene.
const AROUND: usize = 90;
/// Ticks written at the start of a ride and at its end.
const EDGE: usize = 240;
/// Longest ride, in ticks, and the evening before the late tram.
const LIMIT: usize = 60 * 900;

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

/// A game about to leave on ride `ride`, and whoever plays it until then.
fn about_to_leave(world: World, ride: usize) -> Option<(Game, Option<ScriptRunner>)> {
    if ride != LATE_TRAM {
        let open = world.link(ride)?.ends.out.is_gap();
        let game = Game::start_at_exit(world, ride)?;
        // What stands round an opening is only there when the ride can be taken.
        let game = match LINKS[ride].to {
            _ if !open => game,
            LAST_DOOR => game.at_later(Later::Late(3)),
            _ => game.all_done_in(Later::Late(1), LINKS[ride].from),
        };
        return Some((game, None));
    }
    let later = Later::Late(1);
    let zone = LINKS[ride].from;
    let game = Game::start_in_zone(world, zone)?.at_later_in(later, zone);
    let visit = Visit { clue: None, reels: 0, lit: Some(1), take: 0 };
    let steps = (game.world.zone(zone)?.zone.revisit?)(&visit);
    Some((game, Some(ScriptRunner::new(steps))))
}

/// What is pressed for the next tick: nothing, or what the walk to the late tram takes.
fn plays(game: &Game, walk: &mut Option<ScriptRunner>) -> Input {
    let Some(walk) = walk.as_mut().filter(|walk| matches!(game.mode(), Mode::Walk { .. }) && !walk.finished()) else {
        return Input::default();
    };
    let mut view = game.player().view();
    view.item = walk.seeks().and_then(|item| game.item_at(item));
    walk.tick(TICK, &view).input
}

/// Plays `ride` from its first room to its second and returns the tick at which each change
/// of scene happened and the number of ticks played.
fn rehearse(game: &mut Game, walk: &mut Option<ScriptRunner>, ride: usize) -> BuildResult<(Vec<usize>, usize)> {
    let mut changes = Vec::new();
    let mut stage = game.stage();
    let arrival = LINKS[ride].to;
    let mut done = None;
    for tick in 0..LIMIT {
        let input = plays(game, walk);
        let event = game.step(TICK, &input);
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
    let stuck = walk.as_ref().map_or(&[][..], ScriptRunner::stuck);
    Err(format!("the ride on {} did not arrive: {:?} at {}, {stuck:?}", LINKS[ride].name, game.mode(), game.player().feet).into())
}

/// Plays ride `ride` and measures its two seams, writing frames under `out` when given.
fn capture_ride(
    world: World,
    ride: usize,
    headless: &mut Headless,
    out: Option<&Path>,
) -> BuildResult<(World, Vec<Seam>)> {
    let name = LINKS[ride].name;
    let (mut game, mut walk) = about_to_leave(world, ride).ok_or("the ride's first zone is not loaded")?;
    let (changes, ticks) = rehearse(&mut game, &mut walk, ride)?;
    let (mut game, mut walk) = about_to_leave(game.into_world(), ride).ok_or("the zone is gone")?;
    let aspect = headless.aspect();

    let mut seams = Vec::new();
    // The two frames before the one being drawn, newest last.
    let mut recent: Vec<Vec<u8>> = Vec::new();
    let mut stage = game.stage();
    // The tick last drawn: a longer gap than two ticks breaks the sequence.
    let mut drawn: Option<usize> = None;
    for tick in 0..ticks {
        let input = plays(&game, &mut walk);
        game.step(TICK, &input);
        // Also written: getting in at the start and getting out at the end.
        let (boarding, alighting) = (walk.is_none() && tick < EDGE, tick + EDGE >= ticks);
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
        if tick == *change && game.stage() == stage {
            return Err(format!("{label}: nothing changes at that moment the second time it is played").into());
        }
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

/// Rides after which drawing starts over with an empty GPU: it would hold every room of the park in the
/// end, beside the park itself.
const FRESH: usize = 4;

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
    for (done, ride) in rides.iter().enumerate() {
        if done > 0 && done.is_multiple_of(FRESH) {
            headless = Headless::new(size.0, size.1, rendering)?;
        }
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
    use crate::game::Stage;
    use crate::quality::{QualityPreset, TemporalAa};
    use crate::world::LoadOptions;
    use crate::zones::ZONES;
    use relic::prelude::*;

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

    /// What a rider may pass through or close by on the way into a room: water and light, the
    /// slide's own tube, and the curtains the cinema's slide comes out of.
    const PASSES: [&str; 9] = [
        "water", "splash", "mist", "ripple", "drip", "shaft", "tube", "slide", "curtains",
    ];

    /// Nothing stands in front of a slide's mouth where the rider comes out, not even a thin pole.
    #[test]
    fn nothing_stands_in_the_riders_way() {
        let mut world = World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: None,
            only_link: None,
            ..LoadOptions::default()
        })
        .expect("every zone and link builds");
        let mut met = std::collections::BTreeSet::new();
        for (ride, def) in LINKS
            .iter()
            .enumerate()
            .filter(|(_, def)| def.name.starts_with("slide"))
        {
            let mut game = Game::start_at_exit(world, ride).expect("the ride's zones are loaded");
            let eye = |game: &Game| game.view(16.0 / 9.0).expect("a view").camera.eye;
            let mut before = (game.stage(), eye(&game));
            let mut caster = None;
            for _ in 0..LIMIT {
                let event = game.step(TICK, &Input::default());
                let now = (game.stage(), eye(&game));
                if now.0 == Stage::Zone(def.to) && now.0 == before.0 {
                    let scene = &game.world.zone(def.to).expect("loaded").zone.scene;
                    let caster = caster.get_or_insert_with(|| scene.raycaster());
                    let way = now.1 - before.1;
                    let across = way.cross(Vec3::Y).normalize_or(Vec3::X);
                    // Closer together than a pole is thick, one fan upright and one level.
                    let fan = (-9..=9).map(|k| 0.03 * k as f32);
                    for off in fan.flat_map(|d| [Vec3::Y * d, across * d]) {
                        let Some(hit) = caster.cast(&Ray::new(before.1 + off, way)) else {
                            continue;
                        };
                        let name = scene.graph().node(hit.tag).map(|n| n.name.clone());
                        let name = name.unwrap_or_default();
                        if hit.distance < way.length() && !PASSES.iter().any(|p| name.contains(p)) {
                            met.insert(format!("{}: '{name}' in {}", def.name, ZONES[def.to].name));
                        }
                    }
                } else {
                    caster = None;
                }
                before = now;
                if matches!(event, Some(Event::Arrived(_))) {
                    break;
                }
            }
            world = game.into_world();
        }
        assert!(met.is_empty(), "{met:#?}");
    }

    /// Largest mean difference, in 8-bit levels, allowed between the two scenes of a change
    /// drawn from the same eye at the same instant.
    const SAME_MEAN: f32 = 0.3;
    /// Largest share of pixels allowed to differ by more than eight levels there.
    const SAME_CHANGED: f32 = 0.003;

    /// Largest mean difference allowed where one car goes over into another in the dark. Without baked light, as
    /// here, it is 40; at final light 27.5: the lit panes outside, which are not in the same places.
    const DARK_MEAN: f32 = 44.0;

    /// Largest mean difference allowed where a ride begins in an opening. The film in it is drawn once more on
    /// its way to the screen, which takes a little of the finest grain off grass and scales.
    const FILMED_MEAN: f32 = 3.5;

    /// Every change of scene, the tram's included, shows the same picture on both sides, and
    /// the picture moves no more across it than between two ordinary frames: drawn as shipped
    /// (TAA) and with TAA off. Needs a GPU; skipped without one.
    #[test]
    fn every_change_of_scene_shows_the_same_picture() {
        let mut seen = Vec::new();
        for temporal in [TemporalAa::default(), TemporalAa::Off] {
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
            // The late tram first, whose way out is the longest, and the others in their order.
            let rides: Vec<usize> = [LATE_TRAM].into_iter().chain((0..LINKS.len()).filter(|ride| *ride != LATE_TRAM)).collect();
            let filmed: Vec<String> = rides
                .iter()
                .filter(|ride| world.link(**ride).is_some_and(|link| link.ends.out.is_gap()))
                .map(|ride| format!("{}-out", LINKS[*ride].name))
                .collect();
            let seams =
                measure(world, &rides, None, (480, 270), rendering).expect("every ride arrives");
            assert_eq!(seams.len(), LINKS.len() * 2, "{seams:?}");
            for seam in &seams {
                let same = seam
                    .same_instant
                    .unwrap_or_else(|| panic!("{}: the two scenes were not compared", seam.name));
                // The late tram goes over into another car while its lamps are out: both are dark, and no more than that.
                if seam.name == format!("{}-out", LINKS[LATE_TRAM].name) {
                    if same.mean >= DARK_MEAN || seam.across.mean >= DARK_MEAN {
                        seen.push(format!("{} ({temporal:?}): too much to see: {seam:?}", seam.name));
                    }
                    continue;
                }
                let differs = if filmed.contains(&seam.name) {
                    same.mean >= FILMED_MEAN
                } else {
                    same.mean >= SAME_MEAN || same.changed >= SAME_CHANGED
                };
                if differs {
                    seen.push(format!(
                        "{} ({temporal:?}): the two scenes differ at the change: {same:?}",
                        seam.name
                    ));
                }
                // The change of scene is no more of a jump than the frames around it.
                if seam.across.mean >= seam.before.mean * 2.0 + 1.0 {
                    seen.push(format!(
                        "{} ({temporal:?}): the picture jumps at the change: {seam:?}",
                        seam.name
                    ));
                }
            }
        }
        assert!(seen.is_empty(), "{}", seen.join("\n"));
    }
}
