//! What the rides of the third lap sound like from inside: slides at both ends, and in between a
//! trolley on a long straight, where the wall of the tube turns into film, a corridor, a hillside
//! or a beam of light. Those of the last lap are in `reels/late.rs`.

pub mod late;

/// The levels of one of them at one place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reel {
    /// Whether it is a ride of film, which has a wall between the rooms and the rider, and a trolley.
    pub film: bool,
    /// The room whose bed is heard through the wall, or the `"hillside"`.
    pub heard: &'static str,
    /// How loud that is, where it is no ride of film.
    pub air: f32,
    /// How much of a water slide it is here, `0.0..=1.0`.
    pub water: f32,
    /// How much of a tube, whose wall is heard.
    pub tube: f32,
    /// How loud the wheels of the trolley are at full speed, and how fast they clatter; where it is no ride of
    /// film, as parts of what those of the tram are.
    pub wheels: (f32, f32),
    /// How loud the motor of the tram is, as a part of what it is elsewhere.
    pub motor: f32,
    /// How loud the film rattles in its gate at full speed.
    pub gate: f32,
    /// How loud the projector is that one rides towards, and how fast it runs.
    pub projector: (f32, f32),
    /// How loud the gramophone is, somewhere behind the doors.
    pub waltz: f32,
    /// How loud the glasses sound that the last lap is played on.
    pub glass: f32,
    /// How loud all the slippers are.
    pub robes: f32,
    /// How near one is to the heart of the whale, `0.0..=1.0`.
    pub heart: f32,
}

/// `0.0` before `from`, `1.0` after `to`.
fn ramp(from: f32, to: f32, x: f32) -> f32 {
    let k = ((x - from) / (to - from)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Where the closed tube at the start has ended and where the one at the end begins, as fractions of
/// the ride: the first and the last bend of all of them.
const STRAIGHT: (f32, f32) = (0.13, 0.85);
/// Where the film jams on the last of them: it slows down, and stands.
const JAMS: (f32, f32) = (0.32, 0.42);

/// The ride called `link` at `at`, a fraction of its length, if it is one of these.
pub fn reel(link: &str, at: f32) -> Option<Reel> {
    let (opens, closes) = STRAIGHT;
    let on = ramp(opens - 0.03, opens + 0.05, at) * (1.0 - ramp(closes - 0.05, closes + 0.03, at));
    let water = 1.0 - 0.85 * on;
    let plain = Reel {
        film: true,
        heard: "house",
        air: 1.0,
        water,
        tube: water,
        motor: 1.0,
        wheels: (0.30 * on, 1.5),
        gate: 0.0,
        projector: (0.0, 1.0),
        waltz: 0.0,
        glass: 0.0,
        robes: 0.0,
        heart: 0.0,
    };
    let half = at < 0.5;
    // The lens is where the last tube begins.
    let lens = 0.12 + 0.55 * ramp(0.2, 0.74, at) * (1.0 - ramp(0.74, 0.92, at));
    Some(match link {
        "film-house-pier" => Reel {
            heard: if half { "house" } else { "pier" },
            wheels: (0.16 * on, 1.5),
            gate: 0.75 * on,
            ..plain
        },
        // On carpet.
        "corridor-house-hotel" => Reel {
            heard: if half { "house" } else { "hotel" },
            wheels: (0.12 * on, 0.9),
            waltz: 0.30 * ramp(0.15, 0.6, at) * (1.0 - 0.5 * ramp(0.86, 1.0, at)),
            ..plain
        },
        "model-house-miniature" => Reel {
            heard: "hillside",
            wheels: (0.22 * on, 1.7),
            ..plain
        },
        "beam-pier-house" | "beam-hotel-house" => Reel {
            projector: (lens, 1.0),
            ..plain
        },
        "beam-miniature-house" => {
            let runs = 1.0 - ramp(JAMS.0, JAMS.1, at);
            // Through the hole the last screening is already waiting, with nothing on.
            Reel {
                projector: (0.45 * runs, 0.35 + 0.65 * runs),
                ..plain
            }
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::{AWAY, BACK, LINKS, MATINEE};

    #[test]
    fn every_film_ride_starts_and_ends_as_a_slide_and_is_none_in_between() {
        for index in AWAY.into_iter().chain(BACK) {
            let name = LINKS[index].name;
            let at = |k| reel(name, k).expect("a film ride");
            assert!(at(0.02).water > 0.99 && at(0.98).water > 0.99, "{name}");
            assert!(at(0.5).water < 0.2 && at(0.5).wheels.0 > 0.1, "{name}");
            for k in 0..=100 {
                let here = at(k as f32 * 0.01);
                for gain in [here.wheels.0, here.gate, here.projector.0, here.waltz] {
                    assert!((0.0..=0.8).contains(&gain), "{name}: {here:?}");
                }
                assert!((0.3..=1.0).contains(&here.projector.1), "{name}");
            }
        }
        assert_eq!(reel(LINKS[MATINEE].name, 0.5), None, "that is a slide");
    }

    #[test]
    fn the_film_jams_once_on_the_very_last_ride() {
        let runs = |link, at| reel(link, at).map(|r| r.projector.0).unwrap_or_default();
        assert!(runs("beam-miniature-house", 0.2) > 0.4);
        assert_eq!(runs("beam-miniature-house", 0.6), 0.0);
        assert!(runs("beam-pier-house", 0.7) > 0.5);
    }
}
