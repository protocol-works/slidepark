//! Who makes the wave: two stagehands on a deck beside it, in bowlers and waistcoats' worth of
//! nobody, at the cranks of a wooden roller that the silk is roped to. Today they are gone, and it
//! has not noticed: the cranks go round by themselves.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::line::Line;
use crate::film::Filmed;
use crate::interact::kit::Parts;
use crate::interact::things::Stuff;
use crate::zone::{BuildCtx, yaw_towards};
use crate::zones::guests::{Act, Bearing, Dress, Figure, Hat, Manner};

/// Where the two of them stand along the straight, how far to the left, and how high their deck is.
const PLACES: [f32; 2] = [49.6, 55.0];
const LEFT: f32 = -4.55;
const DECK: f32 = -1.35;
/// The shaft: how far to the left it lies and how high over the deck; and the throw of its cranks.
const SHAFT: (f32, f32) = (-4.08, 1.12);
const THROW: f32 = 0.17;
/// Seconds for one turn: nobody hurries a wave.
const TURN: f32 = 2.6;

struct Hand {
    figure: Figure,
    manner: Manner,
    x: f32,
}

/// The two of them and their machine.
pub(super) struct Crew {
    hands: Vec<Hand>,
    /// What turns, and those who turn it.
    roller: NodeId,
    nodes: Vec<NodeId>,
    lamp: usize,
    line: Line,
    then: f32,
}

impl Crew {
    pub(super) fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>, line: &Line) -> Self {
        let stuff = Stuff::new(ctx, scene);
        let place = line.place();
        let (deck, iron, roller, rope) = machine();
        for (parts, look, name) in [
            (deck, stuff.timber(0x8d6c48), "outside-deck"),
            (iron, stuff.metal(0x57524b, 0.45), "outside-winch"),
            (rope, stuff.matt(0xb39d74), "outside-ropes"),
        ] {
            line.stand(scene, parts.mesh(), look, name);
        }
        let roller = line.stand(
            scene,
            roller.mesh(),
            stuff.timber(0xa58256),
            "outside-roller",
        );
        let (mut hands, mut nodes) = (Vec::new(), Vec::new());
        for (i, x) in PLACES.into_iter().enumerate() {
            let feet = place.transform_point3(Vec3::new(x, DECK, LEFT));
            let yaw = yaw_towards(feet, feet + line.right.with_y(0.0));
            let dress = Dress {
                hat: [Hat::Bowler, Hat::Trilby][i],
                coat: [0xd2c7b0, 0xb7bdc2][i],
                felt: [0x6d6257, 0xb49f7c][i],
            };
            let manner = Manner::new(feet, yaw, Bearing::Standing);
            let figure = Figure::new(scene, &stuff, dress, &manner);
            nodes.extend(figure.nodes());
            hands.push(Hand { figure, manner, x });
        }
        let lamp = scene.point_lights().len();
        let at = place.transform_point3(Vec3::new(50.6, DECK + 2.0, -2.9));
        scene.add_point_light(PointLight::new(at, 0xffdca8, 0.0, 8.0));
        Self {
            hands,
            roller,
            nodes,
            lamp,
            line: line.clone(),
            then: 0.0,
        }
    }

    /// They are there while the film is grey, and crank; what they crank goes on without them.
    pub(super) fn step(&mut self, scene: &mut Scene, time: f32) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        let on = scene.in_film();
        for node in &self.nodes {
            scene.set_visible(*node, on);
        }
        if let Some(lamp) = scene.point_lights_mut().get_mut(self.lamp) {
            lamp.intensity = if on { 10.0 } else { 6.0 };
        }
        let turn = time / TURN * TAU;
        let place = self.line.transform(shaft(0.0));
        if let Some(transform) = scene.transform_mut(self.roller) {
            transform.position = place.position;
            transform.rotation = place.rotation * Quat::from_rotation_x(turn);
        }
        if !on {
            return;
        }
        for (i, hand) in self.hands.iter_mut().enumerate() {
            let handle = shaft(hand.x - 0.185) + crank(turn, i);
            hand.manner
                .act(Act::Point(self.line.place().transform_point3(handle)));
            hand.manner.bow(0.07 + 0.05 * (turn + i as f32 * 2.0).sin());
            hand.manner.step(dt);
            hand.figure.pose(scene, &hand.manner.posture());
        }
    }
}

/// A point of the shaft.
fn shaft(x: f32) -> Vec3 {
    Vec3::new(x, DECK + SHAFT.1, SHAFT.0)
}

