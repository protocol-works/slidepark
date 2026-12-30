//! What the room is about: a star let go of at night goes home from anywhere, and bears whoever holds it until
//! then; any other try is answered.

use relic::prelude::*;

use super::super::plan::{self, BACK, BELLY, CAUGHT, CLOUD, EYE, ISLANDS, NET, PUFFS, ROOST};
use super::super::state::air;
use super::super::state::hull::Hull;
use super::super::state::thing::{Around, At, Thing, Wrong};
use super::super::state::view;
use super::super::state::way::in_a_rock;
use super::super::state::words::{Focus, Told};
use super::super::state::{self, FALLING, STARS, Sky};
use super::{Faller, TICK};
use crate::player::EYE_HEIGHT;

fn night(filled: [bool; STARS]) -> Around {
    Around {
        wet: false,
        crossed: false,
        hull: Hull::still(ROOST),
        hangs: true,
        filled,
        time: 0.0,
    }
}

/// A star at `at` that has the sea in it.
fn wet_star(at: Vec3) -> Thing {
    let mut star = Thing::new(0);
    (star.at, star.wet) = (At::Held, true);
    star.pose.position = at;
    star
}

/// From every island and every cloud, high and low, and from between them: whichever places are open, however
/// it was thrown, it goes to the nearest one that is, and through nothing.
#[test]
fn a_star_let_go_at_night_gets_home_from_anywhere() {
    let hands = |at: Vec3, wide: f32| {
        (0..12).flat_map(move |k| {
            let a = k as f32 * 2.399;
            let far = wide * 0.92 * ((k as f32 + 0.5) / 12.0).sqrt();
            [0.4, 1.4, 3.5, 7.0].map(|up| at + Vec3::new(a.cos() * far, up, a.sin() * far))
        })
    };
    let from = (ISLANDS.iter())
        .flat_map(|island| hands(island.at, island.radius))
        .chain((PUFFS.iter()).flat_map(|puff| hands(puff.at, puff.radius)))
        .chain(hands(plan::MIDDLE.with_y(1.0), 30.0))
        .chain(hands(plan::MIDDLE.with_y(CLOUD + 5.0), 30.0))
        .chain([plan::BOARD + Vec3::Y * 1.4]);
    let hull = Hull::still(ROOST);
    let (mut count, mut longest) = (0, 0.0_f32);
    for from in from {
        if in_a_rock(from) || hull.against(from, 0.6).is_some() {
            continue;
        }
        for filled in 0..7_u8 {
            let filled = [0, 1, 2].map(|hole| filled & (1 << hole) != 0);
            for speed in [
                Vec3::ZERO,
                Vec3::new(6.0, 3.0, -4.0),
                Vec3::new(0.0, -7.0, 5.0),
            ] {
                let around = night(filled);
                let mut star = wet_star(from);
                star.lets_go(speed, &around);
                let At::Goes { hole, way, .. } = star.at else {
                    panic!("{from}: {:?}", star.at);
                };
                assert!(!filled[hole], "{from}: into one that is taken");
                assert_eq!(star.wrong, None);
                let place = |hole: usize| ROOST.place(plan::hole(hole).0);
                for other in [BELLY, BACK, EYE] {
                    let nearer = place(other).distance(from) + 0.01 < place(hole).distance(from);
                    assert!(filled[other] || !nearer, "{from}: not to the nearest");
                }
                assert!(way.at(0.0).distance(from) < 0.01);
                assert!(way.at(1.0).distance(place(hole)) < 0.01);
                assert_eq!(way.blocked(&hull), 0, "{from} to {hole}: {way:?}");
                longest = longest.max(way.takes());
                count += 1;
            }
        }
    }
    println!("{count} ways, {longest:.1} s at most");
    assert!(count > 5000 && longest <= 6.0);
}

