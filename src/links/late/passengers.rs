//! Who rides along, and the ball they bat about.
//!
//! They look at what there is to be seen, wave the tram on at the stop nobody gets off at, and lift a
//! hand as a ring of the bell cord goes by them. In every length of the saloon ahead the same people
//! sit in the same places and do the same, one after the other, and so does whoever has your seat.

use relic::prelude::*;

use super::line::{along, heading};
use super::rings::Rings;
use super::train::{Drawn, LENGTHS};
use super::water::Water;
use crate::interact::spec::Pose3;
use crate::interact::things::{Stuff, beach_ball};
use crate::links::meshkit::smooth;
use crate::links::tram::car::FLOOR;
use crate::zones::guests::{Act, Bearing, Crowd, Detail, Dress, Hat, Manner, Style};

/// What somebody came in.
type Worn = (Dress, Style);

/// The clothes of everybody aboard, by their place in [`SEATS`]; the last two are the conductor and
/// whoever sits in the passenger's own seat further on.
///
/// This is the one place to change them: whoever has other clothes for them changes this.
fn worn() -> [Worn; SEATS.len() + 2] {
    let of = |hat, coat, felt, style| (Dress { hat, coat, felt }, style);
    [
        of(Hat::Boater, 0xb5563f, 0xd9c38f, Style::Coat),
        of(Hat::Cloche, 0x3f7f86, 0xc9654c, Style::Gown),
        of(Hat::Trilby, 0x8a7a4a, 0x4d4332, Style::Long),
        of(Hat::Bowler, 0x4b5a7d, 0x2d2a2c, Style::Short),
        of(Hat::Boater, 0xc78a3c, 0xe0cd9c, Style::Coat),
        of(Hat::Cloche, 0x9a4f6e, 0x6b3550, Style::Gown),
        of(Hat::Trilby, 0x5d7a55, 0x54503c, Style::Coat),
        of(Hat::Bowler, 0x7a4a38, 0x332a28, Style::Long),
        of(Hat::Bowler, 0x26304a, 0x1d2233, Style::Coat),
        of(Hat::Trilby, 0xa9553a, 0x5a4636, Style::Coat),
    ]
}

/// Where they sit: to which side, and how far behind the passenger. Nobody sits between the
/// passenger and the window across the aisle.
const SEATS: [(f32, f32); 8] = [
    (-1.0, -3.25),
    (-1.0, -2.45),
    (1.0, -2.95),
    (1.0, -2.05),
    (-1.0, -1.62),
    (-1.0, 1.75),
    (-1.0, 2.75),
    (1.0, 1.55),
];
/// How far from the middle of the car they have their backs.
const SIDE: f32 = 0.83;

/// How many of them there are in a length ahead: all but those one cannot see for the arches, and
/// the one in your seat.
const AHEAD: usize = SEATS.len() + 1;

/// Seconds between a length doing something and the next doing the same.
const LATER: f32 = 0.55;

/// Where the ball is touched, and when: by a hand, or by the water if it is low. In the car's
/// coordinates.
const BALL: [(f32, Vec3); 11] = [
    (50.5, Vec3::new(0.06, 0.0, -5.0)),
    (53.6, Vec3::new(-0.10, 0.0, -3.4)),
    (55.2, Vec3::new(-0.34, 1.50, -2.55)),
    (57.4, Vec3::new(0.36, 1.52, -2.05)),
    (59.7, Vec3::new(-0.36, 1.50, -1.55)),
    (62.2, Vec3::new(0.22, 0.0, -0.95)),
    (64.4, Vec3::new(-0.40, 1.42, 0.35)),
    (66.8, Vec3::new(-0.34, 1.50, 1.85)),
    (69.0, Vec3::new(0.36, 1.50, 1.75)),
    (71.4, Vec3::new(0.0, 0.0, 2.9)),
    (74.5, Vec3::new(0.05, 0.0, 4.7)),
];
/// Half the thickness of the ball, and how much of it is under water.
const ROUND: f32 = 0.2;
const SINKS: f32 = 0.05;

