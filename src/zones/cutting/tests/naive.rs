//! That whoever does the obvious wrong things gets no further from the way out, is told what is about, and can still
//! finish.

use super::super::plan::{HUBS, stand};
use super::super::play::wind;
use super::*;

/// Round the first wheel to the edge of the pool, and to its far side.
const ROUND_IT: [Vec3; 3] = [
    Vec3::new(-3.1, 0.0, 1.7),
    Vec3::new(-3.1, 0.0, 0.0),
    Vec3::new(-5.0, 0.0, -0.6),
];
/// Between the wheels and the entrance, clear of all of them.
const CLEAR: Vec3 = Vec3::new(1.0, 0.0, 5.6);
/// Between the first wheel and the second, before the pool.
const TILES: [Vec3; 2] = [Vec3::new(-0.8, 0.0, 2.2), Vec3::new(-0.75, 0.0, 0.0)];

/// To the wheel of `bay` from anywhere behind the wheels, and round it from the moment `from` to `to`.
fn turns(bay: Bay, from: f32, to: f32) -> Vec<Step> {
    let mut steps = vec![Step::WalkTo(CLEAR), Step::WalkTo(stand(bay))];
    steps.push(Step::LookAt(HUBS[bay as usize] + Vec3::Y * 0.75));
    steps.extend(wind(bay, from, to));
    steps
}

fn walks_to(way: &[Vec3]) -> Vec<Step> {
    way.iter().copied().map(Step::WalkTo).collect()
}

/// By the lumps of the crown up to number `last` of them.
fn climbs(last: usize) -> Vec<Step> {
    let mut steps = Vec::new();
    for index in 0..=last {
        if index > 0 {
            steps.push(Step::Jump);
        }
        steps.extend(take::clot(index, CROWN).map(Step::WalkTo));
    }
    steps
}

/// Whether what the room says now has `words` in it.
fn told(game: &Game, words: &str) {
    let says = game.hud().objective;
    assert!(says.contains(words), "\"{says}\" and not \"{words}\"");
}

/// Whether it has said something with `words` in it a moment ago, besides that.
fn told_once(game: &Game, words: &str) {
    let toasts = &game.hud().toasts;
    assert!(
        toasts.iter().any(|toast| toast.text.contains(words)),
        "{toasts:?}"
    );
}

