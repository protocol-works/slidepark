//! Carrying: what the player's hands are doing, and how a carried thing floats in front of
//! them.
//!
//! A carried item is not a rigid body. It rides a damped spring towards a point in front of
//! the player, so it lags a little behind a turn or a step and settles without wobble, and a
//! swept sphere keeps it on the player's side of walls and floors: the hold shortens rather
//! than letting the item clip. Letting go turns it back into a rigid body with the speed it
//! had in the hand.
//!
//! The picture shows it at arm's length all the same: where there is no room for that it is drawn
//! nearer and as much smaller, which looks the same from the eye and is in no wall ([`Grip::seen`]).

use relic::physics::{PhysicsWorld, SpringVec3};
use relic::prelude::*;

use super::spec::Pose3;
use super::wheel::Rim;
use crate::zone::yaw_forward;

/// How far the reticle reaches, in metres.
pub const REACH: f32 = 2.2;
/// How far in front of the eye a carried item floats.
const HOLD_DISTANCE: f32 = 0.98;
/// Where it floats relative to the view centre: to the right and below, like a hand, however far
/// one looks up or down, so that it never stands before what one looks at.
const HOLD_RIGHT: f32 = 0.42;
const HOLD_DOWN: f32 = 0.4;
/// Things with a [`sweep_radius`] over this are held further out and lower, by so many metres per
/// metre, so that a ball or a chair does not stand in the player's way.
const HANDY: f32 = 0.14;
const HOLD_OUT: f32 = 2.2;
const HOLD_LOWER: f32 = 0.9;
/// How far something of the size [`LOWERED`] goes down for every metre by which a wall shortens the
/// hold: what is larger goes further, or it would hide the way, and what is small stays in sight.
const LOWERS: f32 = 0.9;
const LOWERED: f32 = 0.17;
/// Stiffness of the hold spring (critically damped: about 0.3 s to settle, no overshoot).
const STIFFNESS: f32 = 320.0;
/// Share of the player's own movement the item follows at once; the rest is spring lag.
const FOLLOW: f32 = 0.6;
/// Speed of a gentle drop and of a throw, metres per second.
const DROP_SPEED: f32 = 0.6;
const THROW_SPEED: f32 = 5.5;
/// The fastest an item may leave the hand, whatever the spring was doing.
const MAX_RELEASE_SPEED: f32 = 7.5;
/// The smallest something in the hand is drawn, and how often the room for it is measured.
const LEAST: f32 = 0.12;
const MEASURES: usize = 6;
/// Largest sphere used to keep a carried item out of walls.
const MAX_SWEEP_RADIUS: f32 = 0.26;

/// The player as the hands see them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoldView {
    /// Eye position.
    pub eye: Vec3,
    /// Unit view direction.
    pub dir: Vec3,
    /// Heading in radians, in the player's own upright frame.
    pub yaw: f32,
    /// The player's velocity.
    pub velocity: Vec3,
    /// From that frame to the room's: another wall may be the floor.
    pub stance: Quat,
}

/// A carried item's place in the hand.
#[derive(Clone, Copy, Debug)]
pub struct Grip {
    spring: SpringVec3,
    /// Where it would be if nothing were in the way.
    free: SpringVec3,
    rotation: Quat,
}

/// Something fixed that the hands can be on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    /// A fixture, by index.
    Fixture(usize),
    /// A toy, by index.
    Toy(usize),
}

/// What the player's hands are doing.
#[derive(Clone, Copy, Debug, Default)]
pub enum Hands {
    /// Nothing.
    #[default]
    Empty,
    /// Holding the interact key on something fixed: pressing it, or with a hand on its rim.
    Using {
        /// What it is.
        what: Handle,
        /// The hand, if it is a wheel.
        rim: Rim,
        /// How far it has been turned since the hand took hold, radians, either way.
        turned: f32,
        /// What the other hand keeps meanwhile, and how.
        keeps: Option<(usize, Grip)>,
    },
    /// The work is done and the key still down: what moved the hand does not turn the head yet.
    Spent,
    /// Carrying an item.
    Carrying {
        /// Index of the item.
        item: usize,
        /// Where it is in the hand.
        grip: Grip,
    },
    /// Holding an item up to something in the picture that looks like it: it rises until it covers
    /// it, and then the two change places.
    Covering {
        /// Index of the item.
        item: usize,
        /// Where it is on its way up.
        grip: Grip,
        /// What it is held up to ([`crate::interact::film::FilmSet::swaps`]).
        swap: usize,
        /// Seconds since it set off.
        t: f32,
    },
}

