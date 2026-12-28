//! The lights of the bandstand, round its shell and along its front: they beat time.

use std::f32::consts::PI;

use relic::prelude::*;

use super::kit::{Kind, Set, Skin, When, room};
use super::plan::{BACK, Cell, FRONT};
use super::state::Hotel;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::things;

/// Flutes of the shell, each with a lamp at its tip.
const FLUTES: u8 = 11;

/// Where the lamps are, in the space of the room; every other one belongs together.
fn lamps() -> impl Iterator<Item = Vec3> {
    let wall = BACK - FRONT + 0.05;
    let shell = (0..FLUTES).map(move |k| {
        let turn = PI * (1.0 - (f32::from(k) + 0.5) / f32::from(FLUTES));
        Vec3::new(turn.cos() * 2.1, 0.32 + turn.sin() * 2.2, wall + 0.68)
    });
    let front = (0..8_u8).map(|k| {
        let side = if k < 4 { -1.0 } else { 1.0 };
        Vec3::new(side * (1.22 + 0.27 * f32::from(k % 4)), 0.075, -0.09)
    });
    shell.chain(front)
}

/// What they sit in.
pub fn sockets(set: &mut Set) {
    let mut place = set.at(room(Cell::Band), Kind::Prop, When::Both);
    place.of(Skin::Brass, |p| {
        for at in lamps() {
            let foot = if at.y < 0.2 { Vec3::NEG_Y } else { Vec3::NEG_Z };
            p.cone(at + foot * 0.075, at + foot * 0.03, 0.042, 0.03, 12);
        }
        for side in [-1.0_f32, 1.0] {
            p.cuboid(
                Vec3::new(1.0, 0.014, 0.1),
                Vec3::new(side * 1.63, 0.007, -0.09),
                Quat::IDENTITY,
            );
        }
    });
    place.of(Skin::Enamel, |p| {
        for at in lamps() {
            p.egg(Vec3::splat(0.036), at, Quat::IDENTITY);
        }
    });
}

/// The two halves of them as they burn.
pub fn build(scene: &mut Scene) -> [NodeId; 2] {
    let lit = StandardMaterial::new([1.0, 0.88, 0.62], 0.0, 0.6)
        .with_emissive(1.7)
        .with_rim(0.0);
    [0_usize, 1].map(|half| {
        let mut bulbs = Parts::new();
        for at in lamps().skip(half).step_by(2) {
            bulbs.egg(Vec3::splat(0.052), at, Quat::IDENTITY);
        }
        let pose = Pose3::new(Cell::Band.foot(), Cell::Band.turn());
        let node = bulbs.spawn(scene, lit, "band-lamps", pose);
        things::unshadowed(scene, node);
        node
    })
}

/// How bright the bandstand is beside its own lamp: as bright as the beat.
pub fn glow(hotel: &Hotel) -> f32 {
    hotel.beat().map_or(0.0, |(beat, life)| {
        let first = if (beat as u32).is_multiple_of(3) {
            1.0
        } else {
            0.55
        };
        life * first * (-beat.fract() * 2.2).exp()
    })
}

/// One: all of them. Two, three: the one half and the other. Towards the end they stay dark longer.
pub fn draw(scene: &mut Scene, nodes: [NodeId; 2], hotel: &Hotel) {
    let on = hotel.beat().map_or([false; 2], |(beat, life)| {
        let there = beat.fract() < 0.3 + 0.5 * life;
        match beat as u32 % 3 {
            0 => [there; 2],
            1 => [there, false],
            _ => [false, there],
        }
    });
    for (node, on) in nodes.into_iter().zip(on) {
        scene.set_visible(node, on);
    }
}
