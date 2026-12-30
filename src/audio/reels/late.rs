//! What the rides of the last lap sound like from inside: the tram that leaves its rails, and the slides from
//! Terminus to its rooms and back. Where something happens comes from the rides themselves
//! ([`crate::links::ear`], [`crate::links::late`]).

use super::{Reel, ramp};
use crate::links::{ear, late};

/// A slide in its tube, with the room behind it.
const TUBE: Reel = Reel {
    film: false,
    heard: "terminus",
    air: 0.4,
    water: 0.8,
    tube: 1.0,
    wheels: (0.0, 1.0),
    motor: 1.0,
    gate: 0.0,
    projector: (0.0, 1.0),
    waltz: 0.0,
    glass: 0.0,
    robes: 0.0,
    heart: 0.0,
};
/// How far to either side of the place where the roof stops the tube is still heard, as a fraction of a ride.
const EDGE: f32 = 0.012;

/// `1.0` from `from` to `to`, and `0.0` a little before and after.
fn between((from, to): (f32, f32), edge: f32, x: f32) -> f32 {
    ramp(from - edge, from + edge, x) * (1.0 - ramp(to - edge, to + edge, x))
}

/// Up from the first of `at` to the second, and down from the third to the last.
fn swell(at: [f32; 4], x: f32) -> f32 {
    ramp(at[0], at[1], x) * (1.0 - ramp(at[2], at[3], x))
}

/// The ride called `link` at `at`, a fraction of its length, `s` metres on, if it is one of these.
pub fn reel(link: &str, at: f32, s: f32) -> Option<Reel> {
    Some(match link {
        "tram-depot-terminus" => tram(late::seconds(at), s),
        // Out into the night, through the cloud into the sea, over it once more, and down for good.
        "slide-terminus-deep-sky" => {
            let [under, up, down] = ear::STAR_DIVES;
            let open = between(ear::STAR_OPEN, EDGE, at);
            let sea = (under..up).contains(&at) || at >= down;
            Reel {
                heard: if sea { "deep-end" } else { "terminus" },
                air: if sea { 0.7 } else { 0.4 + 0.5 * open },
                water: if sea { 0.25 } else { 0.8 - 0.2 * open },
                tube: 1.0 - open,
                ..TUBE
            }
        }
        // Down her throat, round her heart, and out by the blowhole, on running water all the way.
        "slide-deep-sky-terminus" => {
            let within = between(ear::WITHIN, EDGE, at);
            let open = 1.0 - ramp(ear::CLOUD - EDGE, ear::CLOUD + 0.02, at);
            let inside = (ear::WITHIN.0..ear::WITHIN.1).contains(&at);
            Reel {
                heard: if inside { "deep-end" } else { "terminus" },
                air: if inside { 0.45 } else { 0.4 + 0.5 * open },
                water: 0.8 - 0.1 * within,
                tube: 1.0 - open,
                heart: swell([0.115, 0.150, 0.425, 0.465], at),
                ..TUBE
            }
        }
        // Through the middle of three hundred pictures, with a lamp behind each: hardly any water.
        "slide-terminus-cutting" => {
            let open = between(ear::VORTEX, EDGE, at);
            let half = at > 0.5;
            Reel {
                heard: if half { "cutting" } else { "terminus" },
                air: 0.4 + 0.4 * open,
                water: 0.8 - 0.5 * open,
                tube: 1.0 - open,
                ..TUBE
            }
        }
        // On the film, into a projector as large as a house, and out by its lens on a beam of light.
        "slide-cutting-terminus" => {
            let film = between(ear::FILM, EDGE, at);
            let out = ear::LENS[2];
            let bare =
                ramp(ear::FILM.0 - EDGE, ear::FILM.0 + EDGE, at) * (1.0 - ramp(0.90, 0.94, at));
            let near = 0.10 + 0.40 * ramp(ear::FILM.1 - 0.30, ear::FILM.1 + 0.01, at);
            let loud = near + (0.12 - near) * ramp(out - 0.01, out + 0.05, at);
            Reel {
                heard: if at < 0.45 { "cutting" } else { "terminus" },
                air: 0.4,
                water: 0.8 * (1.0 - bare),
                tube: 1.0 - bare,
                gate: 0.45 * film,
                projector: (loud * bare, 0.6),
                ..TUBE
            }
        }
        // In glass, through bright mist.
        "slide-terminus-yous" => {
            let clear = ramp(12.0, 20.0, s) * (1.0 - ramp(188.0, 198.0, s));
            Reel {
                heard: if s < 188.0 { "terminus" } else { "yous" },
                air: 0.4 + 0.3 * clear,
                water: 0.8 - 0.3 * clear,
                tube: 1.0 - 0.65 * clear,
                ..TUBE
            }
        }
        // Down the drain after the parade; the bore ends like a horn, and there is the evening.
        "slide-yous-terminus" => {
            let [mouth, _, horn, shut] = ear::BORE;
            let bare = ramp(mouth - 2.0, mouth + 2.0, s) * (1.0 - ramp(shut - 2.0, shut + 2.0, s));
            let falls = 1.0 - 0.80 * ramp(92.0, 115.0, s) * (1.0 - ramp(shut - 1.0, shut + 5.0, s));
            Reel {
                heard: if s < horn { "yous" } else { "terminus" },
                air: 0.4 + 0.5 * bare,
                water: 0.8 * falls,
                tube: 1.0 - bare,
                robes: 0.40
                    * ramp(mouth - 8.0, mouth + 6.0, s)
                    * (1.0 - ramp(horn - 6.0, horn + 12.0, s)),
                ..TUBE
            }
        }
        // Lap one again. The river falls silent, and at the end there is only the sea.
        "slide-terminus-last-door" => {
            let [mouth, shore] = ear::river();
            let pale = ear::pale(s);
            // It runs out into the sea a while before the light has quite gone over.
            let runs = 1.0 - pale.max(ramp(shore - 70.0, shore, s));
            let out = ramp(mouth - 2.0, mouth + 4.0, s);
            let sea = pale > 0.6;
            Reel {
                heard: match () {
                    () if out <= 0.0 => "terminus",
                    () if sea => "last-door",
                    () => "hillside",
                },
                air: 0.4 + 0.6 * out,
                water: 0.12 + 0.68 * runs,
                tube: 1.0 - 0.9 * out,
                glass: 0.08 * ramp(mouth, mouth + 24.0, s) * runs,
                ..TUBE
            }
        }
        _ => return None,
    })
}

