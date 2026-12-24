//! That every name a room calls out has a sound, and that the table is in order.

use std::path::{Path, PathBuf};

use super::super::cue::{BEDS, LOOPS};
use super::*;

/// Every source file under `dir`.
fn sources(dir: &Path, into: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = (std::fs::read_dir(dir).expect("the rooms are there"))
        .map(|entry| entry.expect("an entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            sources(&path, into);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            into.push(path);
        }
    }
}

/// The string literals in `code`.
fn literals(code: &str) -> impl Iterator<Item = &str> {
    code.split('"').skip(1).step_by(2)
}

/// The names that the calls of `Acts::cue`, `note` and `keep` in `code` can pass on, or what of a call is
/// not understood.
fn names(code: &str) -> Vec<Result<String, String>> {
    let mut found = Vec::new();
    let calls = ["acts.cue(", "acts.note(", "acts.keep("];
    for (at, call) in calls.iter().flat_map(|call| code.match_indices(call)) {
        let rest = code[at + call.len()..].trim_start();
        if let Some(rest) = rest.strip_prefix('"') {
            found.extend(rest.split('"').next().map(|name| Ok(name.to_owned())));
            continue;
        }
        // A name from further up: `let name = ...` or `let (name, ...) = ...`, and whatever strings
        // stand between that and the call.
        let end = rest.find([',', ')']).unwrap_or(rest.len());
        let name = &rest[..end];
        let bound = [format!("let {name}"), format!("let ({name}")]
            .iter()
            .filter_map(|by| code[..at].rfind(by.as_str()))
            .max();
        let before = found.len();
        if let Some(from) = bound {
            found.extend(literals(&code[from..at]).map(|name| Ok(name.to_owned())));
        }
        if found.len() == before {
            found.push(Err(format!("cannot tell what `{call}{name}` is")));
        }
    }
    found
}

#[test]
fn every_name_the_rooms_call_out_has_a_sound() {
    let rooms = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/zones");
    let mut files = Vec::new();
    sources(&rooms, &mut files);
    let mut silent = Vec::new();
    let mut heard = 0;
    for file in files {
        let code = std::fs::read_to_string(&file).expect("a source file");
        let place = file.strip_prefix(&rooms).unwrap_or(&file).display();
        for name in names(&code) {
            match name {
                Ok(name) if find(&name).is_some() => heard += 1,
                Ok(name) => silent.push(format!("{name} ({place})")),
                Err(why) => silent.push(format!("{why} ({place})")),
            }
        }
    }
    silent.sort();
    silent.dedup();
    assert!(
        silent.is_empty(),
        "give these a sound in src/audio/voices.rs: {silent:#?}"
    );
    assert!(heard >= 15, "only {heard} calls found");
}

#[test]
fn names_are_found_however_they_are_written() {
    let code = r#"
        acts.cue("one", at, 1.0);
        acts.cue(
            "two",
            at, 1.0);
        let (name, strength) = match hit {
            A => ("three", 1.0),
            B => ("four", 0.5),
        };
        acts.cue(name, at, 1.0);
        acts.cue(other, at, 1.0);
        acts.note("five", at, 1.0, 2.0);
        acts.keep("six", at, 1.0, 1.0);
    "#;
    let found = names(code);
    let good: Vec<&str> = found.iter().flatten().map(String::as_str).collect();
    assert_eq!(good, ["one", "two", "three", "four", "five", "six"]);
    assert_eq!(found.iter().filter(|n| n.is_err()).count(), 1);
}

#[test]
fn the_voices_are_in_order_and_none_is_there_twice() {
    for (index, voice) in all().enumerate() {
        assert_eq!(find(voice.name).map(|(i, _)| i), Some(index), "{voice:?}");
        assert!(!voice.list.is_empty() || voice.keeps.is_some(), "{voice:?}");
        assert!(
            match voice.keeps {
                None | Some(Keeps::Hush) => true,
                Some(Keeps::Loop(sound)) => LOOPS.contains(&sound),
                Some(Keeps::Bed(sound)) => BEDS.contains(&sound),
            },
            "{voice:?}"
        );
        assert!(voice.tail.0 >= 0.0 && voice.tail.1 > 0.0, "{voice:?}");
        assert!(voice.size >= 1.0 && voice.gap >= 0.0, "{voice:?}");
        let list = voice.list;
        assert!(
            list.windows(2).all(|w| w[0].delay <= w[1].delay),
            "{voice:?}"
        );
        assert!(list.iter().all(|t| t.gain <= 1.0 && !t.sound.is_loop()));
        assert!(list.iter().all(|t| (0.5..=2.0).contains(&t.rate)));
    }
    assert!(find("nobody-knows").is_none());
}

/// On the last lap nothing is loud and sudden: what begins with a blow of metal on metal is soft.
#[test]
fn nothing_hard_is_loud_on_the_last_lap() {
    use Sound::*;
    let hard = [
        LeverClank,
        SocketClunk,
        ImpactMetal,
        KnifeSwitch,
        GrateDrag,
        HoistChain,
        IronGroan,
        TramBell,
        BellToll,
    ];
    for voice in all().skip(FILM) {
        for part in voice.list.iter().filter(|part| hard.contains(&part.sound)) {
            assert!(part.gain <= 0.35, "{} is too loud: {part:?}", voice.name);
        }
    }
}
