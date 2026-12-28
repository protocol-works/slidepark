//! That what hangs over the deck bears whoever is there when time brings it back: from every place on the airbed that
//! takes them up, from the deck under it, and all the way up again after a fall.

use super::airbed::{along, on_it, says};
use super::*;

/// The upper side of thing `index` as it hangs.
fn hangs(index: usize) -> Vec3 {
    gust::flyer(index, gust::GUST).position
}

/// A place on the airbed that lies on the water or hangs over the deck at `bed`: so far along it, towards the towel,
/// and so far across.
fn place(bed: Vec3, off: (f32, f32)) -> Vec3 {
    let way = along(gust::CARPET);
    bed + way * off.0 + Vec3::Y.cross(way) * off.1
}

/// Walks at the towel, and holds that they get onto it without a fall.
fn walks_onto_the_towel(game: &mut Game, from: &str) {
    let towel = hangs(gust::TOWEL);
    let low = hangs(gust::CARPET).y - 0.12;
    let feet = game.player().feet;
    assert!(feet.y > low, "{from}: they are up there: {feet}");
    let mut way = play(game, vec![Step::LookAt(towel), Step::Stride(0.35)]);
    way.extend(play(game, vec![Step::WalkTo(towel), Step::Wait(0.2)]));
    let fell = way.iter().find(|feet| feet.y < low);
    assert!(fell.is_none(), "{from}: {fell:?}, from {feet}");
    let feet = game.player().feet;
    // Or on it with a foot against the ring.
    let up = feet.y - towel.y;
    assert!((-0.05..0.12).contains(&up), "{from}: {feet}");
}

/// Places all over the airbed, along it and across.
fn places() -> impl Iterator<Item = (f32, f32)> {
    let across = |along: f32| [-0.40, 0.0, 0.40].map(|across| (along, across));
    [-0.85, -0.45, 0.0, 0.45, 0.85].into_iter().flat_map(across)
}

#[test]
fn the_towel_bears_whoever_walks_at_it_from_anywhere_on_the_airbed() {
    for off in places() {
        let mut game = on_it(0.0);
        play(
            &mut game,
            vec![
                Step::WalkTo(place(lies(CALM), off)),
                Step::Goggles,
                Step::Wait(9.0),
            ],
        );
        let feet = game.player().feet;
        let there = place(hangs(gust::CARPET), off);
        assert!(
            (feet - there).with_y(0.0).length() < 0.3,
            "nobody is shoved: {off:?}: {feet}"
        );
        // With the goggles on as well as without them.
        if off.1 == 0.0 {
            play(&mut game, vec![Step::Goggles, Step::Wait(1.0)]);
        }
        walks_onto_the_towel(&mut game, &format!("{off:?}"));
    }
}

#[test]
fn nor_does_anybody_fall_who_walks_about_on_it_on_the_way() {
    let towel = hangs(gust::TOWEL);
    let ahead = towel + (towel - hangs(gust::CARPET)) * 6.0;
    // At the towel from before they start until it stops, and only in the last moments before that.
    for waits in [0.0, 6.6, 7.0, 7.4, 7.8, 8.2, 8.6] {
        let mut game = on_it(0.0);
        play(
            &mut game,
            vec![
                Step::LookAt(ahead.with_y(1.6)),
                Step::Goggles,
                Step::Wait(waits),
            ],
        );
        let low = hangs(gust::CARPET).y - 0.12;
        let way = play(&mut game, vec![Step::Stride(10.0 - waits)]);
        // Where they get to at last is up to them: they go on over the towel and off it.
        let on = way.iter().position(|feet| (feet.y - towel.y).abs() < 0.05);
        let on = on.unwrap_or_else(|| panic!("{waits}: {:?}", way.last()));
        let since = way.iter().position(|feet| feet.y > low).expect("up there");
        let fell = way[since..on].iter().find(|feet| feet.y < low);
        assert!(fell.is_none(), "{waits}: {fell:?}");
    }
    // To and fro on it, across and along.
    let mut game = on_it(0.0);
    let mut steps = vec![Step::Goggles];
    for k in 0..8 {
        let turn = Quat::from_rotation_y(k as f32 * 2.1);
        steps.push(Step::LookAt(turn * (Vec3::X * 40.0) + Vec3::Y * 3.0));
        steps.push(Step::Stride(0.5));
    }
    steps.push(Step::Wait(3.0));
    play(&mut game, steps);
    walks_onto_the_towel(&mut game, "to and fro");
}