/// Where the handle of crank `i` is from the shaft, once it has turned that far.
fn crank(turn: f32, i: usize) -> Vec3 {
    Quat::from_rotation_x(turn + i as f32 * 1.7) * Vec3::Y * THROW
}

/// The deck; the bearings; what turns, laid out about the shaft; the ropes.
fn machine() -> (Parts, Parts, Parts, Parts) {
    let up = Quat::IDENTITY;
    let v = Vec3::new;
    let (from, to) = (PLACES[0] - 1.0, PLACES[1] + 0.9);
    let middle = (from + to) * 0.5;
    let mut deck = Parts::new();
    for i in 0..5_u8 {
        let z = LEFT - 0.42 + 0.26 * f32::from(i);
        deck.block(
            v(to - from, 0.045, 0.245),
            0.006,
            v(middle, DECK - 0.022, z),
            up,
        );
    }
    for i in 0..7_u8 {
        let x = from + 0.1 + (to - from - 0.2) * f32::from(i) / 6.0;
        for z in [LEFT - 0.45, LEFT + 0.65] {
            deck.block(v(0.09, 1.3, 0.09), 0.006, v(x, DECK - 0.69, z), up);
        }
    }
    for x in [PLACES[0] + 0.32, PLACES[1] - 0.62] {
        for lean in [-0.16_f32, 0.16] {
            deck.block(
                v(0.09, SHAFT.1 + 0.04, 0.07),
                0.006,
                v(x, DECK + SHAFT.1 * 0.5, SHAFT.0 + lean),
                Quat::from_rotation_x(-lean * 1.8),
            );
        }
    }
    let mut iron = Parts::new();
    for x in [PLACES[0] + 0.32, PLACES[1] - 0.62] {
        iron.ring(shaft(x), Vec3::X, 0.07, 0.018);
        // Pillow-block bearing cap and tie bolts on the A-frame.
        iron.block(
            v(0.06, 0.05, 0.24),
            0.005,
            shaft(x) - v(0.0, 0.07, 0.0),
            up,
        );
        for dz in [-0.085_f32, 0.085] {
            iron.egg(v(0.016, 0.014, 0.016), shaft(x) + v(0.0, -0.04, dz), up);
        }
    }
    let mut roller = Parts::new();
    let (a, b) = (PLACES[0] - 0.02, PLACES[1] - 0.38);
    roller.rod(v(a, 0.0, 0.0), v(b, 0.0, 0.0), 0.035, 14);
    roller.rod(
        v(PLACES[0] + 0.6, 0.0, 0.0),
        v(PLACES[1] - 0.9, 0.0, 0.0),
        0.115,
        20,
    );
    // Wooden end-flange cheeks and ratchet spokes on the drum.
    for x in [PLACES[0] + 0.62, PLACES[1] - 0.92] {
        roller.ring(v(x, 0.0, 0.0), Vec3::X, 0.165, 0.022);
        for k in 0..4_u8 {
            let ang = f32::from(k) * std::f32::consts::FRAC_PI_4;
            let dir = v(0.0, ang.sin(), ang.cos()) * 0.16;
            roller.rod(v(x, 0.0, 0.0) - dir, v(x, 0.0, 0.0) + dir, 0.015, 6);
        }
    }
    for (i, x) in PLACES.into_iter().enumerate() {
        let handle = crank(0.0, i);
        let inner = if i == 0 { a } else { b };
        let at = v(x - 0.10 + 0.0 * inner, 0.0, 0.0);
        roller.rod(at, at + handle, 0.022, 10);
        roller.rod(
            at + handle + v(0.02, 0.0, 0.0),
            at + handle - v(0.17, 0.0, 0.0),
            0.020,
            12,
        );
        roller.rod(v(inner, 0.0, 0.0), at, 0.03, 12);
    }
    // Ropes off the roller to the hem of the silk.
    let mut rope = Parts::new();
    for i in 0..7_u8 {
        let x = PLACES[0] + 0.9 + 0.56 * f32::from(i);
        let coil = shaft(x) + v(0.0, 0.0, 0.0);
        for k in 0..3_u8 {
            rope.ring(
                coil + v(0.03 * f32::from(k), 0.0, 0.0),
                Vec3::X,
                0.128,
                0.013,
            );
        }
        let start = coil + v(0.0, 0.10, 0.09);
        let hem = v(x + 0.15, -0.82, -2.95);
        let sag: Vec<Vec3> = (0..9)
            .map(|k| {
                let t = k as f32 / 8.0;
                start.lerp(hem, t) - Vec3::Y * 0.22 * (4.0 * t * (1.0 - t))
            })
            .collect();
        rope.bent(&sag, 0.011, 6);
    }
    (deck, iron, roller, rope)
}
