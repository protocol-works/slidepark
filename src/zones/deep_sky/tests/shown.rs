//! What shows somebody the way who has not found it yet: the light over the stars and in the net, the telescope, and
//! the words about whoever and whatever they look at.

use relic::prelude::*;

use super::super::plan::{self, BACK, BELLY, CAUGHT, EYE, GLOWS, SCOPE, SLIPS, STREAK};
use super::super::state::scope::{Scope, shown_at};
use super::super::state::thing::{At, Thing};
use super::super::state::{FALLING, STARS, Sky};
use super::{TICK, world};
use crate::app::playthrough::{Playthrough, Route};
use crate::assets::Assets;
use crate::interact::film::Acts;
use crate::script::Step;
use crate::shared::Shared;
use crate::zone::{BuildCtx, Zone};
use crate::zones::DEEP_SKY;

/// The room with its stars where they fell.
fn fallen() -> (Zone, Shared<Sky>) {
    let mut assets = Assets::new().with_max_texels(Some(8));
    let mut ctx = BuildCtx {
        assets: &mut assets,
        dir: "deep-sky",
    };
    let (zone, sky) = super::super::raise(&mut ctx).expect("the room builds");
    for (index, star) in sky.borrow_mut().things[..STARS].iter_mut().enumerate() {
        star.left(index);
    }
    (zone, sky)
}

/// Draws the room for a second.
fn draw(zone: &mut Zone, from: f32) {
    let mut animate = zone.animate.take().expect("it moves");
    for tick in 0..60 {
        animate(&mut zone.scene, from + tick as f32 * TICK);
    }
    zone.animate = Some(animate);
}

/// The first two uniforms and the third of everything called `name` that is to be seen.
fn drawn(zone: &Zone, name: &str) -> Vec<[[f32; 4]; 3]> {
    let graph = zone.scene.graph();
    (zone.scene.meshes().iter())
        .filter(|mesh| graph.node(mesh.node).is_some_and(|node| node.name == name))
        .filter(|mesh| graph.world_visible(mesh.node))
        .filter_map(|mesh| mesh.shader.as_ref())
        .map(|shader| [shader.uniforms[0], shader.uniforms[1], shader.uniforms[2]])
        .collect()
}

/// By night light goes up from what is of the sea, and bubbles only do in the sea.
#[test]
fn bubbles_belong_to_the_sea() {
    let (mut zone, sky) = fallen();
    sky.borrow_mut().things[1].wet = true;
    sky.borrow_mut().things[1].at = At::Held;
    draw(&mut zone, 0.0);
    let night = drawn(&zone, "trail");
    assert!(night.len() > 4, "{}", night.len());
    assert!(
        night.iter().any(|[how, ..]| how[2] > 0.0),
        "nothing goes up"
    );
    assert!(night.iter().all(|[.., tail]| tail[3] == 0.0), "bubbles");
    sky.borrow_mut().wet = true;
    draw(&mut zone, 1.0);
    let sea = drawn(&zone, "trail");
    assert!(sea.iter().any(|[.., tail]| tail[3] == 1.0), "no bubbles");
}

/// The net has a light in it for as long as there is a star in it, and none when it is empty.
#[test]
fn an_empty_net_does_not_glow() {
    let (mut zone, sky) = fallen();
    let lit = |zone: &Zone| {
        (zone.scene.point_lights().iter())
            .filter(|light| light.position.distance(CAUGHT) < 1.0)
            .map(|light| light.intensity)
            .sum::<f32>()
    };
    let (mut full, mut time) = (0, 0.0);
    for (at, glows) in [
        (At::Falls(-1.0), false),
        (At::Falls(STREAK + 1.0), true),
        (At::Falls(STREAK + GLOWS - 0.1), true),
        (At::Falls(STREAK + GLOWS + SLIPS - 0.1), false),
        (At::Held, false),
        (At::Shines(BACK), false),
    ] {
        {
            let star = &mut sky.borrow_mut().things[FALLING];
            star.at = at;
            star.pose.position = match at {
                At::Falls(t) => plan::streak(t),
                _ => CAUGHT + Vec3::Y * 9.0,
            };
        }
        draw(&mut zone, time);
        time += 1.0;
        assert_eq!(lit(&zone) > 0.0, glows, "{at:?}");
        full += u32::from(glows);
    }
    assert_eq!(full, 2);
}

