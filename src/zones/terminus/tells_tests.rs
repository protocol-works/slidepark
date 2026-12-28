//! Every state has its line, and its hints say what to do in it.

use super::super::lent::Slab;
use super::super::stair::Stair;
use super::*;

/// What the place says in the state that `set` makes of visit `lit`.
fn said(lit: u8, set: impl FnOnce(&mut Terminus)) -> Says {
    let mut now = Terminus {
        lit,
        pole: Pole::Bare,
        ..Terminus::default()
    };
    set(&mut now);
    let mut acts = Acts::default();
    now.tells(&mut acts);
    (
        acts.objective.expect("a line"),
        acts.hints.expect("three hints"),
    )
}

/// The answers for whoever looks about in that state: of what, and what it says.
fn answered(lit: u8, set: impl FnOnce(&mut Terminus)) -> Vec<(&'static str, &'static str)> {
    let mut now = Terminus {
        lit,
        ..Terminus::default()
    };
    set(&mut now);
    let mut acts = Acts::default();
    now.answers(&mut acts);
    acts.remarks.iter().map(|r| (r.of, r.says)).collect()
}

/// Every state of the first night has its own line, and the last hint says exactly what to do in it.
#[test]
fn every_state_of_the_first_night_has_its_hints() {
    type Set = fn(&mut Terminus);
    let rows: [(Set, &str, &str); 10] = [
        (|t| t.pole = Pole::Up, "The tram has caught", "press E"),
        (
            |t| t.pole = Pole::Falls(1.0),
            "It has come down",
            "look straight at it",
        ),
        (|_| {}, "That is rather high up", "Press V."),
        (|t| t.beside = true, "That is rather high up", "you swim"),
        (
            |t| (t.beside, t.saw) = (true, true),
            "A basket over the slide",
            "Take the lifebuoy off its post",
        ),
        (|t| t.held[RING] = true, "A lifebuoy", "press V"),
        (
            |t| (t.held[RING], t.beside) = (true, true),
            "It pulls",
            "Swim to that hook",
        ),
        (
            |t| (t.basket, t.beside) = (Leaf::Opens(0.5), true),
            "Up it goes, and the basket",
            "Look up",
        ),
        (
            |t| t.basket = Leaf::Open,
            "The whale's slide is open, up there",
            "Press V",
        ),
        (
            |t| (t.basket, t.beside) = (Leaf::Open, true),
            "The whale's slide is open",
            "swim into it",
        ),
    ];
    for (set, line, last) in rows {
        let (says, hints) = said(0, set);
        assert!(says.starts_with(line), "{says} for {line}");
        assert!(hints[2].contains(last), "{} for {last}", hints[2]);
    }
}

#[test]
fn the_stair_says_what_it_is_short_of() {
    let whole = Stair::Leaps(super::super::stair::APEX, true);
    let stops = |slabs| move |t: &mut Terminus| (t.stair, t.beside, t.slabs) = (whole, true, slabs);
    assert!(
        said(1, |_| {})
            .0
            .starts_with("The stones before the middle")
    );
    assert_eq!(
        said(1, |t| t.leapt = true).0,
        "For a moment that was a stair"
    );
    assert!(said(1, stops([Slab::Loose; 2])).0.contains("two steps"));
    assert!(
        said(1, stops([Slab::Set(0), Slab::Loose]))
            .0
            .contains("one step")
    );
    let (line, hints) = said(1, stops([Slab::Set(1), Slab::Set(0)]));
    assert!(line.starts_with("It is a stair, for as long"), "{line}");
    assert!(hints[2].contains("into the slide"));
    for (since, line) in [
        (0.0, "not a stair yet"),
        (1.0, "not a stair yet"),
        (5.0, "a moment ago"),
    ] {
        let stopped = |leapt: bool| {
            said(1, |t| {
                (t.stair, t.beside, t.leapt) = (Stair::Leaps(since, true), true, leapt);
            })
            .0
        };
        assert!(stopped(true).contains(line), "{since}: {}", stopped(true));
        // Whoever has never seen it whole is not told what it was.
        assert!(stopped(false).starts_with("Time stands still"));
    }
}

/// What was found out on the first night is not forgotten when the diamond comes off.
#[test]
fn the_line_does_not_go_back_when_the_view_changes() {
    for (saw, pulled, line) in [
        (true, false, "A basket over"),
        (true, true, "A basket over"),
        (false, true, "Something up there"),
    ] {
        for beside in [false, true] {
            let says = said(0, |t| (t.saw, t.pulled, t.beside) = (saw, pulled, beside)).0;
            assert!(says.starts_with(line), "{says}");
        }
    }
    // Nor on the second, once the stair was stopped in its moment.
    let gap = Slab::Set;
    for (slabs, line) in [
        ([Slab::Loose; 2], "short of two steps"),
        ([Slab::Loose, gap(0)], "short of one step"),
        ([gap(1), gap(0)], "has all its steps"),
    ] {
        let says = said(1, |t| (t.stood, t.slabs) = (true, slabs)).0;
        assert!(says.contains(line), "{says}");
    }
}