/// Whoever holds a star that has the sea in it is never let down into the cloud, wherever they are when it
/// gets night, and wherever they look.
#[test]
fn nobody_falls_with_a_star_in_the_hand() {
    for k in 0..400 {
        let a = k as f32 * 2.399;
        let far = (k as f32 * 0.137).fract() * plan::EDGE;
        let high = plan::BED + 0.5 + (k as f32 * 0.293).fract() * 44.0;
        let from = plan::MIDDLE + Vec3::new(a.cos() * far, high, a.sin() * far);
        if in_a_rock(from) || in_a_rock(from + Vec3::Y * 1.7) {
            continue;
        }
        let feet = if from.y < air::BORNE.0 {
            air::above(from)
        } else {
            from
        };
        for look in [Vec3::NEG_Z, Vec3::new(0.0, -0.95, 0.3), Vec3::Y] {
            let mut faller = Faller::at(feet);
            (faller.walks.borne, faller.walks.look) = (true, look);
            faller.walks.velocity = Vec3::new(1.0, -4.0, 0.5);
            let mut last = 0.0;
            for tick in 0..60 * 20 {
                faller.tick(TICK);
                let (feet, speed) = (faller.walks.feet, faller.walks.velocity);
                assert!(feet.y > CLOUD + 2.2, "{from}: down to {feet}");
                assert!(speed.y < 4.0, "{from}: torn up at {speed}");
                assert!(tick < 60 * 5 || feet.y > -0.2, "{from}: hung low at {feet}");
                if tick > 60 * 15 && look != Vec3::new(0.0, -0.95, 0.3) {
                    last = feet.y;
                }
                assert!(feet.y < 45.0);
            }
            assert!(last == 0.0 || last > 5.0, "{from}: only up to {last}");
        }
    }
}

/// Whoever comes down somewhere because the sea or a star let go of them, or a cloud threw them there, has nobody
/// before their eyes.
#[test]
fn one_lands_with_a_free_view() {
    let people = super::super::looks::company::standing();
    for island in &ISLANDS[..plan::BEACH] {
        let lands = island.at + Vec3::new(island.lands.x, 0.0, island.lands.y);
        assert!(
            island.lands.length() < island.radius - 0.9,
            "{lands}: at the edge"
        );
        for body in &people {
            let far = lands.distance(*body);
            assert!(far > 3.2, "{lands}: {far} m from {body}");
        }
    }
}

/// From wherever in the open they are when the sea is gone, or when they let go of a star that bore them, they
/// come down on an island by themselves, at its free place unless they were lower than that.
#[test]
fn whoever_hangs_in_the_night_is_let_down() {
    let hull = Hull::still(ROOST);
    let (mut count, mut close, mut longest) = (0, 0, 0);
    for k in 0..400 {
        let a = k as f32 * 2.399;
        let far = (k as f32 * 0.137).fract().sqrt() * (plan::EDGE - 2.0);
        let high = 1.0 + (k as f32 * 0.293).fract() * 11.0;
        let from = plan::MIDDLE + Vec3::new(a.cos() * far, high, a.sin() * far);
        let inside = |up: f32| in_a_rock(from + Vec3::Y * up);
        if inside(0.0) || inside(1.7) || hull.against(from + Vec3::Y, 1.2).is_some() {
            continue;
        }
        let Some(down) = air::let_down(from, Vec3::ZERO, &hull) else {
            continue;
        };
        let mut faller = Faller::at(from);
        faller.flight = down;
        let mut home = None;
        for tick in 0..60 * 16 {
            faller.tick(TICK);
            let feet = faller.walks.feet;
            let on = (ISLANDS[..plan::BEACH].iter()).find(|island| {
                let off = (feet - island.at).with_y(0.0).length();
                off < island.radius - 0.2 && (-0.4..0.05).contains(&(feet.y - island.at.y))
            });
            if let (Some(island), true) = (on, faller.walks.velocity.y < 0.0) {
                home = Some((tick, feet, island));
                break;
            }
        }
        let (tick, feet, island) = home.unwrap_or_else(|| panic!("{from}: {:?}", faller.walks));
        let lands = island.at + Vec3::new(island.lands.x, 0.0, island.lands.y);
        count += 1;
        close += u32::from((feet - lands).with_y(0.0).length() < 1.2);
        longest = longest.max(tick);
    }
    println!(
        "{close} of {count} at the free place, {:.1} s at most",
        longest as f32 * TICK
    );
    assert!(count > 100 && close * 10 > count * 9, "{close} of {count}");
}

