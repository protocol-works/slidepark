//! The two years besides today and 1936, and grey things outside the film.

use super::*;

/// In a room that keeps them apart, 1988 and the world next door have things of their own, and a thing
/// gets from one to the other in a hand.
#[test]
fn each_of_four_years_has_its_own_things() {
    let (mut gameplay, mut walkers, _) = stage();
    let set = gameplay.film.as_mut().expect("a film set");
    set.things = vec![
        Thing::today(1.0),
        Thing::of(Year::Then),
        Thing::of(Year::Beside),
    ];
    let [ball, cap, shell] = [0, 1, 2];
    // Anywhere else the goggles show today's things in them.
    let there = |rt: &ZoneRuntime| [ball, cap, shell].map(|item| rt.there(item));
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.show_year(&gameplay, Year::Then);
    assert_eq!(there(&rt), [true, false, false]);
    gameplay.film.as_mut().expect("a film set").apart = true;
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    for (year, seen) in [
        (Year::Today, [true, false, false]),
        (Year::Film, [false, false, false]),
        (Year::Then, [false, true, false]),
        (Year::Beside, [false, false, true]),
    ] {
        rt.show_year(&gameplay, year);
        assert_eq!(there(&rt), seen, "{year:?}");
    }
    let shell_is_real = rt.is_real(shell);
    assert!(shell_is_real && rt.film.as_ref().is_some_and(|film| film.has_colour(shell)));
    rt.pick_up(shell).expect("it lies there");
    rt.show_year(&gameplay, Year::Then);
    let_go(&mut rt, &gameplay, shell, Vec3::new(1.0, 0.5, 1.0));
    assert_eq!(there(&rt), [false, true, true]);
    run(&mut rt, &gameplay, 1.0, DT);
    assert!(at(&rt, shell).y < 0.2, "1988 has its weight");
}

/// What gave its colour away in 1936 is grey and weightless afterwards, where the room lets it be so;
/// anywhere else today makes it whole again.
#[test]
fn grey_things_stay_grey_where_the_room_says_so() {
    for stays in [false, true] {
        let (mut gameplay, mut walkers, _) = stage();
        let set = gameplay.film.as_mut().expect("a film set");
        (set.stays_grey, set.apart) = (stays, stays);
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        rt.show_film(&gameplay, true);
        rt.pick_up(BAG).expect("it lies there");
        for year in [Year::Then, Year::Today] {
            rt.show_year(&gameplay, year);
            assert_eq!(rt.is_real(BAG), !stays);
        }
        let_go(&mut rt, &gameplay, BAG, Vec3::new(5.0, 2.0, 5.0));
        run(&mut rt, &gameplay, 30.0, DT);
        let high = at(&rt, BAG).y;
        assert_eq!((0.8..1.6).contains(&high), stays, "at {high}");
        let film = rt.film.as_ref().expect("a film set");
        let (patches, count) = film.patches(Vec3::ZERO);
        assert_eq!(count, usize::from(stays));
        assert!(patches[..count].iter().all(|patch| patch.strength == -1.0));
        assert_eq!(film.colour_at(Vec3::ZERO), 1.0, "all the rest is in colour");
    }
}

#[test]
fn what_is_black_and_white_by_itself_makes_nothing_round_it_grey() {
    let (mut gameplay, mut walkers, _) = stage();
    let set = gameplay.film.as_mut().expect("a film set");
    (set.stays_grey, set.apart) = (true, true);
    set.things[BAG] = set.things[BAG].black_and_white();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.show_film(&gameplay, true);
    rt.pick_up(BAG).expect("it lies there");
    rt.show_year(&gameplay, Year::Then);
    run(&mut rt, &gameplay, 1.0, DT);
    let film = rt.film.as_ref().expect("a film set");
    assert_eq!(film.patches(Vec3::ZERO).1, 0);
    assert!(!rt.is_real(BAG), "it still weighs nothing");
}