/// Somebody on the deck, with the airbed and all the rest still in the air and time standing still.
fn off_halfway() -> Game {
    let mut game = on_it(0.0);
    play(
        &mut game,
        vec![
            Step::LookAt(Vec3::new(2.0, 1.6, -4.0)),
            Step::Goggles,
            Step::Wait(5.4),
            Step::Goggles,
            Step::Wait(0.6),
            Step::WalkTo(START),
            Step::Wait(1.0),
        ],
    );
    let feet = game.player().feet;
    assert!((feet.y - LEDGE).abs() < 0.05, "on the deck: {feet}");
    game
}

/// Where one gets up from the deck, and when the last of the splash has fallen in.
const START: Vec3 = Vec3::new(0.1, LEDGE, -2.0);
const CALM: f32 = 13.0;

/// From the deck up everything that hangs there, to the platform of the slide.
fn climbs(game: &mut Game, from: &str) {
    for index in 0..gust::FLYERS {
        play(game, vec![Step::WalkTo(hangs(index))]);
        // And on each of them, not under it.
        let off = game.player().feet.y - hangs(index).y;
        assert!((-0.15..0.12).contains(&off), "{from}: {off} on {index}");
    }
    let last = Vec3::new(4.75, TOP, -6.75);
    play(game, vec![Step::Jump, Step::WalkTo(last)]);
    let feet = game.player().feet;
    assert!((feet.y - TOP).abs() < 0.05, "{from}: {feet}");
}

#[test]
fn the_airbed_takes_up_whoever_stands_where_it_comes_back_to() {
    for off in [(-0.8, 0.3), (0.0, 0.0), (0.0, -0.45), (0.75, 0.0)] {
        let mut game = off_halfway();
        let spot = place(hangs(gust::CARPET), off).with_y(LEDGE);
        play(&mut game, vec![Step::WalkTo(spot), Step::Wait(0.2)]);
        let feet = game.player().feet;
        assert!(feet.distance(spot) < 0.25, "{off:?}: {feet}");
        let was = (game.player().yaw, game.player().pitch);
        let way = play(&mut game, vec![Step::Goggles, Step::Wait(6.0)]);
        for pair in way.windows(2) {
            let fast = pair[0].distance(pair[1]) / DT;
            assert!(fast < 2.0, "{off:?}: {fast} m/s");
        }
        let now = game.player();
        assert!(
            (now.feet.y - hangs(gust::CARPET).y).abs() < 0.05,
            "{off:?}: {}",
            now.feet
        );
        assert!((now.yaw - was.0).abs() < 1e-3 && (now.pitch - was.1).abs() < 1e-3);
        walks_onto_the_towel(&mut game, &format!("{off:?}"));
    }
}

#[test]
fn every_step_bears_whoever_stood_under_it_when_it_came_back() {
    // The ring and the blue airbed hang past the edge of the deck.
    for index in [gust::TOWEL, gust::CHAIR, gust::RUG, gust::PARASOL] {
        let mut game = off_halfway();
        let under = match index {
            // At its end: under its middle the ring lies on the deck by then.
            gust::TOWEL => Vec3::new(0.95, LEDGE, -4.95),
            _ => hangs(index).with_y(LEDGE),
        };
        play(
            &mut game,
            vec![
                Step::WalkTo(Vec3::new(2.4, LEDGE, -2.4)),
                Step::WalkTo(Vec3::new(2.4, LEDGE, -4.6)),
                Step::WalkTo(under),
            ],
        );
        let feet = game.player().feet;
        assert!(feet.distance(under) < 0.3, "{index}: {feet}");
        play(&mut game, vec![Step::Goggles, Step::Wait(6.0)]);
        let feet = game.player().feet;
        assert!(feet.distance(under) < 0.3, "{index}: {feet}");
        play(&mut game, vec![Step::WalkTo(Vec3::new(2.4, LEDGE, -4.6))]);
        climbs(&mut game, &format!("{index}"));
    }
}

#[test]
fn whoever_falls_onto_the_deck_is_told_where_it_begins_and_gets_up_again() {
    for index in 1..gust::FLYERS {
        let mut game = on_it(0.0);
        play(&mut game, vec![Step::Goggles, Step::Wait(9.0)]);
        let mut steps: Vec<Step> = (0..=index).map(|k| Step::WalkTo(hangs(k))).collect();
        // Off it, over the deck.
        steps.extend([
            Step::LookAt(Vec3::new(2.2, LEDGE + 1.6, -4.0)),
            Step::Stride(1.0),
            Step::Wait(1.5),
        ]);
        play(&mut game, steps);
        let feet = game.player().feet;
        assert!((feet.y - LEDGE).abs() < 0.05, "{index}: {feet}");
        for (at, words) in [
            (hangs(gust::CARPET), "the first step up"),
            (hangs(gust::TOWEL), "The red airbed is the first step"),
        ] {
            play(&mut game, vec![Step::LookAt(at), Step::Wait(0.2)]);
            says(&game, words, true);
        }
        climbs(&mut game, &format!("{index}"));
    }
}