/// The last tram after `t` seconds, `s` metres on. It takes over from the shed while that is still far below it.
fn tram(t: f32, s: f32) -> Reel {
    let cloud = 0.5 * swell([36.5, 38.5, 44.5, 46.5], t);
    let (from, to) = late::LOOKS_IN;
    let whale = 0.55 * swell([from - 1.6, from, to, to + 2.0], t);
    let least = 1.0 - cloud.max(whale);
    // What is on the rails is under water for a while.
    let wet = ramp(late::WATER[0] + 3.0, late::WATER[1], t)
        * (1.0 - ramp(late::WATER[2], late::WATER[3] - 1.0, t));
    let high = t > 41.0;
    // The rails begin where the tunnel stays behind, and after a while one has got used to them.
    let rolls = ramp(late::RAILS - 3.0, late::RAILS + 9.0, s) * (1.0 - 0.3 * ramp(11.0, 16.0, t));
    Reel {
        heard: if high { "terminus" } else { "hillside" },
        air: if high { 0.6 } else { ramp(9.0, 14.0, t) },
        wheels: (rolls * least * (1.0 - 0.5 * wet), 1.0 - 0.2 * wet),
        motor: least,
        glass: 0.6 * swell(late::PETALS, t),
        ..TUBE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::{LATE_TRAM, LINKS, ONWARD, RETURN};

    fn rides() -> impl Iterator<Item = usize> {
        [LATE_TRAM].into_iter().chain(ONWARD).chain(RETURN)
    }

    /// Every ride of the last lap has levels of its own, and none of them is that of a ride of film.
    #[test]
    fn every_ride_of_the_last_lap_has_its_own_levels_and_none_is_loud() {
        for index in rides() {
            let name = LINKS[index].name;
            for k in 0..=400 {
                let at = k as f32 / 400.0;
                let reel = reel(name, at, at * 200.0).expect("one of these");
                assert!(!reel.film, "{name}");
                let all = [
                    reel.air,
                    reel.water,
                    reel.tube,
                    reel.wheels.0,
                    reel.motor,
                    reel.heart,
                ];
                assert!(
                    all.iter().all(|k| (0.0..=1.0).contains(k)),
                    "{name} at {at}: {reel:?}"
                );
                for gain in [reel.gate, reel.projector.0, reel.glass, reel.robes] {
                    assert!((0.0..=0.6).contains(&gain), "{name} at {at}: {reel:?}");
                }
            }
        }
    }

    /// There is no hall and no fluorescent lamp anywhere on them, and crickets only where one sees the hill.
    #[test]
    fn they_hear_the_places_they_go_through() {
        for index in rides() {
            let name = LINKS[index].name;
            let hears = |at: f32| reel(name, at, at * 200.0).map(|reel| reel.heard);
            for k in 0..=100 {
                let heard = hears(k as f32 * 0.01).expect("one of these");
                assert_ne!(heard, "hall", "{name}");
                let hill = ["tram-depot-terminus", "slide-terminus-last-door"].contains(&name);
                assert!(hill || heard != "hillside", "{name}");
            }
        }
        assert_eq!(reel("slide-hall-hall", 0.5, 30.0), None);
    }

    #[test]
    fn the_last_river_falls_silent() {
        let [mouth, sea] = ear::river();
        let at = |s| reel("slide-terminus-last-door", 0.5, s).expect("it is one");
        assert!(at(mouth + 30.0).water > 0.75 && at(sea).water < 0.13);
        assert!(at(mouth + 30.0).glass > 0.07 && at(sea).glass == 0.0);
        assert!(at(mouth + 30.0).tube < 0.11 && at(sea + 50.0).tube < 0.11);
        assert_eq!(
            (at(mouth + 30.0).heard, at(sea).heard),
            ("hillside", "last-door")
        );
    }
}