/// Over each star that lies where it fell stands a thread of light by night, from the star up past the lawn, and
/// over none that is in a hand or hers.
#[test]
fn a_thread_of_light_stands_over_each_fallen_star() {
    let (mut zone, sky) = fallen();
    sky.borrow_mut().things[FALLING].at = At::Falls(STREAK + 1.0);
    sky.borrow_mut().things[FALLING].pose.position = CAUGHT;
    draw(&mut zone, 0.0);
    draw(&mut zone, 1.0);
    let threads = drawn(&zone, "star-thread");
    assert_eq!(threads.len(), STARS);
    for [from, to, _] in &threads {
        assert!(to[1] > 12.0 && from[3] > 0.3, "{from:?} to {to:?}");
    }
    let deep = threads.iter().filter(|[from, ..]| from[1] < plan::CLOUD);
    assert_eq!(deep.count(), 1, "one comes up through the cloud");
    // In the sea as well, where the third has begun to sink, and with beads that run down to the stars.
    sky.borrow_mut().wet = true;
    sky.borrow_mut().things[FALLING].at = At::Sinks(0.0);
    sky.borrow_mut().things[FALLING].pose.position = CAUGHT - Vec3::Y * 9.0;
    draw(&mut zone, 1.5);
    let threads = drawn(&zone, "star-thread");
    assert_eq!(threads.len(), STARS, "in the sea");
    for [from, to, beads] in &threads {
        assert!(to[1] > 12.0 && from[3] > 0.3 && beads[2] > 0.0, "{from:?}");
    }
    sky.borrow_mut().wet = false;
    sky.borrow_mut().things[0].at = At::Held;
    sky.borrow_mut().things[1].shine(EYE);
    for time in 2..6 {
        draw(&mut zone, time as f32);
    }
    assert_eq!(drawn(&zone, "star-thread").len(), 1);
}

/// Every time it is turned the telescope finds the next star that is missing, and none that is not; its light goes
/// out by itself.
#[test]
fn the_telescope_finds_what_is_missing() {
    let mut stars: [Thing; STARS] = std::array::from_fn(Thing::new);
    for (index, star) in stars.iter_mut().enumerate() {
        star.left(index);
    }
    let mut scope = Scope::default();
    let turn = |scope: &mut Scope, stars: &[Thing]| {
        let (mut acts, mut said) = (Acts::default(), None);
        for tick in 0..60 * 5 {
            let was = scope.way;
            scope.step(TICK, tick == 0, stars, &mut acts);
            assert!(scope.way.angle_between(was) < 0.05, "it jumps");
            said = said.or(acts.toast.take());
        }
        (scope.shines().map(|(star, ..)| star), said.expect("a word"))
    };
    for star in [0, 1, FALLING, 0] {
        let (found, said) = turn(&mut scope, &stars);
        assert_eq!(found, Some(star), "{said}");
        let to = (shown_at(&stars[star]) - SCOPE).normalize();
        assert!(scope.way.angle_between(to) < 0.01, "beside it");
        assert!(to.y > -0.15, "into the grass: {to}");
    }
    stars[1].shine(EYE);
    assert_eq!(turn(&mut scope, &stars).0, Some(FALLING));
    stars[0].at = At::Held;
    assert_eq!(turn(&mut scope, &stars).0, Some(FALLING));
    let mut acts = Acts::default();
    for _ in 0..60 * 9 {
        scope.step(TICK, false, &stars, &mut acts);
    }
    assert_eq!(scope.shines(), None);
    stars[FALLING].shine(BACK);
    let (found, said) = turn(&mut scope, &stars);
    assert!(found.is_none() && said.contains("in your hand"), "{said}");
}

/// An empty place is only talked about where there is something of it to be seen.
#[test]
fn nobody_is_told_of_a_place_they_cannot_see() {
    let mut sky = Sky::default();
    sky.wet = true;
    let berth = sky.berth();
    let seen = |hole: usize, by: Vec3| sky.sees(berth.place(plan::hole(hole).0) + by, hole);
    assert!(seen(BELLY, Vec3::new(0.5, -4.0, 1.0)));
    assert!(seen(EYE, Vec3::new(0.0, -3.0, 5.0)));
    assert!(seen(BACK, Vec3::new(1.0, 1.5, 1.5)));
    // From beside her, lower than her back; through her; and from over the beach, through its rock.
    for by in [
        Vec3::new(1.0, 0.3, 7.0),
        Vec3::new(1.0, -2.0, 7.0),
        Vec3::new(0.0, -9.0, 0.0),
        Vec3::new(3.0, 9.0, 1.0),
    ] {
        assert!(!seen(BACK, by), "{by}");
    }
    assert!(!seen(BELLY, Vec3::new(0.0, 12.0, 0.0)));
    // By night she is a drawing, and one sees it through her, but through no rock.
    let sky = Sky::default();
    let seen = |by: Vec3| sky.sees(berth.place(plan::hole(BACK).0) + by, BACK);
    assert!(seen(Vec3::new(1.0, -2.0, 7.0)) && !seen(Vec3::new(3.0, 9.0, 1.0)));
}

