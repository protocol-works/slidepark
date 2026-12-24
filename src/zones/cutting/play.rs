//! The script: turns the wheels as a player would, and climbs through the picture.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::plan::{Bay, HUBS, LEDGE, TOP, WAY_OUT, stand};
use super::state::{ROUND, wound_to};
use super::{gust, take, tower};
use crate::interact::wheel::{RUN_ON, Rim};
use crate::script::Step;

/// Seconds after a wheel is let go until time has settled.
const SETTLES: f32 = RUN_ON + 1.1;

/// Turns the wheels, looks at what comes of it, takes the key, and climbs out.
pub fn script() -> Vec<Step> {
    let mut steps = vec![
        Step::Wait(1.2),
        Step::Shot("arrival"),
        Step::LookAt(Vec3::new(1.0, 17.0, 10.0)),
        Step::Shot("drum"),
        Step::WalkTo(Vec3::new(-1.9, 0.0, 14.5)),
        Step::LookAt(HUBS[0] + Vec3::new(-0.3, 0.3, 0.0)),
        Step::Shot("cutter"),
        Step::WalkTo(stand(Bay::Pool)),
        Step::LookAt(HUBS[0] + Vec3::Y * 0.75),
        Step::Shot("wheel"),
    ];
    // The dive, to and fro.
    let mut turned = take::MOMENTS[0];
    for (to, shot) in [
        (5.3, "splash-1"),
        (7.75, "splash-2"),
        (take::SPRING, "splash-3"),
        (11.4, "calm"),
    ] {
        steps.extend(wind(Bay::Pool, turned, to));
        steps.push(Step::Shot(shot));
        turned = to;
    }
    // Onto the water where it will come up again when time runs back, and up with it. Long enough for
    // the other two takes to come to their beginning.
    let last = take::CLOTS - 1;
    let rises = take::lump(last, take::lands(last)).with_y(0.0);
    let beside = [Vec3::new(-1.2, 0.0, 2.4), Vec3::new(-2.1, 0.0, 0.0)];
    steps.extend(beside.map(Step::WalkTo));
    steps.extend([
        Step::WalkTo(rises),
        Step::LookAt(take::ENTRY + Vec3::new(-0.6, 1.0, -0.6)),
        Step::Shot("ride-1"),
        Step::Goggles,
        Step::Wait(1.75),
        Step::Shot("ride-2"),
        Step::Wait(1.5),
        Step::Shot("ride-3"),
        Step::Wait(4.5),
        Step::Goggles,
        Step::Wait(0.6),
        Step::WalkTo(beside[1]),
        Step::WalkTo(beside[0]),
        Step::WalkTo(stand(Bay::Pool)),
    ]);
    steps.extend(wind(Bay::Pool, take::SPRING, take::CROWN));
    steps.push(Step::Shot("crown"));
    // The key out of the air, and the water back.
    let key = Vec3::new(5.2, 1.9, -2.4);
    let [runs, thrown] = tower::MOMENTS;
    steps.extend([
        Step::WalkTo(Vec3::new(4.0, 0.0, 5.4)),
        Step::WalkTo(stand(Bay::Tower)),
        Step::LookAt(HUBS[2] + Vec3::new(0.0, 1.7, -4.0)),
        Step::Shot("slide-dry"),
    ]);
    steps.extend(wind(Bay::Tower, 0.0, runs));
    steps.push(Step::Shot("slide"));
    steps.extend(wind(Bay::Tower, runs, 11.0));
    steps.push(Step::Shot("chain"));
    steps.extend(wind(Bay::Tower, 11.0, thrown));
    steps.extend([
        Step::LookAt(key + Vec3::Y * 0.3),
        Step::Shot("key-in-the-air"),
        Step::WalkTo(Vec3::new(4.7, 0.0, 2.6)),
        Step::WalkTo(Vec3::new(5.4, 0.0, -1.0)),
        Step::LookAt(key),
        Step::Shot("key"),
        Step::Interact,
        Step::Wait(0.4),
        Step::WalkTo(Vec3::new(4.7, 0.0, 2.6)),
        Step::WalkTo(stand(Bay::Tower)),
        Step::LookAt(HUBS[2] + Vec3::Y * 0.3),
    ]);
    steps.extend(wind(Bay::Tower, thrown, runs));
    steps.extend([
        Step::LookAt(HUBS[2] + Vec3::new(0.0, 1.9, -4.0)),
        Step::Shot("water-again"),
        Step::WalkTo(stand(Bay::Deck)),
        Step::LookAt(HUBS[1] + Vec3::new(0.0, 1.8, -3.0)),
        Step::Shot("deck"),
    ]);
    steps.extend(wind(Bay::Deck, 0.0, 8.0));
    steps.push(Step::Shot("gust-1"));
    steps.extend(wind(Bay::Deck, 8.0, gust::GUST));
    steps.extend([
        Step::LookAt(HUBS[1] + Vec3::new(0.3, 2.3, -4.0)),
        Step::Shot("gust-2"),
        Step::LookAt(Vec3::new(0.0, 22.0, 21.0)),
        Step::Shot("vortex"),
        // Round the first wheel and over the water, which bears.
        Step::WalkTo(Vec3::new(-1.2, 0.0, 2.4)),
        Step::WalkTo(Vec3::new(-2.1, 0.0, 0.0)),
        Step::WalkTo(Vec3::new(-3.3, 0.0, -0.7)),
        Step::LookAt(take::ENTRY + Vec3::Y * 0.9),
        Step::Shot("climb-1"),
    ]);
    const CLIMB: [&str; take::RIM] = ["climb-2", "climb-3", "climb-4", "climb-5", "climb-6"];
    let tops: Vec<Vec3> = (0..take::RIM)
        .filter_map(|index| take::clot(index, take::CROWN))
        .collect();
    let ledge = Vec3::new(0.15, LEDGE, -2.5);
    steps.extend(leaps(&tops, &CLIMB, ledge));
    steps.extend([
        Step::LookAt(take::ENTRY + Vec3::Y * 0.8),
        Step::Shot("ledge"),
        Step::LookAt(gust::flyer(1, gust::GUST).position),
        Step::Shot("gust-3"),
    ]);
    const GUST: [&str; gust::FLYERS] = ["gust-4", "gust-5", "gust-6", "gust-7"];
    let tops: Vec<Vec3> = (0..gust::FLYERS)
        .map(|index| gust::flyer(index, gust::GUST).position)
        .collect();
    // They hang as a stair, up to the last.
    let last = Vec3::new(4.75, TOP, -6.75);
    for (index, shot) in GUST.into_iter().enumerate() {
        let next = tops.get(index + 1).copied().unwrap_or(last);
        steps.extend([
            Step::WalkTo(tops[index]),
            Step::LookAt(next),
            Step::Shot(shot),
        ]);
    }
    steps.extend([Step::Jump, Step::WalkTo(last)]);
    steps.extend([
        Step::LookAt(Vec3::new(-1.5, 1.6, -2.0)),
        Step::Shot("top"),
        Step::LookAt(Vec3::new(1.0, 6.4, 0.0)),
        Step::Shot("back"),
        Step::WalkTo(WAY_OUT + Vec3::new(-0.1, 0.0, 1.55)),
        Step::LookAt(tower::PADLOCK),
        Step::Shot("padlock"),
        Step::Interact,
        Step::Wait(0.8),
        Step::LookAt(Vec3::new(0.6, 4.6, -1.0)),
        Step::Shot("ends-1"),
        Step::Wait(3.0),
        Step::Shot("ends-2"),
        Step::LookAt(WAY_OUT + Vec3::Y * 1.0),
        Step::Wait(3.0),
        Step::Shot("ends-3"),
        Step::WalkTo(WAY_OUT + Vec3::Z * 0.32),
    ]);
    steps
}

