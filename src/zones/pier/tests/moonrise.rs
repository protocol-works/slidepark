//! From the moon in hand to the sky: what the room says when somebody is too early, puts the moon down
//! or leaves it behind, and that it keeps to it.

use super::*;
use crate::zones::pier::plan::REST;

impl Room {
    /// Runs for `seconds` and returns what was said in passing.
    fn hears(&mut self, seconds: f32) -> Vec<&'static str> {
        let mut said = Vec::new();
        for _ in 0..(seconds / self.dt).round() as u32 {
            self.tick();
            said.extend(self.now.film.as_ref().and_then(|film| film.acts.toast));
        }
        said
    }

    fn early(&self) -> bool {
        self.now
            .film
            .as_ref()
            .is_some_and(|f| f.acts.early & 1 != 0)
    }

    fn asked(&self) -> &'static str {
        let film = self.now.film.as_ref();
        film.and_then(|f| f.acts.objective).unwrap_or_default()
    }

    /// The player at the top of the lighthouse, with the moon and the sea.
    pub(super) fn at_the_top(&mut self) {
        for index in 0..4 {
            self.feet = landing(index);
            self.run(4.0);
        }
        assert!(self.did(state::STEP_TIDE));
    }

    fn level(&self) -> f32 {
        self.pier.borrow().tide.level
    }
}

#[test]
fn too_early_a_throw_at_the_seam_is_explained() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    room.feet = landing(1);
    room.run(3.0);
    assert!(room.early(), "nothing to throw at yet");
    room.feet = room.deck();
    room.run(1.0);
    let way = (SEAM - room.now.items[PAPER_MOON].pose.position).normalize();
    room.let_go(PAPER_MOON, way * 5.5 + Vec3::Y * 1.3);
    let said = room.hears(4.0);
    let why = said.iter().filter(|s| s.contains("too low")).count();
    assert_eq!(why, 1, "{said:?}");
    assert!(!room.pier.borrow().through());
}

#[test]
fn the_seam_is_offered_with_the_moon_at_high_water_only() {
    let mut room = Room::new(60.0);
    assert!({
        room.tick();
        room.early()
    });
    room.fetch_the_moon();
    room.run(1.0);
    assert!(room.early());
    room.at_the_top();
    assert!(!room.early());
    room.let_go(PAPER_MOON, Vec3::ZERO);
    room.run(0.2);
    assert!(room.early(), "nothing else is thrown there");
}

#[test]
fn the_moon_stays_where_it_is_put_down_and_the_sea_with_it() {
    for index in 1..4 {
        for push in [
            Vec3::ZERO,
            Vec3::new(0.9, 0.0, 0.4),
            Vec3::new(-0.5, 0.0, -0.9),
        ] {
            let mut room = Room::new(60.0);
            room.fetch_the_moon();
            for landing_ in 0..=index {
                room.feet = landing(landing_);
                room.run(4.0);
            }
            let before = room.level();
            // In front of the player, on the landing.
            room.hand = Vec3::new(0.1, 1.0, -0.3);
            room.run(1.0);
            room.let_go(PAPER_MOON, push);
            room.run(20.0);
            let at = room.now.items[PAPER_MOON].pose.position;
            let off = at - landing(index);
            assert!(
                off.x.abs() < 0.5 && off.z.abs() < 0.5 && off.y < 0.5,
                "landing {index}, {push}: {off}"
            );
            assert!(
                (room.level() - before).abs() < 0.3,
                "{before} to {}",
                room.level()
            );
            assert!(
                room.now.pick_up(PAPER_MOON).is_some(),
                "one can have it back"
            );
        }
    }
}

#[test]
fn the_sea_says_why_it_falls_and_says_it_once() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    room.at_the_top();
    let mut said = Vec::new();
    for _ in 0..2 {
        for index in [2, 1, 0, 1, 2, 3] {
            room.feet = landing(index);
            said.extend(room.hears(4.0));
        }
    }
    let falls = said
        .iter()
        .filter(|s| s.contains("goes down with the moon"));
    assert_eq!(falls.count(), 1, "{said:?}");
}