impl Hands {
    /// The carried item, if any.
    pub fn item(&self) -> Option<usize> {
        match self {
            Self::Carrying { item, .. } | Self::Covering { item, .. } => Some(*item),
            Self::Using { keeps, .. } => keeps.map(|(item, _)| item),
            _ => None,
        }
    }

    /// The same hands, back at the hip with what they held up.
    pub fn lowered(self) -> Self {
        match self {
            Self::Covering { item, grip, .. } => Self::Carrying { item, grip },
            other => other,
        }
    }

    /// The same hands, off whatever they were on, with what they had before.
    pub fn off(self) -> Self {
        match self {
            Self::Using {
                keeps: Some((item, grip)),
                ..
            } => Self::Carrying { item, grip },
            Self::Using { .. } | Self::Spent => Self::Empty,
            other => other.lowered(),
        }
    }

    /// The fixed thing they are on, if any.
    pub fn on(&self) -> Option<Handle> {
        match self {
            Self::Using { what, .. } => Some(*what),
            _ => None,
        }
    }
}

/// The radius of the sphere that stands in for an item with half extents `half` when it is
/// kept out of walls.
pub fn sweep_radius(half: Vec3) -> f32 {
    half.max_element().clamp(0.06, MAX_SWEEP_RADIUS)
}

/// The point a carried item of this [`sweep_radius`] is drawn towards.
fn anchor(view: &HoldView, radius: f32) -> Vec3 {
    // Looking straight down or up would put the item in the player's feet or overhead.
    let pitch = view.dir.dot(view.stance * Vec3::Y);
    let pitch = pitch.clamp(-1.0, 1.0).asin().clamp(-0.9, 0.9);
    let flat = yaw_forward(view.yaw);
    let right = Vec3::new(-flat.z, 0.0, flat.x);
    let aim = flat * pitch.cos() + Vec3::Y * pitch.sin();
    let up = Vec3::Y * pitch.cos() - flat * pitch.sin();
    let bulk = (radius - HANDY).max(0.0);
    let from_eye = aim * (HOLD_DISTANCE + bulk * HOLD_OUT) + right * HOLD_RIGHT
        - up * (HOLD_DOWN + bulk * HOLD_LOWER);
    view.eye + view.stance * from_eye
}

/// `to`, or the nearest point to it a sphere of `radius` can reach from `from` without
/// entering `world`, and the surface normal that stopped it.
fn reachable(world: &PhysicsWorld, from: Vec3, to: Vec3, radius: f32) -> (Vec3, Option<Vec3>) {
    let path = to - from;
    let length = path.length();
    if length < 1e-4 {
        return (to, None);
    }
    match world.sweep_sphere(from, radius, path, length, None) {
        Some(hit) => {
            let unit = path / length;
            let back = (hit.distance - 0.01).max(0.0);
            (from + unit * back, Some(hit.normal))
        }
        None => (to, None),
    }
}

impl Grip {
    /// Takes hold of an item that is at `from`: it glides into the hand from there.
    pub fn take(from: Pose3) -> Self {
        Self {
            spring: SpringVec3::critical(from.position, STIFFNESS),
            free: SpringVec3::critical(from.position, STIFFNESS),
            rotation: from.rotation,
        }
    }

    /// Where the item is.
    pub fn pose(&self) -> Pose3 {
        Pose3::new(self.spring.value, self.rotation)
    }

    /// Where the item is to be drawn for the eye at `eye`, and how large: `1.0` where there is room for it, and
    /// otherwise as much nearer to the eye as it is smaller. `half` is what it reaches from its middle.
    pub fn seen(&self, eye: Vec3, radius: f32, half: Vec3, world: &PhysicsWorld) -> (Vec3, f32) {
        let out = self.free.value - eye;
        let far = out.length();
        if far < 1e-3 {
            return (self.free.value, 1.0);
        }
        let radius = radius.min(MAX_SWEEP_RADIUS);
        // Something long reaches further than the sphere that stands in for it.
        let long = far + (half.length() - radius).max(0.0);
        let room = |size: f32| {
            let hit = world.sweep_sphere(eye, radius * size, out, long, None);
            hit.map_or(1.0, |hit| (hit.distance - 0.01).max(0.0) / long)
        };
        // The smaller it is the further it gets, so half way between the two is always nearer to what fits.
        let mut size = room(1.0);
        if size < 1.0 {
            for _ in 0..MEASURES {
                size = 0.5 * (size + room(size.max(0.01)).min(1.0));
            }
        }
        let size = size.max(LEAST);
        (eye + out * size, size)
    }

