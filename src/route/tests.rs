//! The ways through the park, lap after lap.

use super::*;
use crate::zones::ZONES;

/// Takes `exit` of `zone` and returns the zone it leads to.
fn take(route: &mut Route, zone: usize, exit: usize) -> usize {
    let link = route.leads(zone, exit).expect("a way on");
    assert_eq!(LINKS[link].from, zone, "the ride leaves the room it is in");
    route.ridden(link, 4321);
    LINKS[link].to
}

/// A route that has just reached the hall for the first time.
fn in_the_hall(seed: u32) -> Route {
    let mut route = Route::Park;
    route.ridden(TRAM, seed);
    assert_eq!(take(&mut route, OBSERVATORY, 0), HALL);
    route
}

#[test]
fn the_first_lap_is_the_loop_on_the_map() {
    let mut route = Route::Park;
    let (mut zone, mut visited) = (0, Vec::new());
    for _ in 0..STOP_COUNT {
        assert_eq!(route.leads(zone, 0), on_the_map(zone));
        assert!(!route.astray());
        visited.push(zone);
        zone = take(&mut route, zone, 0);
    }
    assert_eq!(visited, [0, 1, 2, 3]);
    assert_eq!(zone, OBSERVATORY, "the tram returns to the first building");
    assert!(
        route.astray(),
        "and from then on the park does not keep to it"
    );
}

#[test]
fn four_right_mouths_lead_through_every_room_and_out() {
    for seed in 0..200 {
        let mut route = in_the_hall(seed);
        let mut rooms = Vec::new();
        for pick in 0..RIGHT.len() {
            let clue = route.clue().expect("the hall has a clue");
            assert_eq!(clue.pick, pick);
            let room = take(&mut route, HALL, clue.mouth);
            rooms.push(room);
            if room != GREENHOUSE {
                assert_eq!(take(&mut route, room, 0), HALL);
            }
        }
        let last = rooms.pop();
        assert_eq!(last, Some(GREENHOUSE));
        assert_eq!(route, Route::Home { looked: 0 });
        // Every room under the hill is on the way, and none twice.
        rooms.sort_unstable();
        let under: Vec<usize> = (HALL + 1..HOUSE).collect();
        assert_eq!(rooms, under);
    }
}

#[test]
fn a_wrong_mouth_costs_only_the_ride_and_never_counts() {
    let mut route = in_the_hall(7);
    for misses in 1..=5 {
        let clue = route.clue().expect("a clue");
        for exit in (0..MOUTHS).filter(|exit| *exit != clue.mouth) {
            assert_eq!(route.leads(HALL, exit), Some(ROUND));
        }
        assert_eq!(take(&mut route, HALL, (clue.mouth + 1) % MOUTHS), HALL);
        let now = route.clue().expect("a clue");
        assert_eq!(now.pick, 0);
        assert_ne!(now.mouth, clue.mouth, "ruling a mouth out tells nothing");
        assert_eq!(now.mercy, misses >= 2);
    }
    let clue = route.clue().expect("a clue");
    take(&mut route, HALL, clue.mouth);
    let now = route.clue().expect("a clue");
    assert!(now.pick == 1 && !now.mercy);
}

#[test]
fn the_right_mouth_is_never_the_same_twice_running_and_favours_none() {
    let mut seen = [0u32; MOUTHS];
    for seed in 0..900 {
        let mut route = in_the_hall(seed);
        let mut last = None;
        while let Some(clue) = route.clue() {
            assert_ne!(last, Some(clue.mouth));
            last = Some(clue.mouth);
            seen[clue.mouth] += 1;
            route.ridden(RIGHT[clue.pick], 0);
        }
    }
    // 3600 choices over nine mouths: about 400 each.
    assert!(seen.iter().all(|n| (300..500).contains(n)), "{seen:?}");
}

