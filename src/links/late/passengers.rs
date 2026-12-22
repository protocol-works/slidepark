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
use crate::zones::guests::summer::{Bottom, Casual, Holiday, Outfit, Top};
use crate::zones::guests::{Act, Bearing};

/// The clothes of everybody aboard, by their place in [`SEATS`]; the last two are the conductor and
/// whoever sits in the passenger's own seat further on. They are those who queue at the depot, on the
/// side of the aisle they went to.
///
/// This is the one place to change them: whoever has other clothes for them changes this.
const fn worn() -> [(Outfit, f32); SEATS.len() + 2] {
    const DENIM: Bottom = Bottom::Trousers(0x55749a);
    const WHITE: u32 = 0xf2eee4;
    const fn blouson(cloth: u32, trim: u32, bottom: Bottom) -> Outfit {
        Outfit::new(Top::Blouson { cloth, trim }, bottom)
    }
    const fn shirt(cloth: u32, trim: Option<u32>, bottom: Bottom) -> Outfit {
        Outfit::new(Top::Shirt { cloth, trim }, bottom)
    }
    [
        (
            shirt(0xe6dcc4, Some(0xa8583c), Bottom::Trousers(0xb09a72)),
            1.03,
        ),
        (blouson(0x2aa4ac, 0xd24a92, Bottom::Trousers(0x2aa4ac)), 1.0),
        (blouson(0xeab0bc, 0x8fd0bd, DENIM), 1.0),
        (
            Outfit::new(Top::Print(0xb9dcea), Bottom::Trousers(0xc4b48e)).bands(WHITE),
            0.98,
        ),
        (blouson(0xb79ad8, 0xf0d060, DENIM), 1.01),
        (
            blouson(0xf0ece2, 0xe0683c, Bottom::Trousers(0x86a3bf)),
            0.98,
        ),
        (
            shirt(0x9ad0a0, Some(0x3c7a6a), Bottom::Trousers(0x6c7c8c)).bands(WHITE),
            1.04,
        ),
        (
            shirt(0x6cbcd6, Some(WHITE), Bottom::Shorts(0x2f6fb4)).socks(),
            0.72,
        ),
        (
            Outfit::new(Top::Uniform(0x2c3a5c), Bottom::Trousers(0x2c3a5c)),
            1.02,
        ),
        (
            shirt(0xf0dc86, None, Bottom::Trousers(0x86a3bf))
                .bands(0xf0a83c)
                .ring(0xf2c62e),
            0.97,
        ),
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
const SIDE: f32 = 0.80;
/// How much higher than the floor their feet are, so that they sit on the bench and not in it.
const OVER: f32 = 0.05;
/// Where the conductor stands: at the front.
const STAFF: Vec3 = Vec3::new(-0.30, FLOOR, -4.62);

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
        .rfind(|(at, place)| *at <= ride && place.y <= 0.0)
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

/// How many of them are there from one length to the next.
const SEEN: [usize; 4] = [AHEAD, 5, 4, 3];

/// Everybody aboard, and everybody in the lengths ahead: they are one crowd.
pub(super) struct Passengers {
    crowd: Holiday,
    /// Those in the seats and the conductor, and those in each length ahead.
    here: [Casual; HERE],
    others: [[Casual; AHEAD]; LENGTHS],
    ball: Vec<NodeId>,
    /// The clothes that throw a shadow, and whether they do now.
    throws: Vec<NodeId>,
    shade: bool,
    then: f32,
}

/// Those in the seats and the conductor.
const HERE: usize = SEATS.len() + 1;

/// Somebody in seat `k`, in the coordinates of the length they are in.
fn seated(k: usize) -> (Vec3, f32) {
    let (side, z) = SEATS.get(k).copied().unwrap_or((1.0, 0.0));
    let yaw = side * std::f32::consts::FRAC_PI_2;
    (Vec3::new(side * SIDE, FLOOR + OVER, z), yaw)
}

impl Passengers {
    /// Lets them aboard the car whose body is `body`.
    pub(super) fn new(scene: &mut Scene, stuff: &Stuff, body: NodeId) -> Self {
        const WORN: [(Outfit, f32); SEATS.len() + 2] = worn();
        let sits = |k: usize| {
            let (feet, yaw) = seated(k);
            // The one in the passenger's own seat comes after the conductor.
            let (_, size) = WORN[if k < SEATS.len() { k } else { k + 1 }];
            Casual::new(feet, yaw, Bearing::Seated).sized(size)
        };
        let here = std::array::from_fn(|k| {
            if k < SEATS.len() {
                sits(k)
            } else {
                Casual::new(STAFF, std::f32::consts::PI, Bearing::Standing).sized(WORN[k].1)
            }
        });
        let others = [std::array::from_fn(sits); LENGTHS];
        let cast: Vec<Outfit> = (0..HERE)
            .chain((0..LENGTHS).flat_map(|_| (0..SEATS.len()).chain([HERE])))
            .map(|k| WORN[k].0)
            .collect();
        let crowd = Holiday::new(scene, &cast);
        let ball = beach_ball(
            scene,
            stuff,
            [0xd8402f, 0x2f7fb8],
            Pose3::new(Vec3::ZERO, Quat::IDENTITY),
        )
        .parts;
        let throws = (crowd.nodes())
            .filter(|node| (scene.instanced_mesh_mut(*node)).is_some_and(|mesh| mesh.cast_shadow))
            .collect();
        let nodes: Vec<NodeId> = crowd.nodes().chain(ball.iter().copied()).collect();
        for node in nodes {
            scene.graph_mut().set_parent(node, Some(body));
        }
        Self {
            crowd,
            here,
            others,
            ball,
            throws,
            shade: true,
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
        // At night there is nothing left that throws a shadow of them.
        let shade = ride < 63.5;
        if shade != self.shade {
            self.shade = shade;
            for node in self.crowd.nodes() {
                if let Some(mesh) = scene.instanced_mesh_mut(node) {
                    mesh.cast_shadow = shade && self.throws.contains(&node);
                }
            }
        }
        let (here, others) = (&self.here, &self.others);
        self.crowd.draw(scene, |who| {
            let Some(who) = who.checked_sub(HERE) else {
                return here.get(who).copied();
            };
            let (length, seat) = (who / AHEAD, who % AHEAD);
            // Far off one sees the first few and no more.
            if seat >= SEEN[length.min(SEEN.len() - 1)] {
                return None;
            }
            let berth = drawn.berths.get(length)?;
            // They come up out of their seats like the seats themselves.
            let grown = smooth(0.45, 1.0, berth.out);
            let guest = others.get(length)?.get(seat)?;
            (grown > 0.0).then(|| guest.sized(guest.manner.size() * grown.max(0.1)))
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
        for (k, guest) in self.here.iter_mut().enumerate() {
            let manner = &mut guest.manner;
            let feet = manner.feet();
            let conducts = k == SEATS.len();
            if conducts {
                // The conductor turns to the stop, waves it on, and turns back.
                let (at, turn) = drawn.front;
                let aside = along(&[(24.6, 0.0), (26.8, 1.0), (32.6, 1.0), (35.0, 0.0)], ride);
                let about = std::f32::consts::PI * (1.0 + 0.62 * aside);
                let heading = heading(turn);
                manner.stand_at(at + turn * STAFF, about + heading);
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
            guest.step(dt, 0.0);
        }
        for (length, (row, berth)) in self.others.iter_mut().zip(&drawn.berths).enumerate() {
            if berth.out <= 0.0 {
                continue;
            }
            for (k, guest) in row.iter_mut().enumerate() {
                let manner = &mut guest.manner;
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
                guest.step(dt, 0.0);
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