/// Where the ball is after `ride` seconds, if it is aboard, and where and how long ago it last
/// touched the water.
pub(super) fn ball(ride: f32) -> (Option<Vec3>, (Vec2, f32)) {
    let low = FLOOR + Water::stands(ride).max(0.0) + ROUND - SINKS;
    let place = |at: Vec3| if at.y <= 0.0 { at.with_y(low) } else { at };
    let wet = (BALL.iter())
        .filter(|(at, place)| *at <= ride && place.y <= 0.0)
        .next_back()
        .map_or((Vec2::ZERO, 99.0), |(at, place)| {
            (Vec2::new(place.x, place.z), ride - at)
        });
    let flies = BALL.windows(2).find_map(|pair| {
        let ((a, from), (b, to)) = (pair[0], pair[1]);
        (a..b).contains(&ride).then(|| {
            let k = (ride - a) / (b - a);
            // On the water it drifts; in the air it takes its time, as things do in a dream.
            let high = match (from.y <= 0.0, to.y <= 0.0) {
                (true, true) => 0.0,
                _ => 0.42,
            };
            place(from).lerp(place(to), k) + Vec3::Y * (4.0 * high * k * (1.0 - k))
        })
    });
    (flies, wet)
}

/// Everybody aboard.
pub(super) struct Passengers {
    here: Crowd,
    ahead: Crowd,
    /// Those in the seats and the conductor, and those in each length ahead.
    manners: [Manner; SEATS.len() + 1],
    others: [[Manner; AHEAD]; LENGTHS],
    ball: Vec<NodeId>,
    then: f32,
}

/// Somebody in seat `k`, in the coordinates of the length they are in.
fn seated(k: usize) -> (Vec3, f32) {
    let (side, z) = SEATS.get(k).copied().unwrap_or((1.0, 0.0));
    let yaw = side * std::f32::consts::FRAC_PI_2;
    (Vec3::new(side * SIDE, FLOOR, z), yaw)
}

impl Passengers {
    /// Lets them aboard the car whose body is `body`.
    pub(super) fn new(scene: &mut Scene, stuff: &Stuff, body: NodeId) -> Self {
        let worn = worn();
        let manner = |k: usize| {
            let (feet, yaw) = seated(k);
            Manner::new(feet, yaw, Bearing::Seated)
        };
        let conductor = Manner::new(
            Vec3::new(-0.30, FLOOR, -4.62),
            std::f32::consts::PI,
            Bearing::Standing,
        );
        let manners: [Manner; SEATS.len() + 1] = std::array::from_fn(|k| {
            if k < SEATS.len() {
                manner(k)
            } else {
                conductor
            }
        });
        let cast: Vec<_> = (worn.iter().zip(&manners))
            .map(|((dress, style), manner)| (*dress, *style, *manner))
            .collect();
        let here = Crowd::styled(scene, stuff, &cast, Detail::Middle);
        let row: [Manner; AHEAD] = std::array::from_fn(manner);
        let others = [row; LENGTHS];
        let cast: Vec<_> = (0..LENGTHS)
            .flat_map(|_| 0..AHEAD)
            .map(|k| {
                let (dress, style) = worn[if k < SEATS.len() { k } else { k + 1 }];
                (dress, style, row[k])
            })
            .collect();
        let ahead = Crowd::styled(scene, stuff, &cast, Detail::Plain);
        ahead.shade(scene, false);
        let ball = beach_ball(
            scene,
            stuff,
            [0xd8402f, 0x2f7fb8],
            Pose3::new(Vec3::ZERO, Quat::IDENTITY),
        )
        .parts;
        let nodes: Vec<NodeId> = (here.nodes().chain(ahead.nodes()))
            .chain(ball.iter().copied())
            .collect();
        for node in nodes {
            scene.graph_mut().set_parent(node, Some(body));
        }
        Self {
            here,
            ahead,
            manners,
            others,
            ball,
            then: 0.0,
        }
    }

    /// Moves everybody on to `ride` seconds. `sight` is what there is to look at outside, in the car's
    /// coordinates.
    pub(super) fn show(
        &mut self,
        scene: &mut Scene,
        (ride, time): (f32, f32),
        drawn: &Drawn,
        rings: &Rings,
        sight: Option<Vec3>,
    ) {
        // By small steps, whatever the pictures come at: gestures are springs.
        let mut left = (time - self.then).clamp(0.0, 0.25);
        self.then = time;
        let (ball, _) = ball(ride);
        while left > 1e-5 {
            let dt = left.min(1.0 / 60.0);
            left -= dt;
            self.step(dt, ride, drawn, rings, sight, ball);
        }
        let manners = &self.manners;
        self.here.draw(scene, |who| manners.get(who).copied());
        let others = &self.others;
        self.ahead.draw(scene, |who| {
            let (length, seat) = (who / AHEAD, who % AHEAD);
            let berth = drawn.berths.get(length)?;
            // They come up out of their seats like the seats themselves.
            let grown = smooth(0.45, 1.0, berth.out);
            let manner = others.get(length)?.get(seat)?;
            (grown > 0.0).then(|| manner.sized(grown.max(0.1)))
        });
        for node in &self.ball {
            if let Some(transform) = scene.transform_mut(*node) {
                transform.visible = ball.is_some();
                if let Some(at) = ball {
                    transform.position = at;
                    transform.rotation = Quat::from_rotation_x(ride * 0.75)
                        * Quat::from_rotation_z(0.5 + ride * 0.31);
                }
            }
        }
    }

