//! The Cutting Room, where the film is cut: a corner of the pool on its last afternoon, whose time goes
//! forwards and backwards with a wheel. What stands still in it bears whoever climbs it.
//!
//! So far only its core, in grey boxes: one bay, one wheel, and the splash.

mod set;
mod state;
mod take;
#[cfg(test)]
mod tests;

use std::f32::consts::TAU;

use relic::prelude::*;

use crate::interact::film::{Deck, FilmSet, run_by};
use crate::interact::spec::{Gameplay, Toy};
use crate::interact::wheel::{RUN_ON, Rim, Wheel};
use crate::script::Step;
use crate::shared::Shared;
use crate::vision::without_ghosts;
use crate::zone::{BuildCtx, BuildResult, Pose, Shot, Zone, yaw_towards};
use crate::zones::platform::{HALF, Platform};

use set::{LEDGE, RIM_WIDE};
use state::{Cutting, PERCHES, ROUND};

/// The middle of the wheel.
const HUB: Vec3 = Vec3::new(-3.0, 0.86, 0.40);
/// Where one stands to turn it.
const STAND: Vec3 = Vec3::new(-3.0, 0.0, 1.35);
/// Where one leaves by, up on the ledge.
const WAY_OUT: Vec3 = Vec3::new(2.0, LEDGE, -HALF.y);

/// Builds the zone.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut room = Platform::over(ctx, 0x6d4a35, 0xb9a58c, &set::floor())?;
    room.way_out(WAY_OUT, Vec3::NEG_Z);
    let at = Vec3::new(-1.0, 0.0, HALF.y - 1.6);
    let arrival = Pose::new(at, yaw_towards(at, take::ENTRY));
    room.way_in(arrival);
    let machine = Shared::new(Cutting::default());
    let mut zone = room.finish("Cutting Room", arrival, &machine);
    let set = set::build(ctx, &mut zone)?;
    light(&mut zone.scene);
    zone.post = without_ghosts(zone.post);

    let wheel = set.wheel;
    let by = machine.clone();
    zone.puzzle = Some(Box::new(move |_: &mut Scene| gameplay(wheel, &by)));
    zone.animate = Some(Box::new(move |scene, _| set.draw(scene, &machine.borrow())));
    let eye = Vec3::Y * 1.62;
    zone.shots.extend([
        Shot::new("wheel", STAND + eye, HUB + Vec3::new(0.0, 0.75, 0.0)),
        Shot::new(
            "ledge",
            Vec3::new(0.2, LEDGE, -1.6) + eye,
            take::ENTRY + Vec3::Y * 0.8,
        ),
    ]);
    zone.script = script();
    Ok(zone)
}

/// Low light from behind the water, so that it has edges.
fn light(scene: &mut Scene) {
    let sun = Vec3::new(-0.55, 0.62, -0.70).normalize();
    scene.set_environment(Some(
        EnvironmentConfig::new(EnvironmentMap::sunset_sky(512, 256, sun))
            .with_intensity(0.45)
            .with_background_intensity(0.55),
    ));
    scene.ambient_light = AmbientLight::new(0xffe2c0, 0.16);
    scene.directional_light = DirectionalLight::new(sun, 3.2)
        .with_color_hex(0xffd9a6)
        .with_cast_shadow(true)
        .with_csm(2, 26.0);
}

/// What there is to do.
fn gameplay(wheel: NodeId, machine: &Shared<Cutting>) -> Gameplay {
    Gameplay {
        display_name: "Cutting Room",
        toys: vec![Toy {
            name: "wheel",
            verb: "Turn",
            // One takes hold of it while looking over it at what it does.
            focus: HUB + Vec3::Y * 0.45,
            radius: RIM_WIDE + 0.25,
            parts: vec![wheel],
            states: 1,
            start: 0,
            // Clockwise is forwards.
            wheel: Some(Wheel::pawled(-TAU, 12)),
        }],
        film: Some(FilmSet {
            machine: Some(run_by(machine)),
            barriers: vec![set::surface()],
            decks: (0..PERCHES)
                .map(|index| Deck {
                    solids: vec![set::solid(index)],
                })
                .collect(),
            apart: true,
            stays_grey: true,
            ..FilmSet::default()
        }),
        bounds: Some((
            Vec3::new(-HALF.x - 1.0, -4.0, -HALF.y - 1.0),
            Vec3::new(HALF.x + 1.0, 20.0, HALF.y + 1.0),
        )),
        ..Gameplay::default()
    }
}

