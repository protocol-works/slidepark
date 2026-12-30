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

/// What one sees on arriving, as it is by now.
const fn from_the_arrival(name: &'static str) -> Step {
    Step::ShotFrom {
        name,
        eye: Vec3::new(ARRIVAL.x, EYES.y, ARRIVAL.z),
        target: Vec3::new(2.0, 13.0, -14.0),
    }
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
    let board = plan::BOARD;
    let mut steps = vec![
        Step::Wait(0.6),
        Step::LookAt(Vec3::new(2.0, 13.0, -14.0)),
        Step::Shot("arrival"),
        // She loses her stars, one after the other.
        Step::Film {
            name: "stars-leave",
            frames: 16,
            every: 1.4,
        },
        Step::Wait(12.0),
        Step::Shot("one-on-the-lamp"),
        Step::Wait(plan::LEFT - 10.0),
        Step::Shot("three-places"),
        // Over the edge of the lawn, where the first of them went through the cloud.
        Step::ShotFrom {
            name: "light-below",
            eye: Vec3::new(-4.6, EYES.y, 11.4),
            target: PEDALO.with_y(plan::CLOUD),
        },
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
        // Held out to her in the sea: the leaves part a little, but it does not go in.
        Step::SwimTo(hole(BELLY) + Vec3::new(0.0, -2.6, 1.1)),
        Step::LookAt(hole(BELLY)),
        Step::Wait(1.6),
        Step::Shot("shut"),
        Step::SwimTo(stand + EYES + Vec3::Y * 0.6),
        // By night it bears them, between the balloons and her.
        Step::Goggles,
        Step::Wait(1.4),
        Step::LookAt(hole(BELLY)),
        Step::Shot("open"),
        // The first star let go: it goes home by itself.
        Step::Film {
            name: "falls-up",
            frames: 8,
            every: 0.35,
        },
        Step::Drop,
        Step::Wait(1.6),
        Step::Shot("rises"),
        Step::Wait(3.0),
        from_the_arrival("one-star"),
        // Off over the clouds to the lawn.
        Step::SprintTo(Vec3::new(0.5, 0.0, -10.2)),
        Step::Jump,
        Step::SprintTo(plan::PUFFS[2].at),
        Step::Wait(0.7),
        Step::Shot("on-a-cloud"),
        Step::SprintTo(plan::PUFFS[1].at),
        Step::Wait(1.5),
        Step::SprintTo(Vec3::new(-1.0, 0.0, 13.0)),
        // Somebody there points up at the next.
        Step::WalkTo(Vec3::new(3.7, 0.0, 17.2)),
        Step::LookAt(Vec3::new(2.6, 1.5, 15.3)),
        Step::Wait(1.0),
        Step::ShotFrom {
            name: "pebble",
            eye: Vec3::new(4.4, 1.5, 18.6),
            target: Vec3::new(-0.6, 3.2, 14.6),
        },
        // The one that falls, from the rock of whoever has the net.
        Step::SprintTo(Vec3::new(6.0, 0.0, 17.3)),
        Step::Jump,
        Step::SprintTo(plan::PUFFS[5].at),
        Step::SprintTo(rock + Vec3::new(-0.6, 0.0, 0.2)),
        Step::Wait(1.2),
        Step::WalkTo(rock + Vec3::new(-0.6, 0.0, 0.8)),
        Step::Goggles,
        Step::Wait(1.0),
        Step::SwimTo(rock + EYES + Vec3::new(-0.6, 1.2, 0.8)),
        Step::LookAt(plan::CAUGHT - Vec3::Y * 0.4),
        Step::Shot("by-the-net"),
        // By night it lies in the net, and slips through it.
        Step::Goggles,
        Step::Wait(1.2),
        Step::LookAt(plan::CAUGHT),
        Step::Shot("in-the-net"),
        Step::ShotFrom {
            name: "the-catch",
            eye: rock + Vec3::new(1.2, 2.0, -4.6),
            target: rock + Vec3::new(-1.7, 1.6, -1.6),
        },
        Step::Wait(plan::GLOWS + plan::SLIPS + state::SOON + 1.3),
        Step::Shot("falling-star"),
        Step::Wait(1.4),
        Step::Goggles,
        Step::Wait(0.6),
        // It sinks more slowly the nearer they come.
        Step::SwimTo(plan::CAUGHT + Vec3::new(0.9, -0.9, 1.6)),
        Step::LookAt(plan::CAUGHT - Vec3::Y * 1.0),
        Step::Shot("slow-star"),
        Step::Interact,
        Step::Wait(0.5),
        // Up onto the diving board, and out to her eye.
        Step::SwimTo(board + EYES + Vec3::new(4.0, 2.0, 6.0)),
        Step::SwimTo(board + EYES + Vec3::new(0.0, 0.5, 2.6)),
        Step::LookAt(hole(EYE)),
        Step::Shot("her-eye"),
        Step::Goggles,
        Step::Wait(1.4),
        Step::LookAt(hole(EYE)),
        Step::Throw,
        Step::Wait(4.5),
        Step::LookAt(Vec3::new(-4.0, 13.0, -14.0)),
        Step::Shot("second"),
        from_the_arrival("two-stars"),
        // Down the ladder and back over the cloud to the lamp post, and up to its star with one good
        // bounce.
        Step::WalkTo(board + Vec3::new(0.0, 0.0, 10.4)),
        Step::Wait(0.8),
        Step::SprintTo(Vec3::new(9.6, 0.0, 8.0)),
        Step::SprintTo(plan::PUFFS[3].at),
        Step::Wait(0.6),
        Step::SprintTo(Vec3::new(1.5, 0.0, 15.5)),
        Step::Wait(0.8),
        Step::WalkTo(LAMP + Vec3::new(1.4, 0.0, 0.4)),
        Step::Wait(1.0),
        Step::LookAt(lamp),
        Step::Shot("lamp-post"),
        Step::WalkTo(plan::PUFFS[0].at + Vec3::new(0.9, 0.0, 0.7)),
        // The second bounce is the higher one: at the top of it the star is right before the eyes.
        Step::LookAt(lamp + (lamp - top) * 40.0),
        Step::Wait(3.0),
        Step::Interact,
        Step::Wait(0.4),
        Step::Shot("got-it"),
        // Taken by night it is heavy, and bears nobody: up to the hole in the beach with it. In one leap to
        // the telescope.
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
        // Into the sea with it, and out again: then it goes home.
        Step::Goggles,
        Step::Wait(0.8),
        Step::Goggles,
        Step::Wait(1.0),
        Step::LookAt(FUNNEL + Vec3::Y * 0.2),
        Step::Drop,
        // With the parasol after it, down onto her back before she sets out.
        Step::WalkTo(beach + Vec3::new(-2.2, 0.0, -0.6)),
        Step::LookAtItem(PARASOL),
        Step::Interact,
        Step::Wait(0.3),
        Step::SprintTo(beach + Vec3::new(5.8, 0.0, -0.6)),
        Step::LookAt(Vec3::new(60.0, 12.0, -13.0)),
        Step::Shot("parasol"),
        Step::Drop,
        Step::Wait(2.4),
        Step::ShotFrom {
            name: "she-wakes",
            eye: board + EYES + Vec3::Z * 2.7,
            target: Vec3::new(-10.0, 14.5, -14.0),
        },
    ];
    steps.extend(ride());
    steps
}

