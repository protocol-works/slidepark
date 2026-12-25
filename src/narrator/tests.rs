use std::collections::HashSet;

use super::*;

const DT: f32 = 1.0 / 60.0;

/// A chapter in which the lap `lap` can be played.
fn chapter(lap: usize) -> Chapter {
    [
        Chapter::Park,
        Chapter::Astray,
        Chapter::Summer,
        Chapter::Summer,
    ][lap]
}

/// The moment somebody comes in where `line` belongs, with nothing done.
fn coming_in(lap: usize, line: &Line) -> Moment {
    let (place, depth) = match line.at {
        At::Room(name) => (Place::Room(name), 0),
        At::Visit(name, visit) => (Place::Room(name), visit - 1),
        At::Ride(from, to) => (
            Place::Ride {
                from,
                to,
                along: 0.0,
            },
            0,
        ),
    };
    Moment {
        place: Some(place),
        chapter: match line.when {
            // It has to come to it while they are there.
            When::Since(..) => Chapter::Home,
            _ => chapter(lap),
        },
        depth,
        steps: 0,
        open: false,
        viewer: Viewer::Now,
        carrying: None,
        puzzled: false,
        hush: Hush::Free,
    }
}

/// Makes what `when` asks for happen at second `t`.
fn happen(when: When, t: f32, now: &mut Moment) {
    let ripe = t >= 1.0;
    match when {
        When::Arrived(_) | When::Idle(_) => {}
        When::Stuck(step, _) => now.steps = (1 << step) - 1,
        When::StuckAt(step, _, viewer) => {
            now.steps = (1 << step) - 1;
            now.viewer = viewer;
        }
        // Whichever of the others.
        When::Missing(step, _) => now.steps = 1 << ((step + 1) % 3),
        When::Did(step) if ripe => now.steps |= 1 << step,
        When::Opened | When::Lingers(_) => now.open = ripe,
        When::Shows(viewer) if ripe => now.viewer = viewer,
        When::Since(chapter, _) if ripe => now.chapter = chapter,
        When::Holds(thing) if ripe => now.carrying = Some(thing),
        When::Rode(_) => {
            if let Some(Place::Ride { along, .. }) = &mut now.place {
                // As long as the late tram takes.
                *along = (t / 90.0).min(1.0);
            }
        }
        _ => {}
    }
}

#[test]
fn every_line_is_said_when_what_it_waits_for_happens() {
    for (lap, lines) in LAPS.iter().enumerate() {
        for line in *lines {
            let mut narrator = Narrator::default();
            let mut now = coming_in(lap, line);
            let mut t = 0.0;
            let mut said = HashSet::new();
            while t < 240.0 {
                happen(line.when, t, &mut now);
                narrator.step(DT, &now);
                said.extend(narrator.saying().map(|line| line.id));
                t += DT;
            }
            assert!(said.contains(line.id), "{}: only {said:?}", line.id);
        }
    }
}

