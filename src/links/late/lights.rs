//! The neon of the ride (`crate::neon`): a tunnel of rings and leaning bars that the tram goes through,
//! spirals, webs and lattices as large as houses outside the windows, a few as small as birdcages that
//! drift down the car over the hats, and the hoop that each pull of the bell cord sends along it.
//!
//! The way is straight from the cloud on, so all of it hangs in the car's own directions. It is not
//! nailed to the sky: the tunnel goes with the tram, only a little slower, so that a ring passes a
//! window every other second and not three a second. The more of the view something fills, the slower
//! it turns, and what is next to each other turns opposite ways, so that nobody feels turned themself.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::line::{along, heading};
use super::rings::{Rings, wheel};
use super::sky::Now;
use super::train::Drawn;
use crate::links::meshkit::smooth;
use crate::links::tram::car::{FLOOR, HALF_WIDTH, RISE, SILL, SPRING};
use crate::neon::{Neon, Shape, Turns};

/// How deep into the dream the ride is, second by second: how much neon there is, how bright it is
/// and how quick. Terminus begins where this ends.
const DEPTH: [(f32, f32); 6] = [
    (51.0, 0.0),
    (58.0, 0.25),
    (66.0, 0.50),
    (73.0, 0.65),
    (79.0, 0.60),
    (88.0, 0.10),
];
const DEEPEST: f32 = 0.65;

/// See [`DEPTH`].
pub(super) fn depth(ride: f32) -> f32 {
    along(&DEPTH, ride)
}

/// How much of the tunnel there is.
const TUNNEL: [(f32, f32); 4] = [(60.0, 0.0), (69.0, 1.0), (78.0, 1.0), (84.0, 0.0)];
/// How many lengths of it there are, how long each is, and how fast they fall behind, metres a
/// second.
const LENGTHS: usize = 8;
const LONG: f32 = 9.0;
const FALLS_BEHIND: f32 = 1.7;
/// How far behind the passenger a length goes before it comes again at the far end.
const BEHIND: f32 = 20.0;

/// Something large outside.
struct Vision {
    shape: fn() -> Shape,
    thick: f32,
    /// Seconds for once round, about the axis that points at the car.
    turns: f32,
    /// When it comes up and has gone again.
    there: (f32, f32),
    /// Metres ahead of the car when it comes up, and how fast it falls behind.
    ahead: (f32, f32),
    /// Metres to the right of the line, and over it.
    aside: f32,
    over: f32,
    /// How far its face is turned from looking straight across at the car towards who comes, radians.
    slant: f32,
}

const VISIONS: [Vision; 7] = [
    // The first is far off, alone, and hardly awake.
    Vision {
        shape: || Shape::spiral(27.0, 4, 2.6, 16.0, 0.55),
        thick: 0.34,
        turns: 46.0,
        there: (53.5, 84.0),
        ahead: (120.0, 4.6),
        aside: -78.0,
        over: 9.0,
        slant: 0.5,
    },
    Vision {
        shape: || Shape::web(17.0, 15, 9, 0.30),
        thick: 0.16,
        turns: -52.0,
        there: (57.0, 83.0),
        ahead: (74.0, 3.6),
        aside: 36.0,
        over: 5.0,
        slant: 0.6,
    },
    Vision {
        shape: || Shape::cage(10.0, 0.05),
        thick: 0.17,
        turns: 40.0,
        there: (60.0, 85.0),
        ahead: (86.0, 4.0),
        aside: -33.0,
        over: 7.0,
        slant: 0.0,
    },
    Vision {
        shape: || Shape::lattice([4, 4, 4], 6.0, 0.62),
        thick: 0.20,
        turns: -58.0,
        there: (62.0, 85.0),
        ahead: (128.0, 5.4),
        aside: 68.0,
        over: 17.0,
        slant: 0.4,
    },
    Vision {
        shape: || Shape::web(25.0, 18, 11, 0.80),
        thick: 0.22,
        turns: 64.0,
        there: (64.0, 85.0),
        ahead: (124.0, 5.6),
        aside: -58.0,
        over: 14.0,
        slant: 0.7,
    },
    Vision {
        shape: || Shape::spiral(15.0, 3, 3.2, 10.0, 0.10),
        thick: 0.18,
        turns: -44.0,
        there: (66.0, 84.0),
        ahead: (104.0, 5.8),
        aside: 31.0,
        over: 3.0,
        slant: 0.6,
    },
    Vision {
        shape: || Shape::lattice([3, 3, 3], 5.0, 0.35),
        thick: 0.16,
        turns: 50.0,
        there: (69.0, 86.0),
        ahead: (92.0, 5.2),
        aside: -30.0,
        over: 2.0,
        slant: 0.2,
    },
];