#[test]
fn the_sea_that_makes_way_for_somebody_says_so() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    room.at_the_top();
    room.let_go(PAPER_MOON, Vec3::ZERO);
    room.run(1.0);
    for index in [2, 1] {
        room.feet = landing(index);
        room.run(1.5);
    }
    room.feet = landing(0);
    let said = room.hears(5.0);
    assert!(
        room.level() < REST + 0.8,
        "it is no higher than they can stand"
    );
    assert!(
        room.asked().contains("makes way for you"),
        "{}",
        room.asked()
    );
    assert!(!said.iter().any(|s| s.contains("goes down with the moon")));
    // Up again, and it is where the moon is.
    for index in 1..4 {
        room.feet = landing(index);
        room.run(3.0);
    }
    assert!(room.level() > HIGH - 0.5, "{}", room.level());
    assert!(
        room.asked().contains("The boat reaches the sky"),
        "{}",
        room.asked()
    );
}

#[test]
fn the_boat_calls_at_high_water_and_the_moon_is_asked_for_after_it() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    room.at_the_top();
    assert!(room.asked().contains("High water"), "{}", room.asked());
    let (mut far, mut rings) = (0.0_f32, 0);
    let rest = plan::BERTHS[2].y;
    for _ in 0..60 * 9 {
        room.tick();
        far = far.max(rest - room.deck().z);
        let film = room.now.film.as_ref().expect("a film set");
        rings += (film.acts.cues.iter())
            .filter(|cue| cue.name == "pier-boat-bell")
            .count();
    }
    assert!(far > 0.1, "it does not pull at its rope: {far}");
    assert!(rings >= 2, "{rings}");
    // Across without the moon: they are told, and come back.
    room.let_go(PAPER_MOON, Vec3::ZERO);
    room.run(1.0);
    room.feet = room.deck();
    room.until("the bridge", 25.0, |pier| {
        matches!(pier.ferry.duty, ferry::Duty::Moored(ferry::Bank::Bridge, _))
    });
    room.feet = BRIDGE;
    room.run(2.0);
    assert!(
        room.asked().contains("as big as the moon"),
        "{}",
        room.asked()
    );
    room.feet = room.deck();
    room.until("the way back", 25.0, |pier| {
        matches!(pier.ferry.duty, ferry::Duty::Moored(ferry::Bank::Tower, _))
    });
}

#[test]
fn a_hint_comes_before_the_answer_and_every_question_has_its_time() {
    let mut room = Room::new(60.0);
    room.film(true);
    room.run(10.0);
    assert!(room.asked().contains("sea of grey paint"));
    room.run(15.0);
    assert!(room.asked().contains("Only the lifebuoy and the ball"));
    room.run(45.0);
    assert!(
        room.asked().contains("hangs at the jetty"),
        "{}",
        room.asked()
    );
}

#[test]
fn nobody_pushes_the_moon_through_the_sky() {
    let mut behind = Vec::new();
    for x in [-5.0_f32, 0.9, 3.3, 5.0] {
        for aside in [0.0, 0.05, 0.2] {
            let mut room = Room::new(60.0);
            room.fetch_the_moon();
            room.feet = landing(0);
            room.now.items[PAPER_MOON].pose.position = Vec3::new(x, 0.3, -11.4);
            room.let_go(PAPER_MOON, Vec3::ZERO);
            room.run(8.0);
            // Somebody wades straight at it, and on.
            let feet = Vec3::new(x + aside, FLOOR, -9.0);
            let mut player =
                crate::player::Player::at(crate::zone::Pose::facing(feet, feet + Vec3::NEG_Z));
            let on = crate::input::Input {
                forward: 1.0,
                ..Default::default()
            };
            for _ in 0..60 * 3 {
                let was = player.feet;
                player.step(room.dt, &on, &room.walkers);
                room.feet = player.feet;
                room.pace = (player.feet - was) / room.dt;
                room.tick();
                player.feet = room.feet;
            }
            room.pace = Vec3::ZERO;
            room.run(5.0);
            let at = room.now.items[PAPER_MOON].pose.position;
            if at.z < CLOTH {
                behind.push(format!("{x} {aside}: {at:.2}"));
            }
        }
    }
    assert!(behind.is_empty(), "behind the sky: {behind:#?}");
}

