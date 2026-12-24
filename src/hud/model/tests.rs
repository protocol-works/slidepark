use super::*;
use crate::hud_state::Toast;
use crate::zones::GREENHOUSE;

fn playing(zone: usize) -> HudState {
    HudState {
        phase: Phase::Playing,
        zone_index: zone,
        ..HudState::default()
    }
}

fn step(tracker: &mut ModelTracker, model: &mut HudModel, hud: &HudState, now: f64) -> bool {
    tracker.update(model, hud, Overlays::default(), [None; MARKERS], None, now)
}

#[test]
fn an_unchanged_state_does_not_ask_for_a_rebuild() {
    let (mut tracker, mut model) = (ModelTracker::default(), HudModel::default());
    let mut hud = playing(0);
    hud.push_toast("Valve open.");
    assert!(step(&mut tracker, &mut model, &hud, 0.0));
    // A toast ageing is not a change the view has to hear about.
    hud.age_toasts(0.5);
    assert!(!step(&mut tracker, &mut model, &hud, 0.1));
}

#[test]
fn the_title_card_comes_on_arrival_and_leaves() {
    let (mut tracker, mut model) = (ModelTracker::default(), HudModel::default());
    step(&mut tracker, &mut model, &playing(1), 10.0);
    assert_eq!(model.card, None, "the card waits for the fade-in");
    step(&mut tracker, &mut model, &playing(1), 11.0);
    assert_eq!(model.card, Some((1, Chapter::Park)));
    assert!(step(&mut tracker, &mut model, &playing(1), 17.0));
    assert_eq!(model.card, None);
    // Riding and arriving somewhere else brings the next card.
    let riding = HudState {
        phase: Phase::Riding,
        zone_index: 1,
        ..HudState::default()
    };
    step(&mut tracker, &mut model, &riding, 20.0);
    step(&mut tracker, &mut model, &playing(2), 30.0);
    step(&mut tracker, &mut model, &playing(2), 31.0);
    assert_eq!(model.card, Some((2, Chapter::Park)));
    assert_eq!(model.seen, [false, true, true, false]);
    // A place already announced is not announced again, until the story has moved on.
    step(&mut tracker, &mut model, &riding, 50.0);
    step(&mut tracker, &mut model, &playing(1), 60.0);
    step(&mut tracker, &mut model, &playing(1), 61.0);
    assert_eq!(model.card, None);
    let home = HudState {
        chapter: Chapter::Home,
        ..playing(1)
    };
    step(&mut tracker, &mut model, &home, 70.0);
    step(&mut tracker, &mut model, &home, 71.0);
    assert_eq!(model.card, Some((1, Chapter::Home)));
    // And a new game starts with nothing said.
    let title = HudState::default();
    step(&mut tracker, &mut model, &title, 80.0);
    step(&mut tracker, &mut model, &playing(1), 81.0);
    step(&mut tracker, &mut model, &playing(1), 82.0);
    assert_eq!(model.card, Some((1, Chapter::Park)));
}

#[test]
fn the_names_on_the_line_turn_before_the_players_eyes() {
    let (mut tracker, mut model) = (ModelTracker::default(), HudModel::default());
    let under = |phase, depth| HudState {
        phase,
        depth,
        chapter: Chapter::Astray,
        ..playing(GREENHOUSE)
    };
    let still = |lost| Signs { lost, turn: None };
    step(&mut tracker, &mut model, &under(Phase::Playing, 0), 0.0);
    assert_eq!(model.signs, still(0));
    // The story moves on during a ride, the line not until the player stands before it.
    step(&mut tracker, &mut model, &under(Phase::Riding, 1), 5.0);
    assert_eq!(model.signs, still(0));
    step(&mut tracker, &mut model, &under(Phase::Playing, 1), 20.0);
    step(&mut tracker, &mut model, &under(Phase::Playing, 1), 22.6);
    assert!(matches!(model.signs.turn, Some((1, 1..))));
    step(&mut tracker, &mut model, &under(Phase::Playing, 1), 30.0);
    assert_eq!(model.signs, still(1));
    // Home again, they all come back, and a new game knows them from the start.
    step(&mut tracker, &mut model, &under(Phase::Playing, 3), 40.0);
    step(&mut tracker, &mut model, &HudState::default(), 41.0);
    assert_eq!(model.signs, still(0));
}