/// The small ones: shape, seconds for once round, when they set out down the train and how many
/// metres ahead of the passenger, and how far to the side of its middle: the passenger sits to the
/// right, and the pull of the bell cord hangs there.
type Small = (fn() -> Shape, f32, (f32, f32), f32);
const SMALL: [Small; 4] = [
    (|| Shape::cage(0.25, 0.10), 24.0, (56.0, 3.5), -0.14),
    (|| Shape::web(0.30, 12, 7, 0.75), -26.0, (62.5, 4.4), -0.18),
    (
        || Shape::spiral(0.27, 3, 2.2, 0.16, 0.45),
        22.0,
        (67.5, 6.5),
        -0.14,
    ),
    (
        || Shape::lattice([2, 2, 2], 0.17, 0.95),
        -28.0,
        (71.0, 8.5),
        -0.12,
    ),
];
/// How fast they come, metres a second, how high, and how thick their tubes are.
const COMES: f32 = 0.62;
const HIGH: f32 = 2.36;
const THIN: f32 = 0.0065;

/// All of it.
pub(super) struct Lights {
    neon: Neon,
    tunnel: Vec<NodeId>,
    visions: Vec<NodeId>,
    small: Vec<NodeId>,
    /// The hoops of the bell cord: three, each once ahead and once behind.
    hoops: Vec<[NodeId; 2]>,
    /// What falls into the car from the tunnel, by the numbers of the lights: left and right.
    glow: [usize; 2],
}

/// The hoop of the bell cord: over the ceiling from sill to sill, and under the seats and across the
/// floor, as the car is inside.
fn hoop(hue: f32) -> Shape {
    let mut round = Vec::new();
    const STEPS: u32 = 28;
    let wide = HALF_WIDTH - 0.05;
    for k in 0..=STEPS {
        let a = PI * k as f32 / STEPS as f32;
        round.push(Vec3::new(
            -wide * a.cos(),
            SPRING + (RISE - 0.06) * a.sin(),
            0.0,
        ));
    }
    let seat = FLOOR + 0.475;
    let edge = HALF_WIDTH - 0.40;
    for (x, y) in [
        (wide, SILL),
        (wide, seat),
        (edge, seat),
        (edge, FLOOR + 0.03),
        (-edge, FLOOR + 0.03),
        (-edge, seat),
        (-wide, seat),
        (-wide, SILL),
        (-wide, SPRING),
    ] {
        round.push(Vec3::new(x, y, 0.0));
    }
    let mut shape = Shape::default();
    shape.tube(&round, hue, hue + 0.12);
    shape
}