/// Everybody who is here has something to be read about them, in either world, and what the net is for is said.
#[test]
fn everybody_has_a_word() {
    let mut sky = Sky::default();
    for wet in [false, true] {
        sky.wet = wet;
        let mut acts = Acts::default();
        sky.remarks(plan::ARRIVAL + Vec3::Y * 1.6, &mut acts);
        for body in super::super::looks::company::standing() {
            // The six swim while it is the sea.
            if wet && body.y > 2.0 {
                continue;
            }
            let near = |at: Vec3| (at - body).with_y(0.0).length() < 0.1;
            let words = acts.remarks.iter().filter(|word| near(word.at)).count();
            assert_eq!(words, 1, "{body} (sea: {wet})");
        }
        let net = acts
            .remarks
            .iter()
            .find(|word| word.of == "guest with the butterfly net");
        let net = net.expect("they have a word");
        assert!(net.says.contains("Catches what falls"));
        assert!(net.reach > 9.0, "not from the lawn");
        let floats = acts.remarks.iter().find(|word| word.of.contains("parasol"));
        let floats = floats.expect("they have a word");
        let board = plan::ISLANDS[plan::TOWER].at + Vec3::new(0.0, 1.6, -4.0);
        let passes =
            (0..100).any(|k| plan::floats(k as f32 / 100.0).distance(board) < floats.reach);
        assert!(passes, "nobody who stands somewhere can read it");
        for word in &acts.remarks {
            assert!((12..=64).contains(&word.says.len()), "{:?}", word.says);
        }
    }
}

/// The telescope as somebody turns it, and a star let go of right after the switch of the goggles: that was meant for
/// the night they turn to, and it is out of the hand at once.
#[test]
fn what_is_let_go_while_the_goggles_turn_goes_home() {
    let lamp = plan::LAMP + Vec3::Y * plan::LAMP_STAR;
    let mut world = world();
    let room = world.zones[DEEP_SKY].as_mut().expect("it is loaded");
    room.zone.gameplay.solve = vec![
        Step::Wait(plan::LEFT + 0.5),
        Step::Goggles,
        Step::Wait(0.6),
        Step::SwimTo(SCOPE + Vec3::new(1.5, 0.4, 1.2)),
        Step::LookAt(SCOPE),
        Step::Interact,
        Step::Wait(3.0),
        Step::Shot("turned"),
        Step::SwimTo(lamp + Vec3::new(1.6, 0.5, 1.6)),
        Step::LookAtItem(1),
        Step::Interact,
        Step::Wait(0.6),
        Step::SwimTo(Vec3::new(1.0, 5.0, 4.0)),
        Step::Shot("lets-go"),
        Step::Goggles,
        Step::Drop,
        Step::Wait(0.40),
        Step::Shot("gone"),
        Step::Wait(8.0),
        Step::Shot("home"),
    ];
    let mut run = Playthrough::new(world, Route::Zone(DEEP_SKY)).expect("starts");
    let mut seen = Vec::new();
    loop {
        let tick = run.advance().expect("it does not get stuck");
        let hud = run.game.hud();
        let says = |what: &str| hud.toasts.iter().any(|toast| toast.text.contains(what));
        assert!(!says("sails back"), "it was meant for the night");
        assert!(
            !hud.objective.contains("takes no star"),
            "{}",
            hud.objective
        );
        let shot = tick.shot.unwrap_or_default();
        let shot = shot.trim_start_matches("deep-sky-").to_owned();
        match shot.as_str() {
            "turned" => assert!(says("A star, "), "the telescope finds nothing"),
            "gone" => {
                let at = run.game.item_at(1).expect("it is there");
                let far = at.distance(run.game.player().eye());
                assert!(far > 1.6, "{far} m from the eyes");
                assert!(hud.objective.contains("There it goes"), "{}", hud.objective);
            }
            "home" => assert!(hud.objective.contains("Two of her"), "{}", hud.objective),
            _ => {}
        }
        let last = shot == "home";
        seen.push(shot);
        if last {
            break;
        }
    }
    for shot in ["turned", "lets-go", "gone"] {
        assert!(seen.iter().any(|name| name == shot), "never {shot}");
    }
}
