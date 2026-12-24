//! A tour of the HUD: one hand-made state per element, for review screenshots.
//!
//! Each stage sets a [`HudState`] as the game would and pairs it with a backdrop (a zone and
//! one of its named shots), so every element can be seen over bright and dark scenes without
//! playing to the moment that produces it.

use crate::goggles::{View, Viewer};
use crate::hud::model::{Device, Overlays, TargetLabel};
use crate::hud_state::{Chapter, HintLine, HudState, Phase, Prompt, PuzzleProgress, STOP_COUNT, Turning};
use crate::narrator;
use crate::zones::{CISTERN, GREENHOUSE, HALL};

/// Display names of the stops, in route order.
const STOP_NAMES: [&str; STOP_COUNT] = ["Observatory", "Greenhouse", "Cinema", "Depot"];

/// One stage of the tour.
#[derive(Clone, Debug)]
pub struct Stage {
    /// File name of its screenshot, without extension.
    pub name: &'static str,
    /// The state the HUD shows.
    pub hud: HudState,
    /// Zone to draw behind it.
    pub zone: usize,
    /// Which of the zone's shots to draw it from.
    pub shot: usize,
    /// A label to pin to the point the shot looks at.
    pub target: Option<TargetLabel>,
    /// Ride progress, for the strip's marker.
    pub ride_progress: f32,
    /// Pause panel and statistics plate.
    pub overlays: Overlays,
    /// Seconds to let the HUD's motion play before the screenshot.
    pub settle: f32,
    /// A thumb on the touchscreen's stick, pushed this far from where it landed (in stick
    /// radii, `+y` down the screen).
    pub thumb: Option<[f32; 2]>,
}

fn puzzles(
    done: [u8; STOP_COUNT],
    total: u8,
    open: [bool; STOP_COUNT],
) -> [PuzzleProgress; STOP_COUNT] {
    std::array::from_fn(|i| PuzzleProgress {
        zone: STOP_NAMES[i],
        done: done[i],
        total,
        solved: open[i],
    })
}

fn playing(zone: usize, objective: &'static str) -> HudState {
    HudState {
        phase: Phase::Playing,
        title_fade: 0.0,
        zone_index: zone,
        zone_name: STOP_NAMES[zone],
        objective,
        reticle: true,
        pointer_captured: true,
        ..HudState::default()
    }
}

fn prompt(verb: &'static str, object: &'static str) -> Prompt {
    Prompt {
        verb,
        object,
        available: true,
        reason: "",
        hold: 0.0,
        wheel: None,
    }
}