    /// Advances the hold by `dt`. `radius` is the item's [`sweep_radius`], `hold` its carried
    /// orientation relative to the player's heading, and `world` what it must stay out of.
    pub fn step(
        &mut self,
        dt: f32,
        view: &HoldView,
        radius: f32,
        hold: Quat,
        world: &PhysicsWorld,
    ) {
        self.follow(dt, view, anchor(view, radius), radius, world);
        // Turn with the player, and lean a little into the lag.
        let lag = self.spring.target - self.spring.value;
        let lean_axis = (view.stance * Vec3::Y).cross(lag);
        let lean = Quat::from_scaled_axis(lean_axis.clamp_length_max(0.35) * 1.2);
        self.turn(
            dt,
            lean * view.stance * Quat::from_rotation_y(view.yaw) * hold,
        );
    }

    /// Advances the item by `dt` on its way to the point `out` metres from the eye towards `at`,
    /// where it stands before whatever is there, face on. The rest is as in [`Self::step`].
    pub fn cover(
        &mut self,
        dt: f32,
        view: &HoldView,
        (at, out): (Vec3, f32),
        radius: f32,
        hold: Quat,
        world: &PhysicsWorld,
    ) {
        let way = (at - view.eye).normalize_or(view.dir);
        self.follow(dt, view, view.eye + way * out, radius, world);
        let own = view.stance.inverse() * way;
        let yaw = (-own.x).atan2(-own.z);
        let pitch = own.y.clamp(-1.0, 1.0).asin();
        let face = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
        self.turn(dt, view.stance * face * hold);
    }

    /// Pulls the item towards `to`, on the player's side of whatever is in `world`.
    fn follow(&mut self, dt: f32, view: &HoldView, to: Vec3, radius: f32, world: &PhysicsWorld) {
        self.free.set_target(to);
        self.free.value += view.velocity * (dt * FOLLOW);
        self.free.step(dt);
        // The sweep starts at the chest side of the eye, so a low item is not cut off by the
        // sphere scraping the player's own sight line along a table edge.
        let (mut target, wall) = reachable(world, view.eye, to, radius);
        if wall.is_some() {
            // No room for the arm: down with it, or it would stand before the eyes.
            let short = (HOLD_DISTANCE - target.distance(view.eye)).max(0.0);
            let lowers = LOWERS * (radius / LOWERED).clamp(0.5, 1.5);
            let down = target - view.stance * Vec3::Y * (short * lowers);
            (target, _) = reachable(world, target, down, radius);
        }
        self.spring.set_target(target);
        self.spring.value += view.velocity * (dt * FOLLOW);
        self.spring.step(dt);
        let (value, normal) = reachable(world, view.eye, self.spring.value, radius);
        if let Some(normal) = normal {
            // Stopped by a surface: keep what speed runs along it.
            let into = self.spring.velocity.dot(normal).min(0.0);
            self.spring.velocity -= normal * into;
            self.spring.value = value;
        }
    }

    fn turn(&mut self, dt: f32, wanted: Quat) {
        self.rotation = self
            .rotation
            .slerp(wanted, 1.0 - (-14.0 * dt).exp())
            .normalize();
    }