#[test]
fn the_last_look_is_had_in_the_greenhouse_and_the_tram_starts_another_lap() {
    let mut route = Route::Home { looked: 0 };
    route.look(OBSERVATORY, 60.0);
    assert_eq!(route.chapter().0, Chapter::Home);
    assert!(route.objective(GREENHOUSE).is_some() && route.objective(HALL).is_none());
    for _ in 0..60 * 14 {
        route.look(GREENHOUSE, 1.0 / 60.0);
    }
    assert_eq!(route.chapter().0, Chapter::Farewell);
    assert!(route.home() && route.objective(GREENHOUSE).is_some());
    route.ridden(TRAM, 5);
    assert!(route.astray());
    // Nobody on the first lap has anything to look at.
    let mut route = Route::Park;
    route.look(GREENHOUSE, 60.0);
    assert_eq!(route, Route::Park);
}

#[test]
fn the_halls_words_keep_count_and_notice_a_wrong_pick() {
    let said = |found, missed| {
        let hunt = Hunt {
            found,
            missed,
            ..Hunt::new(3)
        };
        Route::Astray(hunt).objective(HALL).expect("words")
    };
    let picks: Vec<_> = (0..RIGHT.len() as u8).map(|found| said(found, 0)).collect();
    for (k, words) in picks.iter().enumerate() {
        assert!(!picks[..k].contains(words), "'{words}' is said twice");
        assert_ne!(*words, said(k as u8, 1), "a wrong pick goes unnoticed");
    }
    // Elsewhere under the hill the rooms speak for themselves.
    assert_eq!(Route::Astray(Hunt::new(3)).objective(GREENHOUSE), None);
}

#[test]
fn the_last_lap_goes_up_by_tram_and_out_and_back_three_times() {
    let mut route = Route::Summer { reels: 3 };
    route.film_over();
    assert_eq!(route, Route::later(Later::Late(0)));
    assert_eq!((route.reels(), route.lit()), (3, 0));
    assert!(route.views(HOUSE).is_empty());
    assert_eq!(take(&mut route, HOUSE, 0), DEPOT);
    assert_eq!(route.views(DEPOT), [View::Film, View::Then]);
    assert_eq!(take(&mut route, DEPOT, 0), TERMINUS);
    // There is nothing to be seen of the world next door before the diamond is found, once.
    assert!(route.views(TERMINUS).is_empty());
    assert!(route.fit_diamond() && !route.fit_diamond());
    for (lit, room) in [DEEP_SKY, CUTTING, YOUS].into_iter().enumerate() {
        assert_eq!(route.chapter(), (Chapter::Late, lit as u8));
        for exit in 0..ONWARD.len() {
            assert_eq!(route.opens(TERMINUS, exit), exit == lit);
        }
        assert_eq!(route, Route::starting(room), "as if one started there");
        assert_eq!(take(&mut route, TERMINUS, lit), room);
        assert_eq!(route.views(room), [View::Beside]);
        assert!(!route.runs_on(ONWARD[lit]));
        assert_eq!(take(&mut route, room, 0), TERMINUS);
    }
    assert!(route.runs_on(ONWARD[3]));
    assert_eq!(take(&mut route, TERMINUS, 3), LAST_DOOR);
    assert_eq!(route, Route::starting(LAST_DOOR));
    assert_eq!(route.leads(LAST_DOOR, 0), None);
}

#[test]
fn who_is_moved_about_on_the_last_lap_stays_on_it() {
    let route = Route::late(2);
    for zone in [HOUSE, DEPOT, TERMINUS] {
        assert_eq!(route.moved_to(zone), route);
    }
    assert_eq!(route.moved_to(LAST_DOOR), Route::late(3));
    assert_eq!(Route::Park.moved_to(TERMINUS), Route::late(0));
    assert_eq!(Route::Park.moved_to(HOUSE), Route::Summer { reels: 0 });
}

#[test]
fn every_zone_has_a_way_on_that_leaves_it() {
    // The last door is the end.
    assert_eq!(LAST_DOOR + 1, ZONES.len());
    for zone in 0..LAST_DOOR {
        for route in [
            Route::Park,
            Route::Astray(Hunt::new(3)),
            Route::Home { looked: 0 },
        ] {
            let link = route.leads(zone, 0).expect("a way on");
            assert_eq!(LINKS[link].from, zone);
            assert!(LINKS[link].to < ZONES.len());
        }
    }
}
