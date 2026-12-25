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

/// Round the first wheel to the edge of the pool.
const ROUND_IT: [Vec3; 2] = [Vec3::new(-3.1, 0.0, 1.7), Vec3::new(-3.1, 0.0, 0.0)];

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
        (take::CROWN, "crown"),
        (7.75, "splash-2"),
        (take::SPRING, "splash-3"),
        (11.4, "calm"),
    ] {
        steps.extend(wind(Bay::Pool, turned, to));
        steps.push(Step::Shot(shot));
        turned = to;
    }
    // Onto the water where it will come up again when time runs back, up with it, and onto the ledge.
    let last = take::CLOTS - 1;
    let rises = take::lump(last, take::lands(last)).with_y(0.0);
    let ledge = Vec3::new(0.15, LEDGE, -2.5);
    steps.extend(ROUND_IT.map(Step::WalkTo));
    steps.extend([
        Step::WalkTo(rises),
        Step::LookAt(rises + Vec3::new(-1.1, -0.2, -0.5)),
        Step::Goggles,
        Step::Wait(2.5),
        Step::Shot("ride"),
        Step::Wait(1.6),
        Step::Goggles,
        Step::LookAt(ledge),
        Step::Shot("ride-top"),
        Step::Jump,
        Step::WalkTo(take::ball(take::SPRING).position),
        Step::Wait(0.6),
        Step::Jump,
        Step::WalkTo(ledge),
        // There is nothing yet to go on by from here. Down again, on the water.
        Step::WalkTo(Vec3::new(-1.6, 0.0, -1.5)),
        Step::Wait(0.6),
    ]);
    steps.extend(ROUND_IT.iter().rev().copied().map(Step::WalkTo));
    steps.push(Step::WalkTo(stand(Bay::Pool)));
    // The crown is a stair too, but one that ends in the air, until something comes down on it. It stays.
    steps.extend(wind(Bay::Pool, take::SPRING, take::CROWN));
    steps.extend(ROUND_IT.map(Step::WalkTo));
    steps.extend([
        Step::WalkTo(Vec3::new(-3.9, 0.0, -0.3)),
        Step::LookAt(take::ENTRY + Vec3::Y * 1.2),
        Step::Shot("climb-1"),
    ]);
    steps.extend(ROUND_IT.iter().rev().copied().map(Step::WalkTo));
    steps.push(Step::WalkTo(stand(Bay::Pool)));
    // Round to the third wheel.
    steps.extend([
        Step::WalkTo(Vec3::new(2.4, 0.0, 5.4)),
        Step::WalkTo(stand(Bay::Tower)),
        Step::LookAt(HUBS[2] + Vec3::new(0.0, 1.7, -4.0)),
        Step::Shot("slide"),
    ]);
    // The key out of the air, and the water back.
    let at = |t: f32| tower::key(t).map_or(HUBS[2], |key| key.position);
    let key = at(tower::REACHED);
    let [_, _, thrown, _] = tower::MOMENTS;
    steps.extend(wind(Bay::Tower, tower::WATER, 12.0));
    steps.push(Step::Shot("chain"));
    steps.extend(wind(Bay::Tower, 12.0, thrown));
    steps.extend([Step::LookAt(at(thrown)), Step::Shot("key-leaves")]);
    steps.extend(wind(Bay::Tower, thrown, tower::REACHED));
    let aside = Vec3::new(6.6, 0.0, 2.4);
    steps.extend([
        Step::LookAt(key + Vec3::Y * 0.3),
        Step::Shot("key-in-the-air"),
        Step::WalkTo(aside),
        Step::WalkTo(Vec3::new(key.x + 1.0, 0.0, -0.9)),
        Step::LookAt(key),
        Step::Shot("key"),
        Step::Interact,
        Step::Wait(0.4),
        Step::WalkTo(aside),
        Step::WalkTo(stand(Bay::Tower)),
        Step::LookAt(HUBS[2] + Vec3::Y * 0.3),
    ]);
    steps.extend(wind(Bay::Tower, tower::REACHED, tower::WATER));
    steps.extend([
        Step::LookAt(HUBS[2] + Vec3::new(0.0, 1.9, -4.0)),
        Step::Shot("water-again"),
        Step::WalkTo(Vec3::new(3.4, 0.0, 4.6)),
        Step::WalkTo(stand(Bay::Deck)),
        Step::LookAt(HUBS[1] + Vec3::new(0.0, 1.8, -3.0)),
        Step::Shot("deck"),
    ]);
    steps.extend(wind(Bay::Deck, gust::MOMENTS[0], 8.0));
    steps.push(Step::Shot("gust-1"));
    steps.extend(wind(Bay::Deck, 8.0, gust::GUST));
    steps.extend([
        Step::LookAt(HUBS[1] + Vec3::new(0.3, 2.3, -4.0)),
        Step::Shot("gust-2"),
        Step::LookAt(Vec3::new(0.0, 22.0, 21.0)),
        Step::Shot("vortex"),
    ]);
    // On until one of the airbeds lies on the pool, and back up with it.
    steps.extend(wind(Bay::Deck, gust::GUST, gust::DOWN));
    let bed = gust::bed(gust::DOWN, take::holds(take::CROWN)).position;
    steps.extend([
        Step::WalkTo(Vec3::new(-0.8, 0.0, 2.2)),
        Step::WalkTo(Vec3::new(-0.75, 0.0, 0.0)),
        Step::LookAt(bed),
        Step::Shot("airbed"),
    ]);
    // Up the crown and onto it.
    steps.extend(ROUND_IT.iter().rev().copied().map(Step::WalkTo));
    steps.extend(ROUND_IT.iter().copied().map(Step::WalkTo));
    steps.push(Step::WalkTo(Vec3::new(-5.0, 0.0, -0.6)));
    const CLIMB: [&str; take::RIM] = ["climb-2", "climb-3", "climb-4", "climb-5", "climb-6"];
    let mut tops: Vec<Vec3> = (0..take::RIM - 1)
        .filter_map(|index| take::clot(index, take::CROWN))
        .collect();
    tops.push(bed);
    steps.extend(leaps(&tops, &CLIMB, Vec3::new(0.15, LEDGE + 0.8, -2.48)));
    steps.extend([
        Step::LookAt(Vec3::new(2.0, LEDGE + 0.6, -4.2)),
        Step::Goggles,
        Step::Wait(2.2),
        Step::Shot("flight-1"),
        Step::Wait(1.6),
        Step::LookAt(Vec3::new(3.4, LEDGE + 0.8, -5.0)),
        Step::Shot("flight-2"),
        Step::Wait(4.4),
        Step::Shot("flight-3"),
        Step::Goggles,
        Step::Wait(0.6),
        Step::WalkTo(ledge),
        Step::LookAt(take::ENTRY + Vec3::Y * 0.8),
        Step::Shot("ledge"),
        Step::LookAt(gust::flyer(1, gust::GUST).position),
        Step::Shot("gust-3"),
    ]);
    const GUST: [&str; gust::FLYERS] = [
        "gust-4", "gust-5", "gust-6", "gust-7", "gust-8", "gust-9", "gust-10",
    ];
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
        Step::LookAt(WAY_OUT + Vec3::Y * 1.3),
        Step::Wait(1.2),
        Step::Shot("ends-1"),
        Step::Wait(0.9),
        Step::Shot("ends-2"),
        Step::LookAt(Vec3::new(0.6, 4.6, -1.0)),
        Step::Wait(2.0),
        Step::Shot("ends-3"),
        Step::Wait(3.0),
        Step::LookAt(WAY_OUT + Vec3::Y * 1.0),
        Step::Shot("ends-4"),
        Step::WalkTo(WAY_OUT - Vec3::Z * 0.2),
    ]);
    steps
}

/// From one of `tops` to the next, always looking on towards `last`; a picture on each.
fn leaps(tops: &[Vec3], shots: &[&'static str], last: Vec3) -> Vec<Step> {
    let mut steps = Vec::new();
    for (index, (top, shot)) in tops.iter().zip(shots).enumerate() {
        if index > 0 {
            steps.push(Step::Jump);
        }
        let next = tops.get(index + 1).copied().unwrap_or(last);
        steps.extend([Step::WalkTo(*top), Step::LookAt(next), Step::Shot(shot)]);
    }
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
