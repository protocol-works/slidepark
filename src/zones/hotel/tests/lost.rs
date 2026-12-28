//! Whoever plays it in the wrong order, on purpose: no order may leave them without a way on.

use relic::prelude::*;

use super::super::plan::{DISH, EDGE, GALLERY, HOLLOW, PERCH};
use super::super::state::{
    BALL, BAR_NUTS, BUCKET, CRADLE_POT, PALM_NUTS, PIANO, SPOT_FLOWER, SPOT_SUGAR, STEP_CLIMB,
    STEP_DROP, STEP_PATH, STEP_PLANT,
};
use super::hall;
use super::story::{ABOVE, BELOW, UPSTAIRS, Visit};
use crate::interact::film::state::Taker;
use crate::interact::runtime::Place;
use crate::interact::spec::Pose3;
use crate::player::EYE_HEIGHT;

impl Visit<'_> {
    /// Lets go of whatever is in hand, here and gently.
    fn drop_here(&mut self, item: usize) {
        let from = Pose3::new(self.feet + Vec3::new(0.3, 1.2, -0.5), Quat::IDENTITY);
        (self.rt).release(self.gameplay, item, from, Vec3::ZERO, Vec3::ZERO);
        self.run(1.5);
    }

    fn holds(&self, item: usize) -> bool {
        self.rt.items[item].is_held()
    }

    /// Does what the plain hint says, from wherever the room is now, and no more than that.
    fn plants(&mut self) -> bool {
        if self.is_done(STEP_PLANT) {
            return true;
        }
        for item in 0..PIANO {
            if self.holds(item) && item != BUCKET {
                self.drop_here(item);
            }
        }
        // Today a red bucket hangs on a post, or lies where it was left.
        self.film(false);
        self.run(0.5);
        if !self.holds(BUCKET) {
            if self.rt.there(BUCKET) {
                self.take(BUCKET);
            } else {
                // It stands about in 1936, and shows where by its colour.
                self.film(true);
                self.take(BUCKET);
            }
        }
        self.film(true);
        if !self.coloured(BUCKET) {
            return false;
        }
        let nut = BAR_NUTS.into_iter().find(|nut| self.rt.there(*nut));
        let Some(nut) = nut else {
            return false;
        };
        if let Some(nut) = (self.rt.film.as_ref()).and_then(|film| film.cradled(CRADLE_POT)) {
            self.rt.pass_colour(BUCKET, Taker::Item(nut));
            self.run(2.0);
            return self.is_done(STEP_PLANT);
        }
        if !self.coloured(nut) {
            self.rt.pass_colour(BUCKET, Taker::Item(nut));
        }
        self.drop_here(BUCKET);
        self.take(nut);
        self.rt.cradle(self.gameplay, CRADLE_POT, nut);
        self.run(2.0);
        self.is_done(STEP_PLANT)
    }

    /// Today there is a coconut with a colour to be had up there, in 1936 too.
    fn gets_a_nut(&mut self) -> Option<usize> {
        self.film(false);
        self.run(0.5);
        let nut = PALM_NUTS
            .into_iter()
            .find(|nut| self.holds(*nut) || self.rt.there(*nut))?;
        if !self.holds(nut) {
            self.take(nut);
        }
        self.film(true);
        self.coloured(nut).then_some(nut)
    }
}

/// Everything there is to be done with a thing that is of no use there.
#[derive(Clone, Copy, Debug)]
enum Fate {
    Drops,
    Throws,
    IntoTheOtherYear,
    ToTheFlower,
    ToTheSugar,
    IntoThePot,
}

const FATES: [Fate; 6] = [
    Fate::Drops,
    Fate::Throws,
    Fate::IntoTheOtherYear,
    Fate::ToTheFlower,
    Fate::ToTheSugar,
    Fate::IntoThePot,
];

