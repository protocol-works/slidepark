//! The scripted walk through the Deep Sky: the three stars, and out through her mouth.

use relic::prelude::*;

use super::plan::{
    self, ARRIVAL, BEACH, BELLY, EYE, FUNNEL, ISLANDS, LAMP, NET, PEDALO, STAND, VIEW,
};
use super::state::{self, PARASOL};
use crate::script::Step;
use crate::zone::Exit;

const EYES: Vec3 = Vec3::new(0.0, 1.62, 0.0);

/// Where hole `index` is while she hangs over the islands.
fn hole(index: usize) -> Vec3 {
    plan::ROOST.place(plan::hole(index).0)
}

/// The three stars, from the arrival and back there.
pub fn solve() -> Vec<Step> {
    let stand = ISLANDS[STAND].at + Vec3::Z * 1.3;
    let lamp = LAMP + Vec3::Y * plan::LAMP_STAR;
    // The eyes at the top of the second bounce beside it.
    let top = plan::PUFFS[0].at + Vec3::new(1.3, 7.7, 1.2);
    let beach = ISLANDS[BEACH].at;
    let rock = ISLANDS[NET].at;
    let view = ISLANDS[VIEW].at;
    // Where the falling star is when the sea has caught it and it has sunk a while.
    let sinks = Vec3::new(16.6, 5.0, 12.3);
    let board = plan::BOARD;
    let mut steps = vec![
        Step::Wait(0.6),
        Step::LookAt(Vec3::new(2.0, 13.0, -14.0)),
        Step::Shot("arrival"),
        Step::Goggles,
        Step::Wait(1.0),
        Step::Shot("the-sea"),
        // Into the ring of the six, who do what was done a moment ago.
        Step::SwimTo(Vec3::new(9.6, 5.6, 16.6)),
        Step::LookAt(Vec3::new(6.0, 7.4, 4.0)),
        Step::Wait(0.6),
        Step::Shot("the-six"),
        // Down to the pedal boat, for the first.
        Step::SwimTo(Vec3::new(-9.8, 1.5, 9.6)),
        Step::LookAt(PEDALO + Vec3::Y * 1.0),
        Step::Shot("down-there"),
        Step::SwimTo(PEDALO + Vec3::new(0.6, 6.0, 3.2)),
        Step::SwimTo(PEDALO + Vec3::new(0.1, 2.6, 1.5)),
        Step::LookAtItem(0),
        Step::Shot("pedal-boat"),
        Step::Interact,
        Step::Wait(0.6),
        // It is of the sea now, and rises: under her belly.
        Step::SwimTo(Vec3::new(-6.0, -6.0, -2.0)),
        Step::SwimTo(stand + EYES + Vec3::new(-3.0, 1.6, 7.0)),
        Step::SwimTo(stand + EYES + Vec3::Y * 0.6),
        Step::LookAt(hole(BELLY) + Vec3::Z * 3.0),
        Step::Shot("alive"),
        Step::Goggles,
        Step::Wait(1.4),
        Step::WalkTo(stand),
        Step::LookAt(hole(BELLY)),
        // The first star let go in the air: it falls up.
        Step::Film {
            name: "falls-up",
            frames: 8,
            every: 0.35,
        },
        Step::Drop,
        Step::Wait(1.6),
        Step::Shot("rises"),
        Step::Wait(2.0),
        // Off over the clouds to the lamp post, and up to its star with one good bounce.
        Step::SprintTo(Vec3::new(0.5, 0.0, -10.2)),
        Step::Jump,
        Step::SprintTo(plan::PUFFS[2].at),
        Step::Wait(0.7),
        Step::Shot("on-a-cloud"),
        Step::SprintTo(plan::PUFFS[1].at),
        Step::Wait(1.5),
        Step::SprintTo(Vec3::new(-1.0, 0.0, 13.0)),
        // Somebody there shows what falls and what rises.
        Step::WalkTo(Vec3::new(4.7, 0.0, 18.1)),
        Step::LookAt(Vec3::new(2.6, 1.5, 15.3)),
        Step::Wait(1.0),
        Step::Shot("pebble"),
        Step::WalkTo(LAMP + Vec3::new(1.4, 0.0, 0.4)),
        Step::Wait(1.0),
        Step::LookAt(lamp),
        Step::Shot("lamp-post"),
        Step::WalkTo(plan::PUFFS[0].at + Vec3::new(1.3, 0.0, 1.2)),
        // The second bounce is the higher one: at the top of it the star is right before the eyes.
        Step::LookAt(lamp + (lamp - top) * 40.0),
        Step::Wait(3.5),
        Step::Interact,
        Step::Wait(0.4),
        Step::Shot("got-it"),
        // Of the air, it falls: up to the hole in the beach with it, by night all the way. In one leap
        // to the telescope.
        Step::Wait(1.5),
        Step::SprintTo(Vec3::new(-9.6, 0.0, 2.2)),
        Step::Wait(1.4),
        Step::WalkTo(view + Vec3::new(-0.7, 0.0, 2.6)),
        Step::LookAt(view + Vec3::new(-2.2, 2.2, 0.0)),
        Step::Shot("telescope"),
        Step::WalkTo(view + Vec3::new(-0.6, 0.0, -0.6)),
        // Two clouds, and through the hoop between them.
        Step::SprintTo(view + Vec3::new(-2.0, 0.0, -2.2)),
        Step::Jump,
        Step::SprintTo(plan::PUFFS[7].at),
        Step::SprintTo(plan::PUFFS[7].at.lerp(plan::PUFFS[8].at, 0.41)),
        Step::Shot("through-a-hoop"),
        Step::SprintTo(plan::PUFFS[8].at + Vec3::X * 0.2),
        // Up onto her tail, and higher with every bounce of her back.
        Step::Wait(0.35),
        Step::SprintTo(Vec3::new(-22.5, 0.0, -13.8)),
        Step::WalkTo(Vec3::new(-20.0, 0.0, -14.0)),
        Step::Wait(1.4),
        Step::LookAt(Vec3::new(6.0, 17.0, -13.0)),
        Step::Wait(0.9),
        Step::Shot("her-back"),
        Step::Wait(8.1),
        Step::SprintTo(beach + Vec3::new(-2.6, 0.0, 1.0)),
        Step::Wait(2.5),
        Step::WalkTo(FUNNEL + Vec3::new(-1.6, 0.0, 0.9)),
        Step::LookAt(FUNNEL + Vec3::NEG_Y * 0.4),
        Step::Shot("beach"),
        Step::LookAt(FUNNEL + Vec3::Y * 0.2),
        Step::Throw,
        Step::Wait(1.0),
        Step::Wait(3.5),
        Step::LookAt(hole(EYE) + Vec3::Y * 2.0),
        Step::Shot("second"),
    ];
    // The one that falls, from the rock of whoever has the net.
    steps.extend([
        // Down to it by the parasol, which lies on the beach.
        Step::WalkTo(beach + Vec3::new(-2.2, 0.0, -0.6)),
        Step::LookAtItem(PARASOL),
        Step::Interact,
        Step::Wait(0.5),
        Step::SprintTo(beach + Vec3::new(8.0, 0.0, 10.4)),
        Step::Wait(0.6),
        Step::LookAt(Vec3::new(110.0, 12.0, 150.0)),
        Step::Shot("parasol"),
        Step::SprintTo(rock + Vec3::new(-0.6, 0.0, -1.0)),
        Step::Drop,
        Step::WalkTo(rock + Vec3::new(-0.6, 0.0, 0.8)),
        Step::Wait(3.0),
        Step::Goggles,
        Step::Wait(1.0),
        Step::SwimTo(rock + EYES + Vec3::new(-0.6, 1.2, 0.8)),
        Step::LookAt(plan::streak(plan::NEAREST - 0.4)),
        Step::Goggles,
        Step::Wait(state::SOON + plan::NEAREST - 0.12),
        Step::Shot("falling-star"),
        Step::Goggles,
        Step::LookAt(sinks + Vec3::Y * 3.7),
        Step::Shot("slow-star"),
        Step::SwimTo(sinks + Vec3::new(-0.2, 0.0, 1.5)),
        // It goes on sinking: look ahead of it, and take it as it comes by.
        Step::LookAt(sinks),
        Step::Wait(0.8),
        Step::Interact,
        Step::Wait(0.5),
        // Up onto the diving board, and out to her eye.
        Step::SwimTo(board + EYES + Vec3::new(4.0, 2.0, 6.0)),
        Step::SwimTo(board + EYES + Vec3::new(0.0, 0.5, 2.6)),
        Step::LookAt(hole(EYE)),
        Step::Shot("her-eye"),
        Step::Goggles,
        Step::Wait(1.4),
        Step::WalkTo(board + Vec3::Z * 0.5),
        Step::LookAt(hole(EYE)),
        Step::Throw,
        Step::Wait(0.6),
        // Back to the ladder, to look along her while the light runs from her eye to her flukes.
        Step::WalkTo(board + Vec3::Z * 2.7),
        Step::LookAt(Vec3::new(-10.0, 14.5, -14.0)),
        Step::Wait(0.9),
        Step::Shot("she-wakes"),
        Step::Wait(1.5),
        Step::Goggles,
        Step::Wait(1.0),
        Step::SwimTo(Vec3::new(8.0, 9.0, 8.0)),
        Step::SwimTo(ARRIVAL + EYES + Vec3::new(0.0, 0.8, -3.0)),
        Step::Goggles,
        Step::Wait(1.2),
        Step::LookAt(Vec3::new(6.0, 17.0, 52.0)),
        Step::Shot("she-comes"),
        Step::Wait(3.0),
        Step::LookAt(Vec3::new(-44.0, 13.0, 46.0)),
        Step::Shot("over-the-lawn"),
        Step::WalkTo(ARRIVAL),
        Step::LookAt(ARRIVAL + EYES - Vec3::Z * 4.0),
        Step::Shot("puzzle-solved"),
    ]);
    steps
}

/// Along the jetty and in, once she is there.
pub fn walk(exit: &Exit) -> Vec<Step> {
    vec![
        Step::Wait(0.5),
        Step::WalkTo(Vec3::new(-1.0, 0.0, 17.6)),
        Step::LookAt(Vec3::new(-16.0, 2.0, 17.0)),
        Step::Wait(14.0),
        Step::Shot("moored"),
        Step::WalkTo(Vec3::new(-8.0, 0.0, 17.0)),
        Step::LookAt(exit.mouth + Vec3::Y * 0.4),
        Step::Shot("way-out"),
        Step::WalkTo(exit.trigger_center),
    ]
}