/// The stages, in the order they are shown. Later stages build on earlier ones, as play would.
pub fn stages() -> Vec<Stage> {
    let stage = |name, hud: HudState, zone, shot, settle| Stage {
        name,
        hud,
        zone,
        shot,
        target: None,
        ride_progress: 0.0,
        overlays: Overlays::default(),
        settle,
        thumb: None,
    };
    let mut out = Vec::new();

    out.push(stage(
        "01-title",
        HudState {
            phase: Phase::Title,
            title_fade: 1.0,
            title: "SLIDEPARK",
            title_prompt: "Press Enter",
            ..HudState::default()
        },
        0,
        0,
        1.4,
    ));

    let mut arrival = playing(0, "Get the dome's slide running");
    arrival.puzzles = puzzles([0, 0, 0, 0], 3, [false; STOP_COUNT]);
    out.push(stage("02-arrival-card", arrival.clone(), 0, 0, 2.8));

    out.push(stage("03-exploring", arrival.clone(), 0, 1, 5.0));

    let mut pick_up = arrival.clone();
    pick_up.prompt = Some(prompt("Pick up", "handwheel"));
    let mut s = stage("04-prompt", pick_up, 0, 1, 1.2);
    s.target = Some(TargetLabel {
        name: "HANDWHEEL",
        note: "",
    });
    out.push(s);

    let mut blocked = arrival.clone();
    blocked.objective = "Find something to turn the valve";
    blocked.puzzles = puzzles([1, 0, 0, 0], 3, [false; STOP_COUNT]);
    blocked.prompt = Some(Prompt {
        verb: "Turn",
        object: "Sluice valve",
        available: false,
        reason: "Seized. It wants a handwheel.",
        hold: 0.0,
        wheel: None,
    });
    let mut s = stage("05-prompt-blocked", blocked.clone(), 0, 2, 1.6);
    s.target = Some(TargetLabel {
        name: "SLUICE VALVE",
        note: "Seized",
    });
    out.push(s);

    let mut explained = blocked.clone();
    explained.prompt = Some(Prompt {
        verb: "Touch",
        object: "picture on the wall",
        available: false,
        reason: "The film of a way out. It is only as colourful as the park on the table",
        hold: 0.0,
        wheel: None,
    });
    out.push(stage("05-prompt-explains", explained, 0, 2, 1.6));

    let mut holding = blocked.clone();
    holding.objective = "Open the sluice valve";
    holding.carrying = Some("Handwheel");
    holding.puzzles = puzzles([2, 0, 0, 0], 3, [false; STOP_COUNT]);
    holding.prompt = Some(Prompt {
        hold: 0.62,
        wheel: Some(Turning {
            way: -1.0,
            hand: Some(0.6),
        }),
        ..prompt("Turn", "sluice valve")
    });
    let mut s = stage("06-carrying-hold", holding.clone(), 0, 2, 1.6);
    s.target = Some(TargetLabel {
        name: "SLUICE VALVE",
        note: "Hold to turn",
    });
    out.push(s);

    let mut solved = holding.clone();
    solved.objective = "Ride the flume down to the greenhouse";
    solved.carrying = None;
    solved.prompt = None;
    solved.puzzles = puzzles([3, 0, 0, 0], 3, [true, false, false, false]);
    solved.push_toast("Handwheel fitted.");
    solved.push_toast("Valve open. The flume is running.");
    out.push(stage("07-toasts-unlocked", solved.clone(), 0, 0, 1.3));

    let mut riding = solved.clone();
    riding.toasts.clear();
    riding.phase = Phase::Riding;
    riding.zone_name = "Slide";
    riding.objective = "";
    riding.reticle = false;
    let mut s = stage("08-riding", riding, 0, 1, 1.4);
    s.ride_progress = 0.42;
    out.push(s);

    let mut greenhouse = playing(1, "Find the way through the palm house");
    greenhouse.puzzles = puzzles([3, 1, 0, 0], 3, [true, false, false, false]);
    out.push(stage("09-greenhouse-card", greenhouse.clone(), 1, 0, 2.8));

    let mut cinema = playing(2, "Bring the projector back to life");
    cinema.puzzles = puzzles([3, 3, 1, 0], 3, [true, true, false, false]);
    cinema.prompt = Some(prompt("Thread", "film reel"));
    let mut s = stage("10-stats-dark-scene", cinema.clone(), 2, 0, 7.5);
    s.overlays.stats = true;
    s.target = Some(TargetLabel {
        name: "PROJECTOR",
        note: "No film",
    });
    out.push(s);

    let mut depot = playing(3, "Find the tram back up the hill");
    depot.puzzles = puzzles([3, 3, 3, 0], 3, [true, true, true, false]);
    depot.carrying = Some("Fuse");
    let mut s = stage("11-paused", depot.clone(), 3, 0, 7.5);
    s.overlays.paused = true;
    s.overlays.stats = true;
    out.push(s);

    // The second lap, whose signs go on reading from the map, and the end of it.
    let lap_two = |zone, objective, chapter, viewer| {
        let mut hud = playing(zone, objective);
        hud.puzzles = puzzles([3; STOP_COUNT], 3, [true; STOP_COUNT]);
        (hud.chapter, hud.viewer) = (chapter, viewer);
        hud.turns_to = (viewer != Viewer::Then).then_some(View::Then);
        hud
    };
    let back = "Somebody left something on the desk.";
    let hud = lap_two(0, back, Chapter::Astray, Viewer::None);
    out.push(stage("12-welcome-back", hud, 0, 0, 2.8));
    let mut under = lap_two(GREENHOUSE, "", Chapter::Astray, Viewer::Now);
    (under.zone_index, under.depth, under.phase) = (HALL, 2, Phase::Riding);
    (under.zone_name, under.reticle) = ("Slide", false);
    let mut s = stage("13-off-the-line", under.clone(), HALL, 0, 1.4);
    s.ride_progress = 0.4;
    out.push(s);
    (under.phase, under.zone_name, under.reticle) = (Phase::Playing, "Landing hall", true);
    // Off the ride, and while the names on the line are turning.
    out.push(stage("14-the-line-forgets", under, HALL, 0, 2.6));
    let home = "Put the goggles on for one last look.";
    let hud = lap_two(GREENHOUSE, home, Chapter::Home, Viewer::Now);
    // Once the card has gone.
    out.push(stage("15-last-look", hud, GREENHOUSE, 0, 7.5));
    let hud = lap_two(GREENHOUSE, "", Chapter::Farewell, Viewer::Then);
    out.push(stage("16-farewell", hud, GREENHOUSE, 0, 2.8));

    // What the hint key says on the last lap: that there is one, and line by line.
    let hints = [
        ("hint-0-offer", ""),
        ("hint-1-nudge", "Hands are shy of the air above their collars. The shelf at the back has a tag for that."),
        ("hint-2-thing", "The headphones on the lost-property shelf belong to the one with the Walkman."),
        (
            "hint-3-plain",
            "Press V until the shed is empty, take the headphones from the shelf with E, press V until the queue is there, and use them on the one with the Walkman.",
        ),
    ];
    for (k, (name, says)) in hints.into_iter().enumerate() {
        let mut hud = playing(3, "Catch the late tram.");
        (hud.chapter, hud.viewer) = (Chapter::Late, Viewer::Now);
        hud.hint = Some(HintLine { says, more: k < 3 });
        out.push(stage(name, hud, 3, 0, if k == 0 { 9.0 } else { 1.6 }));
    }

    // The same moments after the game controller was used: its buttons replace the keys.
    let pad = |mut s: Stage| {
        s.overlays.device = Device::Pad;
        s
    };
    let title = out[0].hud.clone();
    out.push(pad(stage("pad-1-title", title, 0, 0, 1.4)));
    // Long enough for the arrival card, which coming back from the title brings, to leave.
    let mut pick_up = arrival.clone();
    pick_up.prompt = Some(prompt("Pick up", "handwheel"));
    let mut s = stage("pad-2-prompt", pick_up, 0, 1, 7.0);
    s.target = Some(TargetLabel {
        name: "HANDWHEEL",
        note: "",
    });
    out.push(pad(s));
    let mut s = stage("pad-3-carrying-hold", holding, 0, 2, 1.6);
    s.target = Some(TargetLabel {
        name: "SLUICE VALVE",
        note: "Hold to turn",
    });
    out.push(pad(s));
    let mut depot_clip = depot;
    depot_clip.prompt = Some(prompt("Fit fuse in", "clip"));
    out.push(pad(stage(
        "pad-4-carrying-prompt",
        depot_clip.clone(),
        3,
        1,
        7.5,
    )));
    let mut s = stage("pad-5-paused", depot_clip.clone(), 3, 0, 1.6);
    s.overlays.paused = true;
    out.push(pad(s));

    // And on a touchscreen: the on-screen stick and buttons, and the touch names.
    let touch = |mut s: Stage| {
        s.overlays.device = Device::Touch;
        s
    };
    let title = out[0].hud.clone();
    out.push(touch(stage("touch-1-title", title, 0, 0, 1.4)));
    let mut s = stage("touch-2-prompt", pick_up_again(&arrival), 0, 1, 7.0);
    s.target = Some(TargetLabel {
        name: "HANDWHEEL",
        note: "",
    });
    out.push(touch(s));
    let mut s = stage("touch-3-walking", arrival.clone(), 0, 0, 1.2);
    s.thumb = Some([0.35, -0.8]);
    out.push(touch(s));
    let mut s = stage("touch-4-running", arrival, 0, 0, 0.8);
    s.thumb = Some([0.1, -1.4]);
    out.push(touch(s));
    let mut s = stage("touch-5-carrying-hold", holding_valve(), 0, 2, 1.6);
    s.target = Some(TargetLabel {
        name: "SLUICE VALVE",
        note: "Hold to turn",
    });
    out.push(touch(s));
    out.push(touch(stage(
        "touch-6-carrying-prompt",
        depot_clip.clone(),
        3,
        1,
        2.0,
    )));
    let mut s = stage("touch-7-riding", riding_down(), 0, 1, 1.4);
    s.ride_progress = 0.42;
    out.push(touch(s));
    let mut s = stage("touch-8-paused", depot_clip, 3, 0, 1.6);
    s.overlays.paused = true;
    out.push(touch(s));
    // On an iPhone's browser: the one-time card about adding the park to the Home Screen.
    let mut s = touch(stage("touch-9-home-hint", out[0].hud.clone(), 0, 0, 1.4));
    s.overlays.home_hint = true;
    out.push(s);

    // What the narrator says: over a bright picture and a dark one, a long line, a toast that has
    // to make way, and between two thumbs.
    let bright = saying("palms-taller", GREENHOUSE);
    out.push(stage("narrator-1-bright", bright, GREENHOUSE, 0, 9.0));
    let mut dark = saying("cistern-wait", GREENHOUSE);
    dark.zone_index = CISTERN;
    out.push(stage("narrator-2-dark", dark, CISTERN, 0, 9.0));
    let mut with_toast = saying("late-lost", 0);
    with_toast.push_toast("Narrator: voice and subtitles");
    out.push(stage("narrator-3-with-toast", with_toast, 0, 1, 1.6));
    let long = saying("dome-wheel", 0);
    out.push(touch(stage("narrator-4-touch", long, 0, 1, 1.6)));
    out
}

