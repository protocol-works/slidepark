//! Everything a player tries in the wrong order, in the wrong year or with the wrong thing: it has to
//! work or to be answered, and nobody may be stuck after it.

use super::*;
use crate::interact::film::Year;
use loose::{BUCKET, COUNT, DUCK, SIZES, TREE_ITEM};
use state::RING;

/// Over the valley, where a ball lies in sight.
const OVER: Vec3 = Vec3::new(-0.3, 1.4, 0.2);

/// Today's ball is dropped on the table today: it says that nothing answers, and in 1936 the giant
/// falls.
#[test]
fn a_ball_dropped_today_falls_in_1936() {
    for item in [BALL, BUCKET, DUCK] {
        let mut rig = Rig::new();
        rig.run(0.5);
        assert!(rig.throw(item, OVER, Vec3::ZERO));
        rig.run(4.0);
        assert!(!rig.is(STEP_BALL), "nothing is out there today");
        assert!(
            rig.toasts.iter().any(|said| said.contains("1936")),
            "{:?}",
            rig.toasts
        );
        rig.cues.clear();
        rig.year(true);
        rig.run(4.0);
        assert!(rig.is(STEP_BALL), "item {item} lies at {}", rig.at(item));
        assert!(rig.cues.contains(&"giant-thud"));
        assert!(rig.rt.there(item) && rig.within_reach(item));
        // Back today it lies there again, in its own colours.
        rig.year(false);
        rig.run(1.0);
        assert!(rig.rt.there(item) && rig.within_reach(item));
        let tint = rig.rt.film.as_ref().expect("two years").tints[item];
        assert!(tint.colour && tint.year == Year::Today);
    }
}

/// The grey balls of 1936 fall onto the table as well, and count.
#[test]
fn a_grey_ball_counts_as_well() {
    let mut rig = Rig::new();
    for item in [1, 2, 3, JUG, GLOBE] {
        rig.restart(0);
        rig.run(0.3);
        assert!(rig.throw(item, OVER, Vec3::ZERO));
        rig.run(3.0);
        assert!(rig.is(STEP_BALL), "item {item} lies at {}", rig.at(item));
        assert!(rig.at(item).y < 1.3, "item {item} floats");
        assert!(rig.within_reach(item));
    }
}

/// The ball that lies on the table does nothing by itself; the handwheel alone makes it roll, and
/// that shows what the table does.
#[test]
fn the_first_turn_of_the_handwheel_leads_on() {
    let mut rig = Rig::new();
    rig.restart(0);
    rig.run(12.0);
    assert!(!rig.is(STEP_BALL), "nobody has done anything");
    rig.turn(state::CYCLE * 0.25);
    rig.run(5.0);
    assert!(rig.is(STEP_BALL), "the ball lies at {}", rig.at(3));
    // It comes to lie by the depot: the tree is for the next one.
    assert!(!rig.is(STEP_TREE) && ground::over(rig.at(3)));
    // Without anything on the table the wheel says what is missing.
    rig.restart(0);
    assert!(rig.throw(3, Vec3::new(-2.4, 1.2, 2.2), Vec3::ZERO));
    rig.turn(state::CYCLE * 0.25);
    assert!(rig.toasts.iter().any(|said| said.contains("would roll")));
    // And today it says when it is worth it.
    let mut rig = Rig::new();
    rig.run(0.2);
    rig.turn(state::CYCLE * 0.25);
    assert_eq!(rig.toasts.len(), 1, "{:?}", rig.toasts);
    assert!(rig.toasts[0].contains("1936"));
}

/// Whoever does nothing sees a guest throw a ball onto the park; that shows it and does not do it.
#[test]
fn a_guest_throws_a_ball_onto_the_park() {
    let mut rig = Rig::new();
    rig.restart(0);
    rig.run(36.0);
    assert!(rig.cues.contains(&"ball-thrown") && rig.cues.contains(&"giant-thud"));
    let lies = rig.at(1);
    assert!(ground::over(lies) && lies.y < 1.4, "it is at {lies}");
    assert!(!rig.is(STEP_BALL));
    rig.run(30.0);
    assert!(ground::over(rig.at(2)));
    assert!(rig.rt.pick_up(2).is_some());
    rig.drop(2, OVER, Vec3::ZERO);
    rig.run(3.0);
    assert!(rig.is(STEP_BALL));
}

