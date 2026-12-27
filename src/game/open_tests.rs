//! Rides through an opening, played: the scenes are exchanged in its plane and nowhere else, nothing jumps, and
//! what was lent comes back.

use relic::prelude::*;

use super::{Event, Game, Stage};
use crate::bake::BakeQuality;
use crate::input::Input;
use crate::links::{LINKS, ONWARD, RETURN};
use crate::world::{LoadOptions, World};
use crate::zone::Gate;
use crate::zones::LAST_DOOR;

const TICK: f32 = 1.0 / 60.0;
/// The ride back through the whale, and the last one, out of the clock.
const RIDES: [usize; 2] = [RETURN[0], ONWARD[3]];

fn world(ride: usize) -> World {
    let options = LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        ..LoadOptions::default()
    };
    World::load_ride(&options, ride).expect("the ride and its two rooms build")
}

#[test]
fn a_ride_through_an_opening_is_one_movement_from_room_to_room() {
    for ride in RIDES {
        let def = &LINKS[ride];
        let mut game = Game::start_at_exit(world(ride), ride).expect("its rooms are there");
        let meshes = |game: &Game| game.scene(Stage::Link(ride)).expect("the ride").meshes().len();
        let whole = meshes(&game);
        assert!(whole > 1);
        assert!(game.in_the_open(ride).0, "{}", def.name);
        // Where the eye is in the room it goes out of, whichever scene is on screen.
        let from = |game: &Game| {
            let eye = game.eye().expect("an eye");
            let exit = LINKS[ride].from;
            match game.stage() {
                Stage::Zone(zone) if zone == exit => Some(eye),
                Stage::Link(_) => {
                    let way = (0..4).find(|way| game.place_out(ride, *way).is_some())?;
                    Some(eye.placed(&game.place_out(ride, way)?))
                }
                Stage::Zone(_) => None,
            }
        };
        let gate = (game.world.zone(def.from).expect("loaded").zone.ways_out.iter())
            .find_map(|gate| match gate {
                Gate::Open(gap) => Some(*gap),
                _ => None,
            })
            .expect("an opening");
        let (mut stage, mut before) = (game.stage(), from(&game).expect("in the room"));
        let mut changes = Vec::new();
        let mut arrived = false;
        for _ in 0..(120.0 / TICK) as usize {
            let event = game.step(TICK, &Input::default());
            assert!(game.lent.is_none(), "it is at home while the game moves on");
            game.prepare_frame();
            assert_eq!(meshes(&game), whole, "wherever it is, all of it is there");
            let now = from(&game);
            if game.stage() != stage {
                changes.push(game.stage());
                if let (Stage::Link(_), Some(now)) = (game.stage(), now) {
                    let step = now.at.distance(before.at);
                    assert!(step < 0.24, "{}: the eye jumps {step} m", def.name);
                    let turn = now.turn.angle_between(before.turn);
                    assert!(turn < 0.03, "{}: the head turns by {turn}", def.name);
                    // Before the plane still, and through the opening.
                    let off = now.at - gate.middle;
                    let short = -off.dot(gate.through);
                    assert!((0.0..0.26).contains(&short), "{}: {short}", def.name);
                    let aside = (off + gate.through * short).length();
                    assert!(aside < gate.radius, "{}: {aside}", def.name);
                    assert!(game.lent_scene(ride).is_some());
                }
                stage = game.stage();
            }
            before = now.unwrap_or(before);
            if matches!(event, Some(Event::Arrived(_))) {
                arrived = true;
                break;
            }
        }
        assert!(arrived, "{} arrives", def.name);
        assert_eq!(changes, [Stage::Link(ride), Stage::Zone(def.to)], "{}", def.name);
        let world = game.into_world();
        assert_eq!(world.link(ride).expect("loaded").link.scene.meshes().len(), whole);
    }
}

#[test]
fn whoever_comes_to_the_last_door_in_the_open_stands_where_the_room_begins() {
    let ride = ONWARD[3];
    let mut game = Game::start_at_exit(world(ride), ride).expect("its rooms are there");
    assert_eq!(game.in_the_open(ride), (true, true));
    let mut eye: Option<Vec3> = None;
    for _ in 0..(120.0 / TICK) as usize {
        let event = game.step(TICK, &Input::default());
        if game.stage() == Stage::Zone(LAST_DOOR) {
            let now = game.eye().expect("an eye").at;
            if let Some(before) = eye {
                assert!(now.distance(before) < 0.2, "{before} {now}");
            }
            eye = Some(now);
        }
        if event == Some(Event::Arrived(LAST_DOOR)) {
            let arrival = game.world.zone(LAST_DOOR).expect("loaded").zone.arrival;
            assert!(game.player().feet.distance(arrival.position) < 0.05);
            return;
        }
    }
    panic!("it does not arrive");
}

/// Every other ride is a tube at both its ends, as it was.
#[test]
fn only_these_two_rides_have_an_end_in_the_open() {
    let options = LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        ..LoadOptions::default()
    };
    let world = World::load(&options).expect("every zone and link builds");
    let open: Vec<_> = (0..LINKS.len())
        .filter_map(|link| Some((link, world.link(link)?.link.bore?.open)))
        .filter(|(_, open)| *open != (false, false))
        .collect();
    assert_eq!(open, [(RIDES[0], (true, false)), (RIDES[1], (true, true))]);
}
