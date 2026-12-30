//! Who rides along, and the ball they bat about.
//!
//! They look at what there is to be seen, wave the tram on at the stop nobody gets off at, and lift a
//! hand as a ring of the bell cord goes by them. In every length of the saloon ahead the same people
//! sit in the same places and do the same, one after the other, and so does whoever has your seat.

use relic::prelude::*;

use super::line::{along, heading};
use super::night;
use super::rings::Rings;
use super::train::{Drawn, LENGTHS};
use super::water::Water;
use crate::interact::spec::Pose3;
use crate::interact::things::{Stuff, beach_ball};
use crate::links::meshkit::smooth;
use crate::links::tram::car::FLOOR;
use crate::zones::guests::summer::aboard::{OUTFITS, SEATS, SIDE, like, seat};
use crate::zones::guests::summer::{Casual, Holiday, Outfit};
use crate::zones::guests::{Act, Bearing};
use crate::zones::{CAP_SITS, conductors_cap};

/// Who sits in the car, by their place in the queue at the depot (`aboard.rs`): those one sees in
/// every length first.
const RIDERS: [usize; 12] = [3, 5, 2, 4, 7, 11, 13, 10, 9, 12, 8, YOURS];
/// Whoever has the passenger's own seat further on, and another in the car they are in; and the conductor.
const YOURS: usize = 6;
const STAFFED: usize = 0;
/// Where the conductor stands: at the front.
const STAFF: Vec3 = Vec3::new(night::STAFF.0, FLOOR, night::STAFF.1);

/// How many of them there are in a length ahead: those one can see for the arches, and the one in
/// your seat.
const AHEAD: usize = 9;

/// Where one stands in the aisle, and where the eye of the passenger is.
const AISLE: Vec3 = Vec3::new(0.06, FLOOR, 1.1);
const EYE: Vec3 = Vec3::new(0.74, 1.76, 0.0);

/// Seconds between a length doing something and the next doing the same.
const LATER: f32 = 1.7;

/// Where the ball is touched, and when: by a hand, or by the water if it is low. In the car's
/// coordinates.
const BALL: [(f32, Vec3); 11] = [
    (65.5, Vec3::new(0.06, 0.0, -5.0)),
    (68.4, Vec3::new(-0.10, 0.0, -3.4)),
    (69.9, Vec3::new(-0.34, 1.50, -2.55)),
    (72.0, Vec3::new(0.36, 1.52, -2.05)),
    (74.2, Vec3::new(-0.36, 1.50, -1.55)),
    (76.6, Vec3::new(0.22, 0.0, -0.95)),
    (78.8, Vec3::new(-0.40, 1.42, 0.35)),
    (81.1, Vec3::new(-0.34, 1.50, 1.85)),
    (83.2, Vec3::new(0.36, 1.50, 1.75)),
    (85.6, Vec3::new(0.0, 0.0, 2.9)),
    (88.8, Vec3::new(0.05, 0.0, 4.7)),
];
/// When it is touched, and whether that is by the water.
pub(super) const fn touches() -> [(f32, bool); BALL.len()] {
    let mut all = [(0.0, false); BALL.len()];
    let mut k = 0;
    while k < all.len() {
        all[k] = (BALL[k].0, BALL[k].1.y < 0.5);
        k += 1;
    }
    all
}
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

/// Whoever stands in the aisle two lengths on with their back to you, and when they turn round.
const STANDS: (usize, usize) = (1, 3);
const TURNS: [(f32, f32); 2] = [(86.4, 0.0), (89.4, 1.0)];
/// In which length somebody has your own seat.
const YOU: usize = 3;

/// Whether the `seat`th of them is there in a length ahead. No length is quite the one before it: there
/// is an empty seat, then another, and yours is empty until somebody sits in it.
fn there(length: usize, seat: usize) -> bool {
    match length {
        0 => seat < 6 && seat != 2,
        1 => seat < 5 && seat != 0,
        2 => seat < 5 && seat != 1 && seat != 4,
        YOU => seat == AHEAD - 1 || seat == 1,
        _ => seat == length % 3 || seat == 3,
    }
}

/// Everybody aboard, and everybody in the lengths ahead: they are one crowd.
pub(super) struct Passengers {
    crowd: Holiday,
    /// Those in the seats and the conductor, and those in each length ahead.
    here: [Casual; HERE],
    others: [[Casual; AHEAD]; LENGTHS],
    ball: Vec<NodeId>,
    /// What the conductor has on that belongs on a head.
    cap: Vec<NodeId>,
    /// The clothes that throw a shadow, and whether they do now.
    throws: Vec<NodeId>,
    shade: bool,
    then: f32,
}