/// Turns the wheel, looks at what comes of it, and climbs it.
fn script() -> Vec<Step> {
    let mut steps = vec![
        Step::Wait(0.8),
        Step::Shot("arrival"),
        Step::WalkTo(STAND),
        Step::LookAt(HUB + Vec3::Y * 0.75),
        Step::Shot("wheel"),
    ];
    let mut turned = take::MOMENTS[0];
    for (to, shot) in [
        (5.3, "splash-1"),
        (5.8, "splash-2"),
        (7.4, "splash-3"),
        (take::SPRING, "splash-4"),
        (10.0, "splash-5"),
        (take::CROWN, "crown"),
    ] {
        steps.extend([
            wind(to - turned),
            Step::Wait(RUN_ON + 0.3),
            Step::Shot(shot),
        ]);
        turned = to;
    }
    steps.extend([
        // Round the wheel and over the water, which bears.
        Step::WalkTo(Vec3::new(-4.3, 0.0, 0.4)),
        Step::LookAt(take::ENTRY + Vec3::Y * 0.9),
        Step::Shot("climb-1"),
    ]);
    steps.extend(climb());
    let top = Vec3::new(0.2, LEDGE, -2.2);
    steps.extend([
        Step::Jump,
        Step::WalkTo(top),
        Step::LookAt(take::ENTRY + Vec3::Y * 0.8),
        Step::Shot("ledge"),
        Step::WalkTo(WAY_OUT + Vec3::Z * 2.4),
        Step::LookAt(WAY_OUT + Vec3::Y * 1.1),
        Step::Shot("way-out"),
        Step::WalkTo(WAY_OUT + Vec3::Z * 0.5),
    ]);
    steps
}

/// Turns the wheel by `take` seconds of the take, some of which it runs on by itself.
fn wind(take: f32) -> Step {
    const SECONDS: f32 = 1.6;
    const DT: f32 = 1.0 / 120.0;
    /// The circle in which the hand of a script goes round.
    const CIRCLE: f32 = 0.12;
    /// How fast a hand at rest would turn the wheel: it only counts for how fast one can go.
    const PACE: f32 = 3.0;
    let wanted = take.abs() / ROUND * TAU;
    // How far a hand has to go for that comes out of trying.
    let goes = |hand: f32| {
        let mut rim = Rim::on_flywheel();
        let fast = hand / SECONDS;
        let turned: f32 = (1..(SECONDS / DT) as u32)
            .map(|k| {
                let way = Vec2::from_angle(-fast * DT * k as f32);
                -rim.step(DT, way * (fast * CIRCLE * DT), -PACE)
            })
            .sum();
        turned - rim.speed() * 0.5 * RUN_ON
    };
    let (mut low, mut high) = (0.0, wanted);
    for _ in 0..20 {
        let middle = 0.5 * (low + high);
        if goes(middle) < wanted {
            low = middle;
        } else {
            high = middle;
        }
    }
    Step::Wind {
        turns: -low.copysign(take) / TAU,
        seconds: SECONDS,
    }
}

/// From lump to lump of the crown.
fn climb() -> Vec<Step> {
    const SHOTS: [&str; take::RIM] = ["climb-2", "climb-3", "climb-4", "climb-5", "climb-6"];
    let tops: Vec<Vec3> = (0..take::RIM)
        .filter_map(|index| take::clot(index, take::CROWN))
        .collect();
    let mut steps = Vec::new();
    for (index, (top, shot)) in tops.iter().zip(SHOTS).enumerate() {
        if index > 0 {
            steps.push(Step::Jump);
        }
        let next = tops.get(index + 1).copied();
        steps.extend([
            Step::WalkTo(*top),
            Step::LookAt(next.unwrap_or(WAY_OUT + Vec3::Y * 0.6)),
            Step::Shot(shot),
        ]);
    }
    steps
}