/// The hints of the second night are about what is still to be done: the gap for whoever has a step, and only the steps
/// that nobody has fetched yet for whoever has none.
#[test]
fn the_hints_of_the_stair_follow_what_was_done() {
    let whole = Stair::Leaps(super::super::stair::APEX, true);
    let gap = Slab::Set;
    let hints = |set: fn(&mut Terminus), slabs: [Slab; 2]| {
        said(1, |t| {
            (t.stair, t.beside, t.slabs) = (whole, true, slabs);
            set(t);
        })
        .1
    };
    let loose = Slab::Loose;
    for slabs in [[loose; 2], [loose, gap(0)]] {
        let has = hints(|t| t.held[SLABS[0]] = true, slabs);
        assert!(has[0].contains("gap") && has[2].contains("let go with Q"));
        assert!(!has.concat().contains("doorstep"), "{has:?}");
    }
    let none = hints(|_| {}, [loose; 2]).concat();
    assert!(none.contains("doorstep") && none.contains("footstool"));
    let one = hints(|_| {}, [gap(1), loose]).concat();
    assert!(one.contains("footstool") && !one.contains("doorstep"));
    let other = hints(|_| {}, [loose, gap(1)]).concat();
    assert!(other.contains("doorstep") && !other.contains("footstool"));
    let dropped = hints(|t| t.touched_once[SLABS[1]] = true, [gap(1), loose]);
    assert!(dropped[0].contains("where you let go of it"));
}

/// Laying a step down before the stair is a part of it that is done, and the line says so on both sides of the diamond.
#[test]
fn a_step_before_the_stair_changes_the_line() {
    let whole = Stair::Leaps(super::super::stair::APEX, true);
    for beside in [false, true] {
        let says = |place: Vec3| {
            said(1, |t| {
                (t.stair, t.beside) = (whole, beside);
                (t.touched_once[SLABS[0]], t.last[SLABS[0]]) = (true, place);
            })
            .0
        };
        let before = super::super::lent::before_it(0).position;
        assert_eq!(says(before), READY);
        assert_ne!(says(Vec3::new(-5.0, 0.1, 4.6)), READY);
    }
}

#[test]
fn the_wall_and_the_clock_say_more_to_whoever_is_stuck() {
    let (soon, late) = (said(2, |_| {}).0, said(2, |t| t.here = 61.0).0);
    assert_eq!(soon, "Somebody up there waters the plants");
    assert_eq!(late, "For somebody up there the wall is a street");
    assert!(said(2, |t| t.held[POT] = true).1[2].contains("holder"));
    assert!(said(2, |t| t.strains = 1.0).1[2].starts_with("Step off the lid"));
    let (line, hints) = said(3, |_| {});
    assert!(
        line.ends_with("a bell, a board and a hand to clap"),
        "{line}"
    );
    for thing in ["thick rope", "flap board", "glove"] {
        assert!(hints[2].contains(thing), "{}", hints[2]);
    }
    let (line, hints) = said(3, |t| t.beside = true);
    assert!(line.ends_with("nothing to do on this side"), "{line}");
    assert!(hints[2].starts_with("Press V"));
}

/// After every sound the line counts, and names what is left and nothing else.
#[test]
fn the_clock_names_what_it_still_listens_for() {
    let names = ["bell", "board", "hand"];
    let does = ["rope", "flap board", "glove"];
    for heard in 1..7_u32 {
        let has = |k: usize| heard & (1 << k) != 0;
        let (line, hints) = said(3, |t| {
            for k in (0..3).filter(|k| has(*k)) {
                t.clock.has_heard(k);
            }
        });
        assert!(line.contains("It still listens for"), "{line}");
        for k in 0..3 {
            assert_eq!(line.contains(names[k]), !has(k), "{line} after {heard:b}");
            assert_eq!(
                hints[2].contains(does[k]),
                !has(k),
                "{} after {heard:b}",
                hints[2]
            );
        }
    }
}

/// The hook has an answer for every obvious try on the first night, and none after it.
#[test]
fn the_hook_answers_everybody_on_the_first_night() {
    let hook = |lit: u8, set: fn(&mut Terminus)| {
        (answered(lit, set).into_iter())
            .find(|(of, _)| *of == "hook")
            .map(|(_, says)| says)
    };
    let of = |says: Option<&str>, part: &str| says.is_some_and(|s| s.contains(part));
    assert!(of(hook(0, |_| {}), "wants something that pulls upwards"));
    assert!(of(hook(0, |t| t.held[RING] = true), "In dry air"));
    assert!(of(hook(0, |t| t.held[SLABS[0]] = true), "only hang there"));
    assert!(of(hook(0, |t| t.held[BALL] = true), "This is dry air"));
    // There the ring itself is what is looked at.
    assert_eq!(hook(0, |t| (t.held[RING], t.beside) = (true, true)), None);
    assert_eq!(hook(0, |t| (t.held[BALL], t.beside) = (true, true)), None);
    assert_eq!(hook(0, |t| t.basket = Leaf::Open), None);
    for lit in 1..4 {
        assert_eq!(hook(lit, |_| {}), None);
    }
}

#[test]
fn what_is_shut_says_so() {
    let has = |all: &[(&str, &str)], of: &str| all.iter().any(|(what, _)| *what == of);
    let first = answered(0, |t| t.held[SLABS[1]] = true);
    for of in ["film", "lid", "arch", "basket"] {
        assert!(has(&first, of), "{of}");
    }
    assert!(!has(&answered(1, |_| {}), "film"), "that is the way");
    assert!(has(&answered(2, |_| {}), "holder"));
    assert!(has(&answered(3, |_| {}), "clock"));
    assert!(!has(&answered(3, |t| t.beside = true), "clock"));
    assert!(!has(&answered(2, |t| t.held[POT] = true), "holder"));
}