#[test]
fn held_out_over_the_rail_it_comes_back_or_lands_in_the_boat() {
    // As far as an arm reaches from every landing, to every side that has a rail.
    for index in 1..4 {
        for turn in 0..8_u8 {
            let mut room = Room::new(60.0);
            room.fetch_the_moon();
            for below in 0..=index {
                room.feet = landing(below);
                room.run(4.0);
            }
            let arm = Quat::from_rotation_y(f32::from(turn) * std::f32::consts::FRAC_PI_4);
            let arm = arm * Vec3::new(0.0, 1.02, -0.95);
            // The rail is in its way as it is in the game.
            let chest = Vec3::Y * 1.45;
            let far = (arm - chest).length();
            let way = (arm - chest) / far;
            let hit = (room.walkers).sweep_sphere(landing(index) + chest, 0.22, way, far, None);
            let arm = chest + way * hit.map_or(far, |hit| (hit.distance - 0.01).max(0.0));
            let from = landing(index) + arm;
            room.hand = arm;
            room.run(3.0);
            let before = room.level();
            room.let_go(PAPER_MOON, Vec3::ZERO);
            room.run(12.0);
            let at = room.now.items[PAPER_MOON].pose.position;
            let lies = (at - landing(index)).with_y(0.0).length() < 0.8;
            let boat = (at - room.deck()).with_y(0.0).abs();
            let aboard = boat.x < 0.75 && boat.z < 1.3 && (at.y - room.deck().y) < 0.4;
            let tower = (from - TOWER).with_y(0.0).length() < 2.2;
            assert!(
                lies || aboard || tower,
                "landing {index}, side {turn}: {at:.2}"
            );
            assert!(
                (room.level() - before).abs() < 0.45,
                "landing {index}, side {turn}: {before} to {}",
                room.level()
            );
        }
    }
}

#[test]
fn the_moon_can_go_ahead_into_the_boat_and_sail_along() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    room.at_the_top();
    room.hand = room.deck() - landing(3) + Vec3::new(0.3, 1.1, 0.2);
    room.run(1.0);
    room.let_go(PAPER_MOON, Vec3::ZERO);
    room.run(20.0);
    assert!(room.level() > HIGH - 0.4, "it sinks: {}", room.level());
    room.feet = room.deck() + Vec3::new(-0.3, 0.0, 0.0);
    room.until("the bridge", 25.0, |pier| {
        matches!(pier.ferry.duty, ferry::Duty::Moored(ferry::Bank::Bridge, _))
    });
    let at = room.now.items[PAPER_MOON].pose.position;
    assert!(at.distance(room.deck()) < 1.2, "left behind at {at:.2}");
    room.feet = BRIDGE;
    room.run(10.0);
    assert!(room.level() > HIGH - 0.4, "{}", room.level());
    assert!(room.now.pick_up(PAPER_MOON).is_some());
}

#[test]
fn let_go_in_the_boat_it_lies_in_the_boat() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    room.at_the_top();
    room.feet = room.deck();
    room.hand = Vec3::new(-1.2, 1.1, 0.1);
    room.run(0.5);
    room.let_go(PAPER_MOON, Vec3::ZERO);
    room.until("the bridge", 25.0, |pier| {
        matches!(pier.ferry.duty, ferry::Duty::Moored(ferry::Bank::Bridge, _))
    });
    let at = room.now.items[PAPER_MOON].pose.position;
    assert!(at.distance(room.deck()) < 1.2, "left behind at {at:.2}");
    assert!(room.level() > HIGH - 0.4, "{}", room.level());
}