/// Whoever is put back looks level at the star the hints are about, at her when that is right over them, and at the
/// jetty once she comes there. Whoever stands is left as they are, also on the diving board.
#[test]
fn whoever_is_put_back_faces_what_is_next() {
    let hull = Hull::still(ROOST);
    let mut sky = Sky::default();
    for (index, star) in sky.things[..STARS].iter_mut().enumerate() {
        star.left(index);
    }
    let still = |feet: Vec3| view::lands(feet, Vec3::ZERO, &hull);
    let ahead = |sky: &Sky, at: Vec3, to: Vec3| {
        let look = crate::zone::yaw_forward(sky.faces(at));
        look.dot((to - at).with_y(0.0).normalize())
    };
    // From the bed of the sea, and from high over the lawn.
    for from in [Vec3::new(-2.0, plan::BED, 6.0), Vec3::new(4.0, 7.0, 24.0)] {
        assert!(!view::on_land(from), "{from}");
        let at = still(from).expect("they are put back");
        for index in 0..STARS {
            sky.about = Focus(index);
            let star = sky.things[index].marked(index).expect("it is missing");
            let near = (star - at).with_y(0.0).length() < 3.0;
            let to = if near { ROOST.at } else { star };
            assert!(ahead(&sky, at, to) > 0.99, "{from}: star {index}");
        }
        sky.show = state::show::Show::Waits;
        assert!(ahead(&sky, at, plan::MOUTH) > 0.99, "{from}: the jetty");
        sky.show = state::show::Show::Hangs;
    }
    for island in &ISLANDS {
        assert!(view::on_land(island.at), "{}", island.at);
    }
    assert!(view::on_land(plan::BOARD.with_z(plan::BOARD_FROM)));
}

/// In the sea she takes none, and one that was never in it is too heavy: both are said, and which it was.
#[test]
fn a_wrong_try_is_answered() {
    let at = ISLANDS[plan::LAWN].at + Vec3::Y * 1.3;
    for (wet, own, why) in [(true, true, Wrong::Asleep), (false, false, Wrong::Heavy)] {
        let around = Around {
            wet,
            ..night([false; STARS])
        };
        for (index, back) in [(0, "pedal boat"), (1, "lamp post"), (2, "net")] {
            let mut stars: [Thing; STARS] = std::array::from_fn(Thing::new);
            for (k, star) in stars.iter_mut().enumerate() {
                star.left(k);
            }
            stars[index] = wet_star(at);
            stars[index].wet = own;
            stars[index].lets_go(Vec3::ZERO, &around);
            assert!(matches!(stars[index].at, At::Loose(_)));
            if wet {
                // For a moment it might be that the goggles are turning: then it was meant for the night.
                assert_eq!(stars[index].wrong, None);
                assert!(stars[index].parts(at));
                stars[index].wrong = Some(why);
            }
            assert_eq!(stars[index].wrong, Some(why));
            // It is read at once where it goes, and the hints are about that star from there on.
            let mut told = Told::Nothing;
            let said = told.step(TICK, &stars).expect("something is said");
            assert!(said.contains(back), "{said:?}");
            let mut about = Focus(0);
            about.step(Some(plan::ARRIVAL), &told, &stars);
            assert_eq!(about, Focus(index));
        }
    }
}