#[test]
fn the_strip_is_up_only_while_there_is_news_on_it() {
    let (mut tracker, mut model) = (ModelTracker::default(), HudModel::default());
    let mut hud = playing(0);
    hud.objective = "Find the wheel";
    step(&mut tracker, &mut model, &hud, 0.0);
    assert!(model.strip && model.fresh);
    step(&mut tracker, &mut model, &hud, 20.0);
    assert!(!model.strip && !model.fresh);
    // A step of the puzzle is news, and so is a ride.
    hud.puzzles[0].done = 1;
    step(&mut tracker, &mut model, &hud, 21.0);
    assert!(model.strip && model.fresh);
    step(&mut tracker, &mut model, &hud, 40.0);
    hud.phase = Phase::Riding;
    step(&mut tracker, &mut model, &hud, 41.0);
    assert!(model.strip);
    step(&mut tracker, &mut model, &hud, 47.0);
    assert!(!model.strip);
    // Where the picture is all there is, it stays away.
    let last = HudState {
        chapter: Chapter::Farewell,
        objective: "Stay",
        ..playing(1)
    };
    step(&mut tracker, &mut model, &last, 60.0);
    assert!(!model.strip);
    step(&mut tracker, &mut model, &last, 61.5);
    assert!(model.card.is_some() && model.bare && model.objective.is_empty());
    step(&mut tracker, &mut model, &last, 80.0);
    assert!(!model.bare && model.objective == "Stay");
}

#[test]
fn a_hint_brings_its_objective_back_for_as_long_as_it_is_up() {
    let (mut tracker, mut model) = (ModelTracker::default(), HudModel::default());
    let mut hud = playing(0);
    hud.objective = "Catch the late tram";
    step(&mut tracker, &mut model, &hud, 0.0);
    step(&mut tracker, &mut model, &hud, 20.0);
    assert!(!model.fresh && model.hint.is_none());
    hud.hint = Some(HintLine { says: "Look at the shelf", more: true });
    step(&mut tracker, &mut model, &hud, 21.0);
    assert!(model.fresh && model.hint == hud.hint);
    hud.hint = None;
    step(&mut tracker, &mut model, &hud, 35.0);
    assert!(!model.fresh && model.hint.is_none());
}

#[test]
fn toasts_keep_their_identity_while_others_come_and_go() {
    let (mut tracker, mut model) = (ModelTracker::default(), HudModel::default());
    let mut hud = playing(0);
    hud.push_toast("One");
    step(&mut tracker, &mut model, &hud, 0.0);
    let first = model.toasts[0].id;
    hud.age_toasts(1.0);
    hud.push_toast("Two");
    step(&mut tracker, &mut model, &hud, 1.0);
    assert_eq!(model.toasts[0].id, first);
    assert_ne!(model.toasts[1].id, first);
    let second = model.toasts[1].id;
    // The first expires; the second keeps its id. The same text again is a new toast.
    hud.toasts.remove(0);
    hud.toasts.push(Toast {
        text: "Two",
        age: 0.0,
        ttl: 4.5,
    });
    step(&mut tracker, &mut model, &hud, 2.0);
    assert_eq!(model.toasts[0].id, second);
    assert_ne!(model.toasts[1].id, second);
}

#[test]
fn the_first_look_at_1936_is_not_labelled_with_the_old_place() {
    let (mut tracker, mut model) = (ModelTracker::default(), HudModel::default());
    for (zone, card) in [(GREENHOUSE, None), (HOUSE, Some((HOUSE, Chapter::Summer)))] {
        let hud = HudState {
            chapter: Chapter::Summer,
            viewer: Viewer::Film,
            ..playing(zone)
        };
        step(&mut tracker, &mut model, &hud, zone as f64 * 20.0);
        step(&mut tracker, &mut model, &hud, zone as f64 * 20.0 + 1.0);
        assert_eq!(model.card, card);
    }
}

#[test]
fn what_the_narrator_says_is_shown_unless_it_is_switched_off() {
    let (mut tracker, mut model) = (ModelTracker::default(), HudModel::default());
    let mut hud = playing(0);
    hud.subtitle = crate::narrator::lines().next();
    let mut show = |narration, hud: &HudState, now| {
        let overlays = Overlays {
            narration,
            ..Overlays::default()
        };
        tracker.update(&mut model, hud, overlays, [None; MARKERS], None, now);
        (model.subtitle.is_some(), model.raised)
    };
    assert_eq!(show(Narration::Voice, &hud, 0.0), (true, true));
    assert_eq!(show(Narration::Subtitles, &hud, 0.1), (true, true));
    assert_eq!(show(Narration::Off, &hud, 0.2), (false, false));
    // Toasts make way for it, and do not come down again when it has gone before them.
    hud.push_toast("Fuse fitted");
    assert_eq!(show(Narration::Voice, &hud, 0.3), (true, true));
    hud.subtitle = None;
    assert_eq!(show(Narration::Voice, &hud, 0.4), (false, true));
    hud.age_toasts(10.0);
    show(Narration::Voice, &hud, 0.5);
    assert_eq!(show(Narration::Voice, &hud, 0.6), (false, false));
}