impl Lights {
    /// Hangs all of it, dark, along the way on which the car goes to `way`. The car's body is
    /// `body`.
    pub(super) fn new(scene: &mut Scene, body: NodeId, way: Vec3) -> Self {
        let mut neon = Neon::default();
        let ahead = Quat::from_rotation_arc(Vec3::NEG_Z, way);
        let none = Transform::default().with_visible(false);
        let spins = |seconds: f32| Turns {
            round: Vec3::Z,
            seconds,
        };
        let tunnel = (0..LENGTHS)
            .map(|k| {
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let sides = [8, 12, 6, 10][k % 4];
                let shape = Shape::tunnel(
                    6.9 + 0.5 * side,
                    LONG - 1.2,
                    3,
                    sides,
                    0.5 * side,
                    0.21 * k as f32,
                );
                let seconds = side * (66.0 + 7.0 * (k % 3) as f32);
                neon.hang(
                    scene,
                    &shape,
                    0.055,
                    none.with_rotation(ahead),
                    spins(seconds),
                )
            })
            .collect();
        let visions = (VISIONS.iter())
            .map(|vision| {
                let side = -vision.aside.signum();
                let face = Quat::from_rotation_y(side * (FRAC_PI_2 - vision.slant * 0.6));
                let place = none.with_rotation(ahead * face);
                neon.hang(
                    scene,
                    &(vision.shape)(),
                    vision.thick,
                    place,
                    spins(vision.turns),
                )
            })
            .collect();
        let small = (SMALL.iter())
            .map(|(shape, seconds, _, _)| {
                let turns = Turns {
                    round: Vec3::new(0.3, 1.0, 0.45),
                    seconds: *seconds,
                };
                let node = neon.hang(scene, &shape(), THIN, none, turns);
                scene.graph_mut().set_parent(node, Some(body));
                node
            })
            .collect();
        let hoops = (0..3)
            .map(|k| {
                // The neon's own numbers for the colours of [`Rings`].
                let shape = hoop([0.36, 0.08, 0.78][k]);
                std::array::from_fn(|_| {
                    let still = Turns {
                        round: Vec3::Y,
                        seconds: f32::MAX,
                    };
                    let node = neon.hang(scene, &shape, 0.022, none, still);
                    scene.graph_mut().set_parent(node, Some(body));
                    node
                })
            })
            .collect();
        let glow = std::array::from_fn(|_| {
            scene.add_point_light(PointLight::new(Vec3::ZERO, 0xffffff, 0.0, 7.5))
        });
        let all = Self {
            neon,
            tunnel,
            visions,
            small,
            hoops,
            glow,
        };
        for node in all.nodes().collect::<Vec<_>>() {
            // Light and nothing else: a tube that is still dim is not a black wire before the dusk.
            if let Some(tubes) = scene.lines_mut(node) {
                tubes.blend_mode = BlendMode::Additive;
                tubes.depth_write = false;
            }
        }
        all
    }

    fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        (self.tunnel.iter().chain(&self.visions).chain(&self.small))
            .chain(self.hoops.iter().flatten())
            .copied()
    }

    /// The light of the neon outside at the car, left and right, linear.
    pub(super) fn thrown(ride: f32, time: f32) -> [Vec3; 2] {
        let much =
            0.35 * depth(ride) / DEEPEST * smooth(51.0, 60.0, ride) + 0.65 * along(&TUNNEL, ride);
        // Once round the colours in forty seconds.
        [0.0, 0.42].map(|off| wheel(time / 40.0 + off) * (much * smooth(89.0, 85.0, ride)))
    }

    /// Moves it on to where the car is `now`.
    pub(super) fn show(
        &mut self,
        scene: &mut Scene,
        now: &Now,
        body: Mat4,
        drawn: &Drawn,
        rings: &Rings,
    ) {
        let ride = now.ride;
        self.neon.run(scene, now.time, depth(ride) / DEEPEST);
        let right = now.way.cross(Vec3::Y);
        let place = |scene: &mut Scene, node: NodeId, at: Vec3, much: f32| {
            if let Some(transform) = scene.transform_mut(node) {
                transform.position = at;
                transform.visible = much > 0.002;
            }
            if let Some(tubes) = scene.lines_mut(node) {
                tubes.emissive *= much;
            }
        };
        let tunnel = along(&TUNNEL, ride);
        let whole = LENGTHS as f32 * LONG;
        for (k, node) in self.tunnel.iter().enumerate() {
            let ahead = (k as f32 * LONG - FALLS_BEHIND * ride).rem_euclid(whole) - BEHIND;
            // It comes out of the dark at the far end, and into being from there towards the car.
            let ends = smooth(-BEHIND, -BEHIND + 7.0, ahead)
                * smooth(whole - BEHIND, whole - BEHIND - 16.0, ahead);
            let mine = smooth(0.0, 0.5, tunnel * 1.5 - (whole - BEHIND - ahead) / whole);
            let at = now.at + now.way * ahead + Vec3::Y * 1.7;
            place(scene, *node, at, ends * mine);
        }
        for (vision, node) in VISIONS.iter().zip(&self.visions) {
            let (from, to) = vision.there;
            let much = smooth(from, from + 5.0, ride) * smooth(to, to - 5.0, ride);
            let (first, falls) = vision.ahead;
            let ahead = first - falls * (ride - from);
            let at = now.at + now.way * ahead + right * vision.aside + Vec3::Y * vision.over;
            place(scene, *node, at, much);
        }
        for (k, ((_, _, (from, first), aside), node)) in SMALL.iter().zip(&self.small).enumerate() {
            let ahead = first - COMES * (ride - from);
            let much = smooth(-3.7, -2.4, ahead)
                * smooth(*first, first - 1.6, ahead)
                * smooth(86.0, 82.0, ride);
            let (at, turn, there) = drawn.along(ahead);
            let bobs = 0.05 * (now.time * 0.7 + k as f32 * 2.0).sin();
            let at = at + turn * Vec3::new(*aside, HIGH + bobs, 0.0);
            place(scene, *node, at, much * there);
        }
        for (k, pair) in self.hoops.iter().enumerate() {
            // Each ring has the hoop of its own colour.
            let (far, much) = rings.hoop(k);
            for (node, sign) in pair.iter().zip([1.0_f32, -1.0]) {
                let (at, turn, there) = drawn.along(far * sign);
                let much = much * there;
                if let Some(transform) = scene.transform_mut(*node) {
                    transform.position = at;
                    transform.rotation = Quat::from_rotation_y(heading(turn));
                    transform.visible = much > 0.002;
                }
                if let Some(tubes) = scene.lines_mut(*node) {
                    tubes.emissive = 1.9 * much;
                }
            }
        }
        for (k, light) in Self::thrown(ride, now.time).into_iter().enumerate() {
            let side = if k == 0 { -1.0 } else { 1.0 };
            if let Some(lamp) = scene.point_lights_mut().get_mut(self.glow[k]) {
                lamp.position = body.transform_point3(Vec3::new(side * 2.5, 2.1, -2.0));
                lamp.color = light.to_array();
                lamp.intensity = 5.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ring of the tunnel passes a window no more than once in two seconds, and what fills the view
    /// takes the better part of a minute to go round.
    #[test]
    fn nothing_large_hurries() {
        let apart = (LONG - 1.2) / 2.0;
        assert!(apart / FALLS_BEHIND > 2.0);
        for vision in &VISIONS {
            assert!(vision.turns.abs() >= 40.0);
            let (first, falls) = vision.ahead;
            assert!(vision.aside.abs() / falls > 5.0, "it rushes by");
            assert!(first > 60.0, "it comes up beside the car");
        }
        assert!(depth(40.0) == 0.0 && (depth(200.0) - 0.1).abs() < 1e-6);
    }

    /// None of the small ones comes nearer to the eye than half a metre.
    #[test]
    fn the_small_ones_pass_over_the_heads() {
        let eye = Vec3::new(crate::links::tram::SEAT, 1.76, 0.0);
        for (_, _, _, aside) in SMALL {
            let nearest = Vec3::new(aside, HIGH - 0.05, 0.0).distance(eye) - 0.3;
            assert!(nearest > 0.5, "{nearest}");
        }
    }
}