/// Those in the seats and the conductor.
const HERE: usize = RIDERS.len() + 1;

/// Who is the `k`th in a length ahead.
fn rider(k: usize) -> usize {
    if k + 1 < AHEAD { RIDERS[k] } else { YOURS }
}

/// The seat of `who`, in the coordinates of the length they are in.
fn seated(who: usize) -> (Vec3, f32) {
    placed(SEATS[who])
}

fn placed((side, z): (f32, f32)) -> (Vec3, f32) {
    let yaw = side * std::f32::consts::FRAC_PI_2;
    (Vec3::new(side * SIDE, FLOOR, z), yaw)
}

impl Passengers {
    /// Lets them aboard the car whose body is `body`.
    pub(super) fn new(
        scene: &mut Scene,
        stuff: &Stuff,
        brass: StandardMaterial,
        body: NodeId,
    ) -> Self {
        let sits = |who: usize| {
            let (feet, yaw) = seated(who);
            like(Casual::new(feet, yaw, Bearing::Seated), who)
        };
        let here = std::array::from_fn(|k| match RIDERS.get(k) {
            Some(who) => {
                let (feet, yaw) = placed(seat(*who));
                like(Casual::new(feet, yaw, Bearing::Seated), *who)
            }
            None => like(
                Casual::new(STAFF, std::f32::consts::PI, Bearing::Standing),
                STAFFED,
            ),
        });
        let mut others = [std::array::from_fn(|k| sits(rider(k))); LENGTHS];
        let (length, seat) = STANDS;
        others[length][seat] = like(Casual::new(AISLE, 0.0, Bearing::Standing), rider(seat));
        let cast: Vec<Outfit> = (RIDERS.into_iter().chain([STAFFED]))
            .chain((0..LENGTHS).flat_map(|_| (0..AHEAD).map(rider)))
            .map(|who| OUTFITS[who])
            .collect();
        let crowd = Holiday::new(scene, &cast);
        let ball = beach_ball(
            scene,
            stuff,
            [0xd8402f, 0x2f7fb8],
            Pose3::new(Vec3::ZERO, Quat::IDENTITY),
        )
        .parts;
        let cap = conductors_cap(scene, stuff, brass, Pose3::new(Vec3::ZERO, Quat::IDENTITY));
        let throws = (crowd.nodes())
            .filter(|node| (scene.instanced_mesh_mut(*node)).is_some_and(|mesh| mesh.cast_shadow))
            .collect();
        let nodes: Vec<NodeId> = crowd
            .nodes()
            .chain(ball.iter().chain(&cap).copied())
            .collect();
        for node in nodes {
            scene.graph_mut().set_parent(node, Some(body));
        }
        Self {
            crowd,
            here,
            others,
            ball,
            cap,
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
        let shade = ride < 48.5;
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
            if !there(length, seat) {
                return None;
            }
            let berth = drawn.berths.get(length)?;
            // They come up out of their seats like the seats themselves.
            let grown = smooth(0.45, 1.0, berth.out);
            let guest = others.get(length)?.get(seat)?;
            (grown > 0.0).then(|| guest.sized(guest.manner.size() * grown.max(0.1)))
        });
        let staff = &here[RIDERS.len()];
        let turn = Quat::from_rotation_y(staff.facing());
        for node in &self.cap {
            if let Some(place) = scene.transform_mut(*node) {
                (place.position, place.rotation) =
                    (staff.head() + turn * CAP_SITS * staff.manner.size(), turn);
            }
        }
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
            let conducts = k == RIDERS.len();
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
                let stands = (length, k) == STANDS;
                let (feet, yaw) = if stands {
                    (AISLE, std::f32::consts::PI * 0.96 * along(&TURNS, ride))
                } else {
                    seated(rider(k))
                };
                let heading = heading(berth.turn);
                let at = berth.at + berth.turn * Vec3::new(feet.x, feet.y, feet.z * berth.out);
                manner.stand_at(at, yaw + heading);
                // Everybody looks where the cars go, and the one in your seat first of all.
                let turn = (ride * 0.13 - length as f32 * LATER * 0.13 + k as f32 * 1.7).sin();
                manner.watch(if stands {
                    (ride > TURNS[0].0 + 1.0).then_some(EYE)
                } else {
                    (turn > -0.4 || k + 1 == AHEAD).then_some(at + Vec3::new(0.0, 1.0, -30.0))
                });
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
            let ride = 65.0 + tick as f32 / 60.0;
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