/// The little tree says why the tram is stuck for as long as it is.
#[test]
fn the_little_tree_says_what_it_does() {
    let mut rig = Rig::new();
    rig.restart(1 << STEP_BALL);
    rig.run(1.0);
    let eye = Vec3::new(1.0, 1.65, 1.6);
    let why = rig.with(|rt, gameplay| rt.withheld(gameplay, TREE_ITEM, eye));
    assert!(why.is_some_and(|why| why.contains("rolls")));
    assert!(rig.rt.items[TREE_ITEM].lies());
    rig.year(false);
    assert!(rig.rt.pick_up(BALL).is_some());
    rig.year(true);
    rig.drop(BALL, Vec3::new(0.3, 1.4, 0.42), Vec3::ZERO);
    free_the_tram(&mut rig);
    rig.run(2.0);
    assert!(rig.rt.items[TREE_ITEM].gone(), "it is still talked about");
    rig.restart(1 << STEP_BALL | 1 << STEP_TREE);
    rig.run(0.2);
    assert!(rig.rt.items[TREE_ITEM].gone());
}

/// From the first drop of the can until the colour is everywhere the objective says one thing.
#[test]
fn the_objective_stays_while_the_can_pours() {
    let mut rig = Rig::new();
    rig.restart(0b01111);
    rig.run(4.0);
    pour(&mut rig);
    rig.run(0.2);
    let first = rig.says();
    assert!(first.is_some_and(|text| text.contains("runs over the park")));
    while !rig.is(STEP_COLOUR) {
        assert_eq!(rig.says(), first);
        rig.run(0.1);
    }
}

/// The ring of the hook takes the can as well as the table does, whatever hangs there.
#[test]
fn the_jug_makes_room_for_the_can() {
    let mut rig = Rig::new();
    rig.restart(0b01111);
    rig.run(4.0);
    assert!(rig.rt.pick_up(JUG).is_some());
    assert!(rig.with(|rt, gameplay| rt.cradle(gameplay, HOOK, JUG)));
    rig.run(2.0);
    assert!(rig.rt.pick_up(CAN).is_some());
    rig.run(0.5);
    for at in [HOOK, RING] {
        assert_eq!(rig.rt.film.as_ref().expect("two years").cradled(at), None);
    }
    assert!(rig.with(|rt, gameplay| rt.cradle(gameplay, RING, CAN)));
    rig.run(12.0);
    assert!(rig.is(STEP_COLOUR));
    assert!(rig.within_reach(JUG));
}

/// The giant in the raincoat is never in the room, and still to be seen from the window.
#[test]
fn the_giant_keeps_clear_of_the_loft() {
    for (feet, clear) in [
        (Vec3::new(0.0, 0.0, 1.2), false),
        (Vec3::new(0.35, 0.0, 0.95), false),
        (Vec3::new(0.7, 0.0, 1.5), false),
        (Vec3::new(0.0, 0.0, -2.3), true),
        (Vec3::new(-2.2, 0.0, -1.5), true),
    ] {
        assert_eq!(myself::stands_clear(feet), clear, "at {feet}");
    }
}