/// A long and busy game: every room and ride any line belongs to, one after the other, with
/// everything happening that can. Returns every line with the seconds it began and ended.
fn long_game() -> Vec<(&'static str, f32, f32)> {
    let mut narrator = Narrator::default();
    let mut log: Vec<(&'static str, f32, f32)> = Vec::new();
    let (mut clock, mut was) = (0.0_f32, None);
    for (lap, lines) in LAPS.iter().enumerate() {
        for line in *lines {
            let mut now = coming_in(lap, line);
            let mut t = 0.0;
            while t < 50.0 {
                happen(line.when, t, &mut now);
                narrator.step(DT, &now);
                let is = narrator.saying().map(|line| line.id);
                if let Some(id) = is.filter(|_| is != was) {
                    log.push((id, clock, clock));
                }
                if let (Some(_), Some(last)) = (is, log.last_mut()) {
                    last.2 = clock;
                }
                (was, t, clock) = (is, t + DT, clock + DT);
            }
        }
    }
    log
}

#[test]
fn no_two_lines_run_together_and_none_comes_twice() {
    let log = long_game();
    assert!(log.len() > 40, "{}", log.len());
    for pair in log.windows(2) {
        let quiet = pair[1].1 - pair[0].2;
        assert!(quiet >= GAP - 0.1, "{quiet} s between {pair:?}");
    }
    let ids: HashSet<_> = log.iter().map(|(id, ..)| id).collect();
    assert_eq!(ids.len(), log.len());
}

#[test]
fn the_same_game_hears_the_same_lines() {
    assert_eq!(long_game(), long_game());
}

#[test]
fn a_picture_that_is_not_to_be_talked_over_is_not() {
    let line = &LAPS[0][0];
    let run = |hush: Hush| {
        let mut narrator = Narrator::default();
        let mut now = coming_in(0, line);
        for _ in 0..(8.0 / DT) as usize {
            narrator.step(DT, &now);
        }
        assert_eq!(narrator.saying(), Some(line));
        now.hush = hush;
        narrator.step(DT, &now);
        narrator.saying()
    };
    assert_eq!(run(Hush::Silent), None);
    // What only has to wait does not cut a word off.
    assert_eq!(run(Hush::Wait), Some(line));
    // And nothing begins while there is something else to read.
    let mut narrator = Narrator::default();
    let now = Moment {
        hush: Hush::Wait,
        ..coming_in(0, line)
    };
    for _ in 0..(20.0 / DT) as usize {
        narrator.step(DT, &now);
        assert_eq!(narrator.saying(), None);
    }
}

#[test]
fn a_card_that_comes_up_in_the_room_is_left_alone() {
    let mut now = Moment {
        chapter: Chapter::Home,
        ..coming_in(1, &line("", At::Room("greenhouse"), When::Arrived(0.0), ""))
    };
    let mut narrator = Narrator::default();
    for _ in 0..60 {
        narrator.step(DT, &now);
    }
    now.chapter = Chapter::Farewell;
    for _ in 0..(CARD / DT) as usize {
        narrator.step(DT, &now);
        assert_eq!(narrator.saying(), None);
    }
}

#[test]
fn a_new_game_hears_everything_again() {
    let line = &LAPS[0][0];
    let mut narrator = Narrator::default();
    for _ in 0..2 {
        let now = coming_in(0, line);
        let mut heard = false;
        for _ in 0..(20.0 / DT) as usize {
            narrator.step(DT, &now);
            heard |= narrator.saying() == Some(line);
        }
        assert!(heard);
        narrator = Narrator::default();
    }
}

#[test]
fn the_first_and_the_last_line() {
    assert_eq!(LAPS[0][0].text, "You're early. Or it's very late.");
    let last = lines()
        .find(|line| line.id == "door-last")
        .expect("there is a last line");
    assert_eq!(last.text, "I'm early. Or it's very late.");
}

/// What helps with the falling star is said whatever was done before it, and not to somebody who has it.
#[test]
fn a_missing_step_is_missed_in_any_order() {
    let line = (lap_four::LINES.iter())
        .find(|line| line.id == "sky-net")
        .expect("it is there");
    for (steps, said) in [
        (0b000, false),
        (0b001, true),
        (0b010, true),
        (0b011, true),
        (0b101, false),
        (0b100, false),
    ] {
        let mut now = coming_in(3, line);
        now.steps = steps;
        let mut watch = Watch::new(&now);
        for _ in 0..61 {
            watch.step(1.0, &now);
        }
        assert_eq!(watch.fits(line), said, "{steps:03b}");
    }
}

/// The words of `text` in lower case, a contraction being its first half.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|word| !word.is_empty())
        .map(|word| word.split('\'').next().unwrap_or(word).to_lowercase())
        .collect()
}

#[test]
fn it_says_you_then_we_and_i_only_at_the_door() {
    let third = lines()
        .position(|line| line.at == At::Visit(lap_four::TERMINUS, 3))
        .expect("the third visit has a line");
    for (index, line) in lines().enumerate() {
        let words = words(line.text);
        let any = |some: &[&str]| words.iter().any(|word| some.contains(&word.as_str()));
        assert_eq!(
            any(&["i", "me", "my", "mine", "myself"]),
            line.id == "door-last",
            "{}",
            line.id
        );
        if any(&["we", "us", "our", "ours", "ourselves"]) || line.text.contains("et's") {
            assert!(index >= third, "{} says we", line.id);
        }
        if any(&["you", "your", "yours", "yourself"]) {
            assert!(index < third, "{} says you", line.id);
        }
    }
}