/// From one of `tops` to the next, and on to `last`; a picture on each.
fn leaps(tops: &[Vec3], shots: &[&'static str], last: Vec3) -> Vec<Step> {
    let mut steps = Vec::new();
    for (index, (top, shot)) in tops.iter().zip(shots).enumerate() {
        if index > 0 || top.y > 2.0 {
            steps.push(Step::Jump);
        }
        let next = tops.get(index + 1).copied().unwrap_or(last);
        steps.extend([Step::WalkTo(*top), Step::LookAt(next), Step::Shot(shot)]);
    }
    steps.extend([Step::Jump, Step::WalkTo(last)]);
    steps
}

/// Turns the wheel of `bay` from the moment `from` to the moment `to`; some of the way it runs on by
/// itself, and waits until it has settled.
pub fn wind(bay: Bay, from: f32, to: f32) -> [Step; 3] {
    const DT: f32 = 1.0 / 120.0;
    /// The circle in which the hand of a script goes round.
    const CIRCLE: f32 = 0.12;
    /// How fast a hand at rest would turn the wheel: it only counts for how fast one can go.
    const PACE: f32 = 3.0;
    let take = wound_to(to, bay.moments()) - wound_to(from, bay.moments());
    let wanted = take.abs() / ROUND * TAU;
    let seconds = (wanted / TAU * 1.1).max(1.4);
    // How far a hand has to go for that comes out of trying.
    let goes = |hand: f32| {
        let mut rim = Rim::on_flywheel();
        let fast = hand / seconds;
        let turned: f32 = (1..(seconds / DT) as u32)
            .map(|k| {
                let way = Vec2::from_angle(-fast * DT * k as f32);
                -rim.step(DT, way * (fast * CIRCLE * DT), -PACE)
            })
            .sum();
        turned - rim.speed() * 0.5 * RUN_ON
    };
    let (mut low, mut high) = (0.0, wanted * 1.2);
    for _ in 0..20 {
        let middle = 0.5 * (low + high);
        if goes(middle) < wanted {
            low = middle;
        } else {
            high = middle;
        }
    }
    [
        Step::LookAt(HUBS[bay as usize] + Vec3::Y * 0.75),
        Step::Wind {
            turns: -low.copysign(take) / TAU,
            seconds,
        },
        Step::Wait(SETTLES),
    ]
}