/// On foot in `zone` while the narrator says the line called `id`.
fn saying(id: &str, zone: usize) -> HudState {
    let mut hud = playing(zone, "");
    hud.subtitle = narrator::lines().find(|line| line.id == id);
    hud
}

/// The handwheel under the reticle, from `arrival`.
fn pick_up_again(arrival: &HudState) -> HudState {
    let mut pick_up = arrival.clone();
    pick_up.prompt = Some(prompt("Pick up", "handwheel"));
    pick_up
}

/// Turning the sluice valve, part way, with the handwheel's step done.
fn holding_valve() -> HudState {
    let mut holding = playing(0, "Open the sluice valve");
    holding.puzzles = puzzles([2, 0, 0, 0], 3, [false; STOP_COUNT]);
    holding.carrying = Some("Handwheel");
    holding.prompt = Some(Prompt {
        hold: 0.62,
        wheel: Some(Turning {
            way: -1.0,
            hand: Some(0.6),
        }),
        ..prompt("Turn", "sluice valve")
    });
    holding
}

/// On the first slide.
fn riding_down() -> HudState {
    let mut riding = playing(0, "");
    riding.phase = Phase::Riding;
    riding.zone_name = "Slide";
    riding.reticle = false;
    riding.puzzles = puzzles([3, 0, 0, 0], 3, [true, false, false, false]);
    riding
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tour_shows_every_element_at_least_once() {
        let stages = stages();
        let any = |f: &dyn Fn(&Stage) -> bool| stages.iter().any(f);
        assert!(any(&|s| s.hud.phase == Phase::Title));
        assert!(any(&|s| s.hud.phase == Phase::Riding));
        assert!(any(&|s| s.hud.prompt.is_some_and(|p| p.available)));
        assert!(any(&|s| s.hud.prompt.is_some_and(|p| !p.available)));
        assert!(any(&|s| s.hud.prompt.is_some_and(|p| p.hold > 0.0)));
        assert!(any(&|s| s.hud.carrying.is_some()));
        assert!(any(&|s| !s.hud.toasts.is_empty()));
        assert!(any(&|s| s.target.is_some()));
        assert!(any(&|s| s.hud.subtitle.is_some() && s.hud.toasts.is_empty()));
        assert!(any(
            &|s| s.hud.subtitle.is_some() && !s.hud.toasts.is_empty()
        ));
        for says in [false, true] {
            assert!(any(&|s| s.hud.hint.is_some_and(|line| line.more && line.says.is_empty() != says)));
        }
        assert!(any(&|s| s.overlays.stats));
        assert!(any(&|s| s.overlays.paused));
        for device in [Device::Pad, Device::Touch] {
            assert!(any(&|s| s.overlays.device == device && s.overlays.paused));
            assert!(any(
                &|s| s.overlays.device == device && s.hud.phase == Phase::Title
            ));
        }
        assert!(any(
            &|s| s.overlays.device == Device::Touch && s.hud.carrying.is_some()
        ));
        assert!(any(&|s| s.overlays.home_hint && s.hud.phase == Phase::Title));
        let mut names: Vec<_> = stages.iter().map(|s| s.name).collect();
        names.dedup();
        assert_eq!(names.len(), stages.len(), "stage names are file names");
    }
}