fn suffer(visit: &mut Visit<'_>, item: usize, fate: Fate, film: bool) {
    let pose = Pose3::new(visit.feet + Vec3::new(0.2, 1.4, -0.4), Quat::IDENTITY);
    match fate {
        Fate::Drops => visit.drop_here(item),
        Fate::Throws => {
            let speed = Vec3::new(-1.5, 2.0, -5.0);
            (visit.rt).release(visit.gameplay, item, pose, speed, Vec3::ZERO);
            visit.run(16.0);
        }
        Fate::IntoTheOtherYear => {
            visit.film(!film);
            visit.run(0.5);
            if visit.holds(item) {
                visit.drop_here(item);
            }
        }
        Fate::ToTheFlower => {
            visit.rt.pass_colour(item, Taker::Spot(SPOT_FLOWER));
            visit.run(1.0);
        }
        Fate::ToTheSugar => {
            visit.rt.pass_colour(item, Taker::Spot(SPOT_SUGAR));
            visit.drop_here(item);
        }
        Fate::IntoThePot => {
            visit.rt.cradle(visit.gameplay, CRADLE_POT, item);
            visit.run(2.0);
        }
    }
}

#[test]
fn whatever_is_done_down_there_a_palm_can_still_be_planted() {
    let (_turn, zone) = hall();
    let mut wrong = Vec::new();
    for item in [BUCKET, BAR_NUTS[0], BAR_NUTS[1]] {
        for film in [false, true] {
            for fate in FATES {
                for then in [
                    None,
                    Some(Fate::Drops),
                    Some(Fate::ToTheFlower),
                    Some(Fate::IntoThePot),
                ] {
                    let mut visit = Visit::new(&zone, 0);
                    visit.film(item != BUCKET);
                    visit.take(item);
                    visit.film(film);
                    if visit.holds(item) {
                        suffer(&mut visit, item, fate, film);
                    }
                    // And the other coconut after it.
                    if let Some(then) = then {
                        visit.film(true);
                        if visit.rt.there(BAR_NUTS[1]) && !visit.holds(BAR_NUTS[1]) {
                            visit.take(BAR_NUTS[1]);
                            suffer(&mut visit, BAR_NUTS[1], then, true);
                        }
                    }
                    if !visit.plants() {
                        wrong.push(format!("{item} in film {film}: {fate:?}, then {then:?}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_second_coconut_does_not_stay_in_the_pot() {
    let (_turn, zone) = hall();
    let mut visit = Visit::new(&zone, 1 << STEP_PLANT);
    visit.feet = BELOW;
    visit.film(true);
    let nut = BAR_NUTS[1];
    visit.take(nut);
    assert!(visit.rt.cradle(&zone.gameplay, CRADLE_POT, nut));
    visit.run(3.0);
    let film = visit.rt.film.as_ref();
    assert!(film.is_some_and(|film| film.cradled(CRADLE_POT).is_none()));
    assert!(
        visit.at(nut).distance(HOLLOW) > 0.4,
        "it is at {}",
        visit.at(nut)
    );
}

#[test]
fn whatever_is_done_up_there_a_coconut_with_a_colour_is_to_be_had() {
    let (_turn, zone) = hall();
    let mut wrong = Vec::new();
    for item in [BUCKET, BALL, PALM_NUTS[0], PALM_NUTS[1], PALM_NUTS[2]] {
        for film in [false, true] {
            for fate in FATES {
                let mut visit = Visit::new(&zone, UPSTAIRS);
                visit.film(false);
                visit.take(item);
                visit.film(film);
                suffer(&mut visit, item, fate, film);
                if visit.gets_a_nut().is_none() {
                    wrong.push(format!("{item} in film {film}: {fate:?}"));
                }
            }
        }
    }
    // All three of them grey, in 1936, all over the place.
    let mut visit = Visit::new(&zone, UPSTAIRS);
    for nut in PALM_NUTS {
        visit.film(false);
        visit.take(nut);
        visit.film(true);
        visit.rt.pass_colour(nut, Taker::Spot(SPOT_SUGAR));
        visit.over_the_rail(nut);
        visit.run(1.0);
    }
    visit.run(12.0);
    assert!(
        visit.gets_a_nut().is_some(),
        "three grey ones and none to be had"
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_piano_takes_the_colour_of_what_is_thrown_at_it() {
    let (_turn, zone) = hall();
    for item in [PALM_NUTS[0], BALL, BUCKET] {
        let mut visit = Visit::new(&zone, UPSTAIRS);
        visit.film(true);
        visit.run(5.0);
        visit.doors([true, false]);
        visit.film(false);
        visit.take(item);
        visit.film(true);
        let from = Vec3::new(PERCH.x + 0.8, GALLERY + 1.5, EDGE + 0.5);
        let to = visit.at(PIANO) - from;
        let speed = to.normalize() * 5.0 + Vec3::Y * 1.2;
        let pose = Pose3::new(from, Quat::IDENTITY);
        (visit.rt).release(&zone.gameplay, item, pose, speed, Vec3::ZERO);
        visit.run(1.5);
        assert!(visit.at(PIANO).y < PERCH.y - 0.5, "{item}: it falls");
        visit.run(12.0);
        assert!(
            visit.is_done(STEP_PATH),
            "{item}: to where the doors send it"
        );
        visit.film(false);
        visit.run(0.5);
        assert!(visit.rt.there(item), "{item} is where it was");
        visit.film(true);
        assert!(visit.last());
        visit.run(12.0);
        assert!(visit.at(PIANO).y < 3.5, "{item}: and on");
    }
}

#[test]
fn whoever_looks_at_the_piano_and_lets_go_has_meant_it_for_the_piano() {
    let (_turn, zone) = hall();
    for x in [-2.6, -1.5, 0.3, 1.3] {
        let mut visit = Visit::new(&zone, UPSTAIRS);
        visit.film(true);
        visit.run(5.0);
        visit.film(false);
        visit.take(PALM_NUTS[0]);
        visit.film(true);
        visit.feet = Vec3::new(x, GALLERY, EDGE + 1.0);
        let eye = visit.feet + Vec3::Y * EYE_HEIGHT;
        visit.look = (visit.at(PIANO) - eye).normalize();
        visit.run(0.2);
        let from = visit.feet + Vec3::new(0.3, 1.2, -0.5);
        let pose = Pose3::new(from, Quat::IDENTITY);
        (visit.rt).release(&zone.gameplay, PALM_NUTS[0], pose, Vec3::ZERO, Vec3::ZERO);
        visit.run(1.2);
        assert!(visit.at(PIANO).y < PERCH.y - 0.5, "from x = {x}");
    }
}

#[test]
fn a_piano_that_has_only_borrowed_its_colour_floats_again_after_a_wrong_way() {
    let (_turn, zone) = hall();
    let mut visit = Visit::new(&zone, UPSTAIRS);
    visit.film(true);
    visit.run(5.0);
    visit.film(false);
    visit.take(BALL);
    visit.film(true);
    let from = Vec3::new(PERCH.x + 0.8, GALLERY + 1.5, EDGE + 0.5);
    let speed = (visit.at(PIANO) - from).normalize() * 5.0 + Vec3::Y * 1.2;
    let pose = Pose3::new(from, Quat::IDENTITY);
    (visit.rt).release(&zone.gameplay, BALL, pose, speed, Vec3::ZERO);
    visit.run(26.0);
    assert!(visit.is_done(STEP_DROP) || !visit.is_done(STEP_PATH));
    let far = visit.at(PIANO).distance(PERCH);
    assert!(far < 0.6, "it is {far} m from where it hangs");
    // And whoever has seen that can do it once more, by hand.
    visit.doors([true, false]);
    visit.wake();
    visit.run(14.0);
    assert!(visit.is_done(STEP_PATH));
}

#[test]
fn lever_three_can_be_pulled_today_and_the_fall_waits_for_1936() {
    let (_turn, zone) = hall();
    let mut visit = Visit::new(&zone, UPSTAIRS);
    visit.film(true);
    visit.doors([true, false]);
    visit.wake();
    visit.run(13.0);
    assert!(visit.is_done(STEP_PATH));
    visit.film(false);
    assert!(visit.last());
    visit.run(6.0);
    assert!(visit.at(PIANO).y > 4.0, "nobody saw it");
    visit.film(true);
    visit.run(12.0);
    assert!(visit.at(PIANO).y < 3.5);
}

#[test]
fn whoever_goes_down_and_away_in_the_middle_of_it_finds_it_as_it_was() {
    let (_turn, zone) = hall();
    let mut visit = Visit::new(&zone, UPSTAIRS);
    visit.film(true);
    visit.doors([true, false]);
    visit.wake();
    // In the middle of the fall it is today, for a while, and they walk down.
    visit.run(2.0);
    visit.film(false);
    visit.feet = BELOW;
    visit.run(20.0);
    visit.film(true);
    visit.run(14.0);
    assert!(
        visit.is_done(STEP_PATH),
        "the piano is at {}",
        visit.at(PIANO)
    );
    visit.feet = ABOVE;
    visit.run(1.0);
    assert!(visit.last());
    visit.run(12.0);
    assert!(visit.at(PIANO).y < 3.5);
}

#[test]
fn a_ball_goes_through_the_house_and_comes_back_up() {
    let (_turn, zone) = hall();
    let mut visit = Visit::new(&zone, UPSTAIRS);
    visit.film(false);
    visit.take(BALL);
    visit.film(true);
    visit.over_the_rail(BALL);
    visit.run(24.0);
    assert!(visit.is_done(STEP_DROP) && visit.is_done(STEP_CLIMB));
    let at = visit.at(BALL);
    assert!(at.y > GALLERY && at.distance(DISH) < 4.0, "it is at {at}");
    assert!(!matches!(visit.rt.items[BALL].place, Place::Held));
}

/// A coconut thrown at the conductor goes its way through the house, and leaves the piano alone.
#[test]
fn what_is_thrown_at_the_conductor_drops_no_piano() {
    let (_turn, zone) = hall();
    let mut visit = Visit::new(&zone, UPSTAIRS);
    visit.film(true);
    visit.run(5.0);
    visit.film(false);
    visit.take(PALM_NUTS[0]);
    visit.film(true);
    visit.feet = Vec3::new(0.9, GALLERY, EDGE + 0.8);
    let eye = visit.feet + Vec3::Y * EYE_HEIGHT;
    visit.look = (Vec3::new(0.0, 6.4, -5.75) - eye).normalize();
    visit.run(0.2);
    let pose = Pose3::new(eye + visit.look * 0.5, Quat::IDENTITY);
    let speed = visit.look * 7.0 + Vec3::Y;
    (visit.rt).release(&zone.gameplay, PALM_NUTS[0], pose, speed, Vec3::ZERO);
    visit.run(9.0);
    let far = visit.at(PIANO).distance(PERCH);
    assert!(far < 0.6, "it is {far} m from where it hangs");
    assert!(!visit.coloured(PIANO));
    assert!(
        visit.is_done(STEP_DROP),
        "but it did fall through the house"
    );
}

/// Every part of a lever is that lever, and nothing else is.
#[test]
fn a_whole_lever_is_one_thing_to_pull() {
    use super::super::state::levers::lever_of;
    let (_turn, zone) = hall();
    for (index, toy) in zone.gameplay.toys.iter().enumerate() {
        let named = match toy.name {
            "lever 1" => Some(0),
            "lever 2" => Some(1),
            _ => None,
        };
        assert_eq!(lever_of(index), named, "{index}: {}", toy.name);
    }
}

/// Whoever does nothing sees the piano come down again by itself.
#[test]
fn the_rope_gives_by_itself() {
    let (_turn, zone) = hall();
    let mut visit = Visit::new(&zone, UPSTAIRS);
    visit.film(true);
    visit.wake();
    visit.run(26.0);
    assert!(visit.at(PIANO).distance(PERCH) < 0.6, "on its rope");
    let mut low = f32::MAX;
    for _ in 0..24 {
        visit.run(0.5);
        low = low.min(visit.at(PIANO).y);
    }
    assert!(low < PERCH.y - 1.5, "it came no lower than {low}");
}
