//! The hall's script, played in the game itself: not only does the player get there, what they set
//! out to do on the way happens.

use super::clue;
use crate::bake::BakeQuality;
use crate::game::{Game, Mode};
use crate::interact::spec::{EffectKind, Trigger};
use crate::route::MOUTHS;
use crate::script::ScriptRunner;
use crate::world::{LoadOptions, World};
use crate::zone::Visit;
use crate::zones::HALL;

/// Plays the script of `pick` to the mouth `take`, where `right` is the mouth of the day. Returns
/// how often something was thrown or let go of, and whether the sign was hit.
fn play(pick: usize, right: usize, take: usize) -> (usize, bool) {
    const DT: f32 = 1.0 / 60.0;
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(HALL),
        only_link: None,
        ..LoadOptions::default()
    })
    .expect("the hall builds");
    let zone = &world.zone(HALL).expect("loaded").zone;
    let visit = Visit {
        lit: None,
        reels: 0,
        clue: Some(clue(pick, right)),
        take,
    };
    let mut walk = ScriptRunner::new(zone.revisit.expect("the hall has a script")(&visit));
    let cue = (zone.gameplay.effects.iter())
        .find_map(|effect| match effect.kind {
            EffectKind::Move { node, .. } if effect.trigger == Trigger::Struck(0) => Some(node),
            _ => None,
        })
        .expect("the sign tells the ceiling");
    let mut game = Game::start_in_zone(world, HALL)
        .expect("starts")
        .on_lap_two(pick as u8);
    let (mut thrown, mut held, mut struck) = (0, false, false);
    while !walk.finished() && matches!(game.mode(), Mode::Walk { .. }) {
        let input = walk.tick(DT, &game.player().view()).input;
        if input.throw || input.drop {
            assert!(held, "choice {pick}, mouth {take}: nothing in the hand");
            thrown += 1;
        }
        game.step(DT, &input);
        game.prepare_frame();
        held = game.play().held().is_some();
        let scene = &game.world.zone(HALL).expect("loaded").zone.scene;
        struck |= scene.world_matrix(cue).w_axis.x > 0.5;
    }
    (thrown, struck)
}

/// Whichever wrong mouth it is on the way to, the ball is thrown and the sign is hit.
#[test]
fn on_the_way_to_a_wrong_mouth_the_sign_is_hit() {
    for take in 0..MOUTHS {
        let played = play(0, (take + 4) % MOUTHS, take);
        assert_eq!(played, (1, true), "on the way to mouth {take}");
    }
}

#[test]
fn the_ball_is_in_the_hand_whenever_it_is_let_go() {
    for (pick, take) in [(0, 4), (1, 0), (1, 8), (2, 0), (2, 8)] {
        assert_eq!(play(pick, take, take).0, 1, "choice {pick}, mouth {take}");
    }
}