/// At every step every loose thing is dropped on the table, thrown about and left in the other year.
/// Afterwards the room can still be done with what is there.
#[test]
fn no_order_leaves_anybody_stuck() {
    let mut rig = Rig::new();
    let stages = [
        0,
        1 << STEP_BALL,
        1 << STEP_BALL | 1 << STEP_TREE,
        1 << STEP_BALL | 1 << STEP_TREE | 1 << STEP_REEL,
    ];
    let mut bad = Vec::new();
    for done in stages {
        for item in 0..COUNT {
            for how in 0..5 {
                rig.restart(done);
                rig.run(3.0);
                let here = rig.rt.there(item);
                if !here {
                    rig.year(false);
                }
                if !rig.rt.there(item) || rig.rt.pick_up(item).is_none() {
                    continue;
                }
                rig.run(0.3);
                match how {
                    // Dropped on the table, in 1936 and today.
                    0 | 1 => {
                        rig.year(how == 0);
                        rig.drop(item, OVER, Vec3::ZERO);
                    }
                    // Left on the floor of today.
                    2 => {
                        rig.year(false);
                        rig.drop(item, Vec3::new(1.0, 1.0, 2.4), Vec3::ZERO);
                    }
                    // Thrown out of the window, and across the room.
                    3 => {
                        rig.year(true);
                        rig.drop(item, Vec3::new(-0.4, 1.5, -2.0), Vec3::new(0.0, 1.0, -6.0));
                    }
                    _ => {
                        rig.year(true);
                        rig.drop(item, Vec3::new(0.0, 1.5, 2.4), Vec3::new(-5.0, 2.0, 0.0));
                    }
                }
                rig.run(3.0);
                rig.year(true);
                rig.run(6.0);
                if let Err(why) = finish(&mut rig) {
                    bad.push(format!("after {done:05b}, item {item}, way {how}: {why}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Takes `item` from wherever it is, in either year, and comes back to 1936 with it.
fn fetch(rig: &mut Rig, item: usize) -> Result<(), String> {
    for film in [true, false] {
        rig.year(film);
        rig.run(0.2);
        if rig.rt.there(item) && rig.rt.items[item].lies() {
            if !rig.within_reach(item) {
                return Err(format!("item {item} is at {}", rig.at(item)));
            }
            if rig.rt.pick_up(item).is_some() {
                rig.year(true);
                rig.run(0.2);
                return Ok(());
            }
        }
    }
    let state = rig.rt.items[item];
    Err(format!(
        "item {item} is {:?} at {}",
        state.place,
        rig.at(item)
    ))
}

/// Does what is left of the puzzle.
fn finish(rig: &mut Rig) -> Result<(), String> {
    if !rig.is(STEP_TREE) {
        let ball = (0..COUNT).filter(|i| SIZES[*i].round);
        let ball = ball.into_iter().find(|i| fetch(rig, *i).is_ok());
        let ball = ball.ok_or("no ball is left")?;
        rig.drop(ball, Vec3::new(0.55, 1.4, 0.42), Vec3::ZERO);
        for k in 0..16 {
            rig.run(2.0);
            if rig.is(STEP_TREE) {
                break;
            }
            rig.turn(state::CYCLE * if k % 4 == 3 { 0.75 } else { 0.25 });
        }
        if !rig.is(STEP_BALL) || !rig.is(STEP_TREE) {
            return Err(format!(
                "the tram is stuck, ball {ball} at {}",
                rig.at(ball)
            ));
        }
        rig.run(22.0);
    }
    if !rig.is(STEP_REEL) {
        fetch(rig, WHEEL)?;
        // Today gives it a colour, and that runs out where it is laid down.
        if (rig.rt.film.as_ref()).is_some_and(|film| film.has_colour(WHEEL)) {
            rig.drop(WHEEL, Vec3::new(1.0, 1.0, 2.4), Vec3::ZERO);
            rig.run(2.5);
            fetch(rig, WHEEL)?;
        }
        let reel = rig.with(|rt, gameplay| rt.swap(gameplay, 0, WHEEL));
        if reel != Some(REEL) {
            return Err("the wheel does not change places".into());
        }
        rig.done |= 1 << STEP_REEL;
        rig.run(0.3);
    } else {
        fetch(rig, REEL)?;
    }
    if !rig.with(|rt, gameplay| rt.cradle(gameplay, PROJECTOR, REEL)) {
        return Err("the projector does not take the reel".into());
    }
    rig.run(3.0);
    fetch(rig, CAN)?;
    rig.run(0.3);
    if !rig.with(|rt, gameplay| rt.cradle(gameplay, HOOK, CAN)) {
        return Err("the can does not pour".into());
    }
    rig.run(16.0);
    if rig.way().1 {
        Ok(())
    } else {
        Err(format!("the way out is shut after {:05b}", rig.done))
    }
}

/// Whoever does as they are told and puts the ball down by the little tree, however gently, frees the
/// tram.
#[test]
fn a_ball_put_down_by_the_tree_is_enough() {
    let mut rig = Rig::new();
    for x in [0.85, 0.92, 1.0, 1.08, 1.18] {
        for z in [0.28, 0.36, 0.44] {
            for ball in [1, 3] {
                rig.restart(1 << STEP_BALL);
                rig.run(0.2);
                let low = ground::height(x, z) + loose::BALL_R + 0.2;
                assert!(rig.throw(ball, Vec3::new(x, low, z), Vec3::ZERO));
                rig.run(8.0);
                assert!(rig.is(STEP_TREE), "at {x}, {z} it lies at {}", rig.at(ball));
            }
        }
    }
}

/// Whoever has carried the wheel into today is told where it is and why it is no double any more, and
/// putting it down in 1936 is all it takes.
#[test]
fn a_wheel_that_was_in_today_says_how_it_goes_on() {
    let mut rig = Rig::new();
    let says = |rig: &Rig, part: &str| {
        let text = rig.says().unwrap_or_default();
        assert!(text.contains(part), "'{text}' and not '{part}'");
    };
    rig.restart(1 << STEP_BALL | 1 << STEP_TREE);
    rig.run(4.0);
    assert!(rig.rt.pick_up(WHEEL).is_some());
    rig.year(false);
    rig.run(0.3);
    says(&rig, "along into 1936");
    rig.drop(WHEEL, Vec3::new(1.0, 1.0, 2.4), Vec3::ZERO);
    rig.run(1.5);
    says(&rig, "lies here today");
    rig.year(true);
    rig.run(0.3);
    says(&rig, "left behind");
    rig.year(false);
    rig.run(0.3);
    assert!(rig.rt.pick_up(WHEEL).is_some());
    rig.year(true);
    rig.run(0.3);
    says(&rig, "in colour");
    rig.drop(WHEEL, Vec3::new(1.0, 1.0, 2.4), Vec3::ZERO);
    rig.run(2.5);
    assert!(rig.toasts.iter().any(|said| said.contains("run out")));
    assert!(rig.within_reach(WHEEL) && rig.rt.pick_up(WHEEL).is_some());
    rig.run(0.3);
    says(&rig, "Only a cartwheel");
    assert_eq!(
        rig.with(|rt, gameplay| rt.swap(gameplay, 0, WHEEL)),
        Some(REEL)
    );
}

/// The can hung over the table of today says that it waits, and runs as soon as it is 1936.
#[test]
fn a_can_hung_up_today_runs_in_1936() {
    let mut rig = Rig::new();
    rig.restart(1 << STEP_BALL | 1 << STEP_TREE | 1 << STEP_REEL | 1 << STEP_THREAD);
    rig.run(6.0);
    assert!(rig.rt.pick_up(CAN).is_some());
    rig.year(false);
    rig.run(0.3);
    if rig.with(|rt, gameplay| rt.cradle(gameplay, HOOK, CAN)) {
        rig.run(1.0);
        assert!(
            rig.says()
                .is_some_and(|text| text.contains("only runs in 1936"))
        );
    } else {
        assert!(rig.says().is_some_and(|text| text.contains("into 1936")));
    }
    rig.year(true);
    rig.run(0.5);
    if rig.rt.items[CAN].is_held() {
        assert!(rig.with(|rt, gameplay| rt.cradle(gameplay, HOOK, CAN)));
    }
    rig.run(16.0);
    assert!(rig.is(STEP_COLOUR));
}

/// The handwheel is what everybody tries first, and today it says where it does something.
#[test]
fn the_handwheel_of_today_says_where_it_does_something() {
    let mut rig = Rig::new();
    rig.run(0.5);
    rig.turn(state::CYCLE * 0.25);
    assert!(
        rig.toasts
            .iter()
            .any(|said| said.contains("The table rocks")),
        "{:?}",
        rig.toasts
    );
}