/// Round the hill on her back, and down onto the lawn.
fn ride() -> Vec<Step> {
    // She is under way: what is near goes by faster than one can keep one's eyes on it, so they look
    // the way of it, as far as the horizon.
    let way = |from: Vec3, to: Vec3| Step::LookAt(from + (to - from).normalize() * 900.0);
    vec![
        // Off, over the edge of the park.
        way(Vec3::new(4.0, 23.0, -14.0), Vec3::new(60.0, 22.0, -8.0)),
        Step::Wait(3.0),
        Step::Shot("on-her-back"),
        Step::Wait(4.0),
        way(Vec3::new(46.0, 24.0, 24.0), Vec3::new(0.0, 4.0, 4.0)),
        Step::Wait(1.5),
        Step::Shot("over-the-park"),
        Step::Wait(3.5),
        way(Vec3::new(2.0, 18.0, 44.0), Vec3::new(-3.0, 0.0, 16.0)),
        Step::ShotFrom {
            name: "she-comes",
            eye: ARRIVAL + EYES + Vec3::new(-1.0, 0.0, -5.5),
            target: Vec3::new(10.0, 11.0, 44.0),
        },
        Step::Shot("past-the-lawn"),
        way(Vec3::new(-6.0, 17.0, 44.0), Vec3::new(-28.0, 17.0, 44.0)),
        Step::Shot("into-the-wheel"),
        Step::Wait(1.5),
        Step::ShotFrom {
            name: "over-the-lawn",
            eye: ARRIVAL + EYES + Vec3::new(2.5, 0.0, -6.0),
            target: Vec3::new(-9.0, 12.5, 44.0),
        },
        // The park over the park, in her light.
        Step::ShotFrom {
            name: "the-valley",
            eye: ARRIVAL + EYES,
            target: Vec3::new(-6.0, 60.0, -10.0),
        },
        // Before she breathes out.
        Step::Wait(10.5),
        Step::LookAt(Vec3::new(-2.6, 1.0, 19.0)),
        Step::Wait(1.6),
        Step::Shot("she-lies-to"),
        Step::Wait(9.0),
        Step::WalkTo(ARRIVAL),
        Step::LookAt(ARRIVAL + EYES - Vec3::Z * 4.0),
        Step::Shot("puzzle-solved"),
    ]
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