#[test]
fn the_table_is_in_order() {
    assert_eq!(COUNT, lines().count());
    assert!((100..=125).contains(&COUNT), "{COUNT} lines");
    let (mut ids, mut texts) = (HashSet::new(), HashSet::new());
    for line in lines() {
        assert!(ids.insert(line.id), "{} is there twice", line.id);
        assert!(texts.insert(line.text), "{} is said twice", line.id);
        assert!(
            (line.id.chars()).all(|c| c.is_ascii_lowercase() || c == '-'),
            "{} is no file name",
            line.id
        );
        let count = words(line.text).len();
        assert!((3..=13).contains(&count), "{}: {count} words", line.id);
        // The room's own card comes first.
        if let When::Arrived(after) = line.when {
            assert!(after >= 6.5, "{} is over the card", line.id);
        }
    }
}

#[test]
fn every_place_and_thing_is_there_or_still_to_come() {
    let coming = [
        lap_four::TERMINUS,
        lap_four::DEEP_SKY,
        lap_four::CUTTING,
        lap_four::YOUS,
        lap_four::LAST_DOOR,
    ];
    let known = |name: &str| coming.contains(&name) || ZONES.iter().any(|zone| zone.name == name);
    for line in lines() {
        match line.at {
            At::Room(name) | At::Visit(name, _) => assert!(known(name), "{}", line.id),
            At::Ride(from, to) => {
                assert!(known(from) && known(to), "{}", line.id);
                // The way from the picture house to the depot is still to come as well.
                let built = (crate::links::LINKS.iter())
                    .any(|link| (ZONES[link.from].name, ZONES[link.to].name) == (from, to));
                assert!(
                    built || LATE.contains(&from) || LATE.contains(&to),
                    "{}",
                    line.id
                );
            }
        }
    }
}

/// Writes the table down for whoever records it: `cargo test narrator::tests::the_lines_as_a_page --
/// --ignored`, with `LINES_PAGE` the file.
#[test]
#[ignore = "writes a file"]
fn the_lines_as_a_page() {
    use std::fmt::Write as _;
    let file = std::env::var("LINES_PAGE").expect("LINES_PAGE names the file");
    let mut page = format!(
        "# Everything the narrator says\n\n\
         {COUNT} lines, written out of `src/narrator/`. A recording is `assets/voice/<id>.ogg`.\n"
    );
    for (name, lines) in ["One", "Two", "Three", "Four"].iter().zip(LAPS) {
        let _ = write!(
            page,
            "\n## Lap {}\n\n| Id | Where | When | Text |\n| --- | --- | --- | --- |\n",
            name.to_lowercase()
        );
        for line in lines {
            let place = match line.at {
                At::Room(name) => name.to_owned(),
                At::Visit(name, visit) => format!("{name}, visit {visit}"),
                At::Ride(from, to) => format!("ride {from} to {to}"),
            };
            let when = match line.when {
                When::Arrived(t) => format!("{t} s after coming in"),
                When::Stuck(step, t) => format!("{t} s at step {} of the puzzle", step + 1),
                When::StuckAt(step, t, viewer) => {
                    format!("{t} s at step {} of the puzzle, with the goggles showing {viewer:?}", step + 1)
                }
                When::Missing(step, t) => {
                    format!("{t} s without step {} of the puzzle, others done", step + 1)
                }
                When::Idle(t) => format!("{t} s without getting on"),
                When::Did(step) => format!("step {} done", step + 1),
                When::Opened => "the way out opens".to_owned(),
                When::Lingers(t) => format!("way out open for {t} s"),
                When::Shows(viewer) => format!("goggles begin to show {viewer:?}"),
                When::Holds(thing) => format!("picks up the {thing}"),
                When::Since(chapter, t) => format!("{t} s into the chapter {chapter:?}"),
                When::Rode(along) => format!("{:.0} % of the ride", along * 100.0),
            };
            let _ = writeln!(page, "| {} | {place} | {when} | {} |", line.id, line.text);
        }
    }
    std::fs::write(&file, page).expect("the page can be written");
}

#[test]
fn whoever_tried_in_vain_is_told_at_once() {
    let line = (LAPS.iter().flat_map(|lap| lap.iter())).find(|line| line.id == "sky-rises");
    let line = line.expect("it is there");
    let mut now = coming_in(3, line);
    let mut narrator = Narrator::default();
    let mut said = false;
    for tick in 0..(60.0 / DT) as usize {
        now.puzzled = tick as f32 * DT > 30.0;
        narrator.step(DT, &now);
        let says = narrator.saying() == Some(line);
        assert!(!says || now.puzzled);
        said |= says;
    }
    assert!(said);
}