    /// The linear and angular velocity the item leaves the hand with: `throw` flings it
    /// along the view direction, otherwise it is let go with a slight push.
    pub fn release(&self, view: &HoldView, throw: bool) -> (Vec3, Vec3) {
        let push = if throw {
            view.dir * THROW_SPEED + view.stance * Vec3::Y * 1.3
        } else {
            view.dir * DROP_SPEED
        };
        let linear = (self.spring.velocity + view.velocity * FOLLOW + push)
            .clamp_length_max(MAX_RELEASE_SPEED);
        let right = view.dir.cross(view.stance * Vec3::Y);
        let right = right.normalize_or(view.stance * Vec3::X);
        let angular = if throw { right * -2.5 } else { Vec3::ZERO };
        (linear, angular)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::collision_world;
    use crate::zone::Collider;

    const DT: f32 = 1.0 / 60.0;

    /// A floor at `y = 0` and a wall whose face is at `z = -3`.
    fn room() -> PhysicsWorld {
        collision_world(&[
            Collider::floor(0.0, 0.0, 20.0, 20.0, 0.0),
            Collider::aabb(Vec3::new(-10.0, 0.0, -4.0), Vec3::new(10.0, 4.0, -3.0)),
        ])
    }

    fn view(eye: Vec3, yaw: f32, pitch: f32, velocity: Vec3) -> HoldView {
        let flat = yaw_forward(yaw);
        HoldView {
            eye,
            dir: flat * pitch.cos() + Vec3::Y * pitch.sin(),
            yaw,
            velocity,
            stance: Quat::IDENTITY,
        }
    }

    #[test]
    fn a_picked_up_item_settles_in_the_hand_and_then_does_not_move() {
        let world = room();
        let v = view(Vec3::new(0.0, 1.62, 2.0), 0.0, 0.0, Vec3::ZERO);
        let mut grip = Grip::take(Pose3::new(Vec3::new(0.4, 0.1, 0.6), Quat::IDENTITY));
        let mut settled_at = None;
        let mut last = grip.pose().position;
        let mut overshoot = 0.0_f32;
        let rest = anchor(&v, 0.15);
        for tick in 0..180 {
            grip.step(DT, &v, 0.15, Quat::IDENTITY, &world);
            let p = grip.pose().position;
            // Critically damped: it never passes the rest point along the way there.
            overshoot =
                overshoot.max((p - rest).dot((rest - Vec3::new(0.4, 0.1, 0.6)).normalize()));
            if settled_at.is_none() && (p - rest).length() < 0.005 {
                settled_at = Some(tick as f32 * DT);
            }
            if tick > 90 {
                assert_eq!(p, last, "the held item jitters at rest (tick {tick})");
            }
            last = p;
        }
        let settled = settled_at.expect("the item reaches the hand");
        assert!(settled < 0.6, "took {settled} s to settle");
        assert!(overshoot < 0.003, "overshot by {overshoot} m");
    }

    #[test]
    fn what_is_held_goes_down_before_a_wall_and_not_before_the_eyes() {
        let world = room();
        for near in [0.35_f32, 0.5, 0.7] {
            let v = view(Vec3::new(0.0, 1.62, -3.0 + near), 0.0, 0.0, Vec3::ZERO);
            let mut grip = Grip::take(Pose3::new(v.eye - Vec3::Y * 0.8, Quat::IDENTITY));
            for _ in 0..240 {
                grip.step(DT, &v, MAX_SWEEP_RADIUS, Quat::IDENTITY, &world);
            }
            let to = grip.pose().position - v.eye;
            assert!(-to.y > 0.45, "{to} at {near} m from the wall");
            assert!(
                to.z - MAX_SWEEP_RADIUS > -near - 0.02,
                "{to} is in the wall"
            );
        }
    }

    /// However near a wall one stands, what is held is drawn in the same corner of the picture and just as large, and
    /// no part of it is in the wall.
    #[test]
    fn what_is_held_is_drawn_before_a_wall_as_anywhere() {
        let world = room();
        for half in [
            Vec3::splat(0.1),
            Vec3::splat(0.24),
            Vec3::new(0.28, 0.065, 0.65),
        ] {
            let radius = sweep_radius(half);
            for (near, turned) in [
                (0.31_f32, 0.0_f32),
                (0.31, -0.9),
                (0.5, 0.5),
                (0.9, 0.0),
                (4.0, 0.0),
            ] {
                let v = view(Vec3::new(0.0, 1.62, -3.0 + near), turned, 0.0, Vec3::ZERO);
                let mut grip = Grip::take(Pose3::new(v.eye - Vec3::Y * 0.8, Quat::IDENTITY));
                for _ in 0..240 {
                    grip.step(DT, &v, radius, Quat::IDENTITY, &world);
                }
                let (at, size) = grip.seen(v.eye, radius, half, &world);
                let (own, free) = (at - v.eye, anchor(&v, radius) - v.eye);
                assert!(
                    own.normalize().dot(free.normalize()) > 0.9999,
                    "{own} at {near}"
                );
                assert!(
                    (own.length() / free.length() - size).abs() < 0.01,
                    "as large as ever"
                );
                assert!(
                    at.z - radius * size > -3.0 - 0.005,
                    "{at} is in the wall at {near}"
                );
                assert!(
                    size > 0.15 && (near < 3.0 || size == 1.0),
                    "{size} at {near}"
                );
            }
        }
    }

    #[test]
    fn what_is_held_stays_in_the_corner_however_one_looks() {
        for radius in [0.08, MAX_SWEEP_RADIUS] {
            for pitch in [-1.1_f32, -0.8, -0.4, 0.0, 0.4, 0.8] {
                let view = view(Vec3::new(0.0, 1.65, 0.0), 0.6, pitch, Vec3::ZERO);
                let to = anchor(&view, radius) - view.eye;
                let right = view.dir.cross(Vec3::Y).normalize();
                let below = -to.dot(right.cross(view.dir)) / to.dot(view.dir);
                let beside = to.dot(right) / to.dot(view.dir);
                assert!((0.15..0.6).contains(&below), "{below} below at {pitch}");
                assert!((0.25..0.5).contains(&beside), "{beside} beside at {pitch}");
            }
        }
    }

    #[test]
    fn walking_into_a_wall_shortens_the_hold_instead_of_clipping() {
        let world = room();
        let radius = 0.2;
        let mut eye = Vec3::new(0.0, 1.62, 1.0);
        let mut grip = Grip::take(Pose3::new(eye + Vec3::NEG_Z * 0.9, Quat::IDENTITY));
        // Walk at the wall until the player's own capsule would touch it, then stand there.
        for tick in 0..400 {
            let speed = if eye.z > -2.69 { 2.8 } else { 0.0 };
            eye.z -= speed * DT;
            let v = view(eye, 0.0, 0.0, Vec3::NEG_Z * speed);
            grip.step(DT, &v, radius, Quat::IDENTITY, &world);
            let p = grip.pose().position;
            assert!(
                p.z - radius > -3.0 - 1e-3,
                "the item is {} m inside the wall at tick {tick}",
                -3.0 - (p.z - radius)
            );
            assert!(p.y - radius > -1e-3, "the item is under the floor");
        }
        // Pressed against the wall the item rests closer to the eye than the full hold.
        let held = (grip.pose().position - eye).with_y(0.0).length();
        assert!(held < 0.6, "hold distance at the wall is {held}");
    }

    #[test]
    fn looking_down_does_not_push_the_item_through_the_floor() {
        let world = room();
        let eye = Vec3::new(0.0, 1.62, 2.0);
        let mut grip = Grip::take(Pose3::new(eye + Vec3::NEG_Z * 0.9, Quat::IDENTITY));
        for _ in 0..120 {
            grip.step(
                DT,
                &view(eye, 0.3, -1.4, Vec3::ZERO),
                0.25,
                Quat::IDENTITY,
                &world,
            );
            assert!(grip.pose().position.y - 0.25 > -1e-3);
        }
    }

    #[test]
    fn the_item_lags_behind_a_walk_but_stays_close() {
        let world = room();
        let mut eye = Vec3::new(0.0, 1.62, 8.0);
        let mut grip = Grip::take(Pose3::new(eye + Vec3::NEG_Z * 0.9, Quat::IDENTITY));
        let mut worst = 0.0_f32;
        for tick in 0..120 {
            eye.z -= 2.8 * DT;
            let v = view(eye, 0.0, 0.0, Vec3::NEG_Z * 2.8);
            grip.step(DT, &v, 0.15, Quat::IDENTITY, &world);
            if tick > 30 {
                worst = worst.max((grip.pose().position - anchor(&v, 0.15)).length());
            }
        }
        assert!(worst > 0.02, "no lag at all: {worst}");
        assert!(worst < 0.16, "lags {worst} m behind at a walk");
    }

    #[test]
    fn a_throw_is_faster_than_a_drop_and_both_are_bounded() {
        let v = view(Vec3::Y, 0.0, 0.2, Vec3::NEG_Z * 5.2);
        let grip = Grip::take(Pose3::new(Vec3::Y, Quat::IDENTITY));
        let (drop, spin) = grip.release(&v, false);
        let (throw, _) = grip.release(&v, true);
        assert_eq!(spin, Vec3::ZERO);
        assert!(throw.length() > drop.length() + 3.0);
        assert!(throw.length() <= MAX_RELEASE_SPEED + 1e-4);
    }
}