/// Without a star in the hand the hints are about the one that is nearest, and do not change their minds at
/// every step.
#[test]
fn the_hints_are_about_the_nearest_star() {
    let mut stars: [Thing; STARS] = std::array::from_fn(Thing::new);
    for (k, star) in stars.iter_mut().enumerate() {
        star.left(k);
    }
    let mut about = Focus::default();
    let mut at = |feet: Vec3, stars: &[Thing]| {
        about.step(Some(feet), &Told::Nothing, stars);
        about.0
    };
    assert_eq!(at(plan::ARRIVAL, &stars), 1);
    assert_eq!(at(plan::PEDALO + Vec3::Y * 3.0, &stars), 0);
    assert_eq!(at(ISLANDS[NET].at, &stars), FALLING);
    assert_eq!(
        at(ISLANDS[NET].at - Vec3::X * 6.0, &stars),
        FALLING,
        "that far it stays"
    );
    assert_eq!(at(plan::ARRIVAL - Vec3::X * 3.0, &stars), 1);
    // One that is hers again is nobody's concern.
    stars[1].shine(EYE);
    assert_ne!(at(plan::ARRIVAL - Vec3::X * 3.0, &stars), 1);
}

/// The one that falls has one place where it is to be had: long enough, near enough, and on from there past
/// the rock; and in the sea it is slower than half a swimmer.
#[test]
fn the_falling_star_lies_in_the_net() {
    let mut there = 0;
    let mut last = plan::streak(0.0);
    for tick in 0..(plan::FALLS / TICK) as u32 {
        let t = tick as f32 * TICK;
        let at = plan::streak(t);
        assert!(at.distance(last) / TICK < 62.0);
        last = at;
        there += u32::from(at.distance(CAUGHT) < 0.05);
        assert!(!in_a_rock(at), "{t}: {at}");
    }
    assert!(last.y < CLOUD + 0.6, "it is gone at {last}");
    assert!(there as f32 * TICK > 7.5, "{there} ticks");
    // From where one stands on the rock, and wide of its edge.
    let rock = ISLANDS[NET];
    let out = (CAUGHT - rock.at).with_y(0.0);
    let eye = rock.at + out.normalize() * (rock.radius - 0.7) + Vec3::Y * EYE_HEIGHT;
    assert!(eye.distance(CAUGHT) < 3.0, "{}", eye.distance(CAUGHT));
    assert!(out.length() > rock.radius + 0.3);
    const { assert!(state::thing::DRIFTS <= 1.3) };
}

/// Whoever swims at her, from wherever, is led round her and never gets in: her mouth is shut.
#[test]
fn nobody_swims_into_her() {
    let hull = Hull::still(ROOST);
    for k in 0..150 {
        let (a, b) = (k as f32 * 2.399, (k as f32 * 0.137).fract() * 2.0 - 1.0);
        let way = Vec3::new(a.cos(), b, a.sin()).normalize();
        // At her middle, at her lips and at her tail.
        let to = [Vec3::ZERO, Vec3::NEG_Z * 6.5, Vec3::Z * 4.0][k % 3];
        let to = ROOST.place(to);
        // From the nearest water that way: she is long, and it may lie along her.
        let clear = |far: &f32| {
            let feet = to - way * *far;
            let near = |up: f32| hull.against(feet + Vec3::Y * up, 1.5).is_some();
            ![0.3, 1.0, 1.7].into_iter().any(near)
        };
        let far = (6..90).map(|far| far as f32).find(clear).expect("water");
        let mut faller = Faller::at(to - way * (far + 2.0));
        faller.walks.wet = true;
        let mut worst = (0.0_f32, Vec3::ZERO);
        for _ in 0..60 * 10 {
            // The player pulls at the water, and the room has the last word.
            let walks = &mut faller.walks;
            let on = (to - walks.feet).normalize_or_zero();
            let speed = on * 4.4 + (walks.velocity - on * 4.4) * (-2.4 * TICK).exp();
            (walks.look, walks.velocity) = (on, speed);
            if let Some(speed) = faller.flight.step(TICK, &faller.walks, &mut faller.sag) {
                faller.walks.velocity = speed;
            }
            faller.walks.feet += faller.walks.velocity * TICK;
            let eye = faller.walks.feet + Vec3::Y * EYE_HEIGHT;
            let deep = hull.against(eye, 0.0).map_or(0.0, |(deep, _)| deep);
            if deep > worst.0 {
                worst = (deep, hull.own(eye));
            }
        }
        assert!(worst.0 < 0.15, "{way} to {to}: in her at {worst:?}");
    }
}