    fn step(
        &mut self,
        dt: f32,
        ride: f32,
        drawn: &Drawn,
        rings: &Rings,
        sight: Option<Vec3>,
        ball: Option<Vec3>,
    ) {
        let lifts =
            |ahead: f32| (rings.passed(ahead)).is_some_and(|since| (-0.2..1.5).contains(&since));
        let down_the_train = Vec3::new(0.0, 1.7, -40.0);
        for (k, manner) in self.manners.iter_mut().enumerate() {
            let feet = manner.feet();
            let conducts = k == SEATS.len();
            if conducts {
                // The conductor turns to the stop, waves it on, and turns back.
                let (at, turn) = drawn.front;
                let home = Vec3::new(-0.30, FLOOR, -4.62);
                let aside = along(&[(24.6, 0.0), (26.8, 1.0), (32.6, 1.0), (35.0, 0.0)], ride);
                let about = std::f32::consts::PI * (1.0 + 0.62 * aside);
                let heading = heading(turn);
                manner.stand_at(at + turn * home, about + heading);
            }
            let near = ball.filter(|ball| ball.distance(feet + Vec3::Y) < 1.5);
            let watched = match (near, sight) {
                (Some(ball), _) => Some(ball),
                (None, Some(sight)) => Some(sight),
                (None, None) if drawn.count > 0.2 => Some(down_the_train),
                // One looks about a little, and at each other.
                (None, None) => {
                    let turn = (ride * 0.13 + k as f32 * 1.7).sin();
                    (turn > 0.3).then(|| Vec3::new(-feet.x * 6.0, 1.6, feet.z + turn * 5.0 - 6.0))
                }
            };
            manner.watch(watched);
            manner.act(if conducts && (27.2..32.4).contains(&ride) {
                Act::Wave
            } else if lifts(feet.z) {
                Act::Point(feet + Vec3::new(-feet.x * 0.5, 2.6, -0.35))
            } else if let Some(ball) = near.filter(|_| !conducts) {
                Act::Want(ball)
            } else {
                Act::Rest
            });
            manner.step(dt);
        }
        for (length, (row, berth)) in self.others.iter_mut().zip(&drawn.berths).enumerate() {
            if berth.out <= 0.0 {
                continue;
            }
            for (k, manner) in row.iter_mut().enumerate() {
                let (feet, yaw) = seated(k);
                let heading = heading(berth.turn);
                let at = berth.at + berth.turn * Vec3::new(feet.x, feet.y, feet.z * berth.out);
                manner.stand_at(at, yaw + heading);
                // Everybody looks where the cars go, and the one in your seat first of all.
                let turn = (ride * 0.13 - length as f32 * LATER * 0.13 + k as f32 * 1.7).sin();
                manner.watch(
                    (turn > -0.4 || k == SEATS.len()).then_some(at + Vec3::new(0.0, 1.0, -30.0)),
                );
                manner.act(if lifts(at.z) {
                    Act::Point(at + Vec3::new(-feet.x * 0.5, 2.6, -0.35))
                } else {
                    Act::Rest
                });
                manner.step(dt);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ball comes up the aisle without a jump, and never through the passenger or a bench.
    #[test]
    fn the_ball_drifts_up_the_aisle() {
        let mut last: Option<Vec3> = None;
        for tick in 0..2000 {
            let ride = 50.0 + tick as f32 / 60.0;
            let (at, (_, since)) = ball(ride);
            assert!(since >= 0.0);
            if let (Some(at), Some(last)) = (at, last) {
                assert!(
                    at.distance(last) * 60.0 < 1.7,
                    "{} m/s at {ride}",
                    at.distance(last) * 60.0
                );
            }
            if let Some(at) = at {
                assert!(at.x.abs() < 0.5, "{at} at {ride}");
                let eye = Vec3::new(0.74, 1.76, 0.0);
                assert!(at.distance(eye) > 0.6, "{at} at {ride}");
            }
            last = at;
        }
        assert!(last.is_none());
    }
}