#[test]
fn whoever_does_everything_wrong_first_is_led_up_and_gets_out() {
    let bed = lies(CROWN);
    let last = take::RIM - 1;
    let mut game = game();
    let game = &mut game;
    told(game, "up in the picture");

    // The goggles first, in the middle of the room, where they do nothing, and into the picture with them on.
    // Round the table.
    play(game, walks_to(&[Vec3::new(-1.9, 0.0, 14.5), CLEAR]));
    play(game, vec![Step::Goggles, Step::Wait(2.0)]);
    told_once(game, "only runs back with us in the picture");
    told(game, "up in the picture");
    play(game, walks_to(&[TILES[0], TILES[1]]));
    play(game, vec![Step::Wait(1.5)]);
    told_once(game, "It all goes back");
    // The line for what there is to do is the same on both sides of the frame.
    told(game, "up in the picture");
    play(game, walks_to(&[TILES[0]]));
    play(game, vec![Step::Goggles, Step::Wait(2.5)]);

    // The right wheel to its end, and the key off the chair: now it is about getting up, and not about the slide.
    play(game, turns(Bay::Tower, tower::WATER, LONG));
    told(game, "There hangs the key");
    play(
        game,
        vec![
            Step::WalkTo(Vec3::new(6.6, 0.0, 2.4)),
            Step::WalkTo(Vec3::new(6.4, 0.0, -0.3)),
            Step::WalkTo(Vec3::new(4.7, 0.0, -1.0)),
            Step::LookAt(tower::HOOK),
            Step::Interact,
            Step::Wait(0.4),
        ],
    );
    told(game, "by way of the sun deck");
    play(
        game,
        walks_to(&[Vec3::new(6.4, 0.0, -0.3), Vec3::new(6.6, 0.0, 2.4)]),
    );

    // The gust is left where it looks like a stair, over a deck that nobody gets up on.
    play(game, turns(Bay::Deck, gust::MOMENTS[0], gust::GUST));
    play(game, vec![Step::Wait(16.0)]);
    told(game, "the airbed up there comes down");

    // The splash next, up to its end, and leaps there that lead nowhere.
    play(game, turns(Bay::Pool, MOMENTS[0], CROWN));
    play(game, walks_to(&ROUND_IT));
    play(game, climbs(last));
    for _ in 0..4 {
        play(game, vec![Step::Jump, Step::Wait(1.2)]);
    }
    play(game, vec![Step::Wait(0.5)]);
    told(game, "the airbed up there comes down");
    let down: Vec<Vec3> = (0..last)
        .rev()
        .filter_map(|k| take::clot(k, CROWN))
        .collect();
    play(game, walks_to(&down));
    let out = [ROUND_IT[2], ROUND_IT[1], ROUND_IT[0]];
    play(game, walks_to(&out));

    // The airbed comes down on it. Then the goggles beside it for ten seconds: it is gone, and there again.
    play(game, turns(Bay::Deck, gust::GUST, gust::DOWN));
    told(game, "came down from the sun deck");
    play(game, walks_to(&TILES));
    play(
        game,
        vec![Step::LookAt(bed), Step::Goggles, Step::Wait(3.0)],
    );
    told_once(game, "without us on it");
    play(game, vec![Step::Wait(7.0)]);
    told(game, "came down from the sun deck");
    play(game, vec![Step::Goggles, Step::Wait(3.0)]);
    told(game, "came down from the sun deck");

    // Onto it with a hand, and at the wall from there.
    play(
        game,
        vec![Step::LookAt(bed), Step::Interact, Step::Wait(1.0)],
    );
    told(game, "This came from up there");
    for _ in 0..3 {
        play(game, vec![Step::Jump, Step::Wait(1.5)]);
    }
    told(game, "when time runs back");

    // The goggles come off too early. It hangs there, and flies on when they are on again.
    play(game, vec![Step::Goggles, Step::Wait(2.5)]);
    told(game, "where it came from");
    play(game, vec![Step::Goggles, Step::Wait(1.0)]);
    told(game, "when time runs back");
    play(game, vec![Step::Goggles, Step::Wait(8.0)]);
    told(game, "goes up to the chain");
    let ledge = Vec3::new(0.15, LEDGE, -2.5);
    play(
        game,
        vec![Step::Goggles, Step::Wait(0.6), Step::WalkTo(ledge)],
    );
    let hangs = (0..gust::FLYERS).map(|k| gust::flyer(k, gust::GUST).position);
    play(game, hangs.map(Step::WalkTo).collect());
    play(
        game,
        vec![Step::Jump, Step::WalkTo(Vec3::new(4.75, TOP, -6.6))],
    );

    // The slide is dry, and the valve knows when it ran: it is turned back until there is water.
    told(game, "ran earlier");
    play(
        game,
        vec![
            Step::WalkTo(Vec3::new(6.7, TOP, -6.8)),
            Step::LookAt(tower::VALVE),
            Step::Wind {
                turns: 7.0,
                seconds: 9.0,
            },
            Step::Wait(2.0),
        ],
    );
    told(game, "the chain it belongs to");
    play(
        game,
        vec![
            Step::WalkTo(WAY_OUT + Vec3::new(-0.1, 0.0, 1.55)),
            Step::LookAt(tower::PADLOCK),
            Step::Interact,
            Step::Wait(5.0),
            Step::WalkTo(WAY_OUT - Vec3::Z * 0.2),
        ],
    );
    assert!(
        !matches!(game.mode(), Mode::Walk { .. }),
        "{}",
        game.hud().objective
    );
}

#[test]
fn whoever_lets_go_of_the_airbed_on_its_way_can_fetch_it_again() {
    let mut game = game();
    play(&mut game, until("climb-6"));
    play(
        &mut game,
        vec![
            Step::Goggles,
            Step::Wait(3.5),
            Step::Goggles,
            Step::Wait(0.6),
            // Off it, down to the edge of the pool.
            Step::WalkTo(Vec3::new(-3.1, 0.0, 1.2)),
            Step::Wait(3.0),
        ],
    );
    assert!(game.player().feet.y.abs() < 0.03, "{}", game.player().feet);
    told(&game, "by way of the sun deck");
    let mut steps = walks_to(&[ROUND_IT[0]]);
    // It has run back for three seconds and a half, at four fifths of the pace.
    steps.extend(turns(Bay::Deck, gust::DOWN - 2.8, gust::DOWN));
    steps.extend(walks_to(&TILES));
    let bed = lies(CROWN);
    steps.extend([Step::LookAt(bed), Step::Interact, Step::Wait(1.0)]);
    play(&mut game, steps);
    let feet = game.player().feet;
    assert!((feet.y - bed.y).abs() < 0.08, "{feet} {bed}");
}
