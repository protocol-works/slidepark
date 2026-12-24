//! The audience of 1936: hats, coats and gloves with nobody in them, and perfect manners.
//!
//! [`Manner`] is what a guest is doing, pure state that a room's machine steps; [`Figure`] is what
//! there is of them to be seen, posed from it. They look at what matters next, tip their hats,
//! point, and hold out their gloves. They are never a threat and never in the way.

#![allow(
    dead_code,
    reason = "a cast for every room of the third lap; not every room uses all of it"
)]

mod crowd;
mod gesture;
mod model;
pub mod robe;
pub mod summer;

use relic::prelude::*;

pub use crowd::Crowd;
pub use model::{Detail, Dress, Figure, Hat, Style, hat};

/// Seconds it takes to get up out of a seat.
const RISES: f32 = 0.9;
/// How fast a hat turns after what it looks at, and an arm goes where it should, per second.
const TURN: f32 = 3.2;
const REACH: f32 = 4.0;
/// How far a hat turns to the side, and up and down, before the shoulders have to.
const NECK: (f32, f32) = (1.25, 0.6);
/// The two halves of an arm, to the wrist and to the middle of the palm.
const ARM: (f32, f32) = (0.29, 0.31);

/// How much lower the hips of a guest without a head are on a bench than on their feet.
const PERCH: f32 = 0.29;

/// How somebody is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bearing {
    /// On their feet.
    Standing,
    /// In a seat, whose cushion is 45 cm over the floor.
    Seated,
}

/// What somebody is doing with their hands. [`Figure`]s only move the right one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Act {
    /// Nothing: it lies on the other, or in the lap.
    #[default]
    Rest,
    /// Lifting their hat, for so many seconds now.
    Tip(f32),
    /// Pointing at something.
    Point(Vec3),
    /// Holding out a hand for something, or with something in it, towards there.
    Offer(Vec3),
    /// Holding out both hands for something that is on its way back from there, palms up.
    Want(Vec3),
    /// Clapping, in front of the chest.
    Clap,
    /// Clapping over the hat.
    ClapHigh,
    /// Waving the hat.
    Wave,
    /// Throwing the hat up and catching it again, over and over.
    Toss,
    /// Both gloves up at either side of something as broad as a reel that is passed along there.
    Raise(Vec3),
    /// Taking something off that sits where their eyes would be, with both gloves, and holding it
    /// out: how one says "take the goggles off" without a mouth.
    Peer,
    /// Letting both arms hang, as people do in a queue in summer.
    Hang,
    /// A flat hand over where the eyes would be, against the sun.
    Shade,
    /// Patting the air over the collar, where something is missing.
    Pat,
    /// The left wrist up before the chest, where a watch is.
    Watch,
    /// Hanging something up with both hands on a hook over there, and showing how.
    HangUp(Vec3),
    /// Both arms up and dancing.
    Dance,
    /// Hand in hand: the left one, or else the right one, is there.
    Take { left: bool, at: Vec3 },
}

/// What somebody of 1988 has with them. Their hands are where it is, unless they have to do something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// A radio with a handle, on the right shoulder.
    Radio,
    /// A beach ball under the right arm.
    Ball,
    /// An ice cream in the right hand.
    Cone,
    /// A towel over the left shoulder.
    Towel,
}

/// What a guest is doing.
#[derive(Clone, Copy, Debug)]
pub struct Manner {
    /// Where they stand, or the floor under their seat.
    feet: Vec3,
    /// The way they sit or stand; `0.0` looks along `-Z`.
    yaw: f32,
    bearing: Bearing,
    /// What the hat looks at, if anything.
    gaze: Option<Vec3>,
    /// How far the hat is turned and nodded, and the shoulders are turned.
    look: Vec2,
    shoulders: f32,
    act: Act,
    /// Where the right and the left hand are, in their own space, and how far each is turned about
    /// its arm.
    hands: [Vec3; 2],
    roll: f32,
    /// How high the hat is over where it sits, `0.0..=1.0`.
    lift: f32,
    /// How far the hat has got from its place into the raised hand, `0.0..=1.0`, and seconds since
    /// it has been there.
    aloft: f32,
    cheer: f32,
    /// Whether they jump for joy, and how much they do.
    hops: bool,
    hop: f32,
    /// Seconds they have been doing what they do.
    since: f32,
    /// Seconds, for the small movements of somebody who waits.
    time: f32,
    /// Whether somebody who has a seat is to get up, and how far they have, `0.0..=1.0`.
    rises: bool,
    risen: f32,
    /// Whether they may turn right round once they are up.
    turns: bool,
    /// How far they are to lean forward in a bow, and how far they do, in radians.
    bows: f32,
    bow: f32,
    /// How tall they are; a grown-up is `1.0`.
    size: f32,
    /// How far they look to the side before the shoulders come along, in radians.
    neck: f32,
    /// How much lower everything over the hips is when they sit, in metres.
    sits: f32,
    /// How far the hands that hang swing with the steps they take, in metres.
    swing: f32,
    /// What they have with them.
    holds: Option<Held>,
    /// How much further from the hips the hands hang, for whoever has something round them, in metres.
    clear: f32,
}

/// Where the parts of a guest are, in the room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Posture {
    /// Which body they are to be seen with: somebody who gets up changes it half way.
    pub bearing: Bearing,
    /// Coat, trousers, shoes and the left arm: their origin is on the floor.
    pub body: (Vec3, Quat),
    /// The hat: its origin is the middle of the brim.
    pub hat: (Vec3, Quat),
    /// The right arm from the shoulder down, and from the elbow; both hang along `-Y`.
    pub upper: (Vec3, Quat),
    /// See [`Self::upper`].
    pub fore: (Vec3, Quat),
    /// The middle of the right palm.
    pub palm: Vec3,
}

/// Where an arm is, in the room: see [`Posture::upper`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    /// From the shoulder down.
    pub upper: (Vec3, Quat),
    /// From the elbow down.
    pub fore: (Vec3, Quat),
    /// The middle of the palm.
    pub palm: Vec3,
}

impl Bearing {
    /// How much lower everything over the hips is than for somebody standing.
    fn drop(self) -> f32 {
        match self {
            Self::Standing => 0.0,
            Self::Seated => 0.44,
        }
    }

    /// Where the right hand rests, in their own space.
    fn rest(self) -> Vec3 {
        match self {
            Self::Standing => Vec3::new(0.03, 0.99, -0.21),
            Self::Seated => Vec3::new(0.12, 0.64, -0.30),
        }
    }
}

/// `value` on its way to `to`, the faster the further it has to go.
fn after(value: f32, to: f32, rate: f32, dt: f32) -> f32 {
    value + (to - value) * (1.0 - (-rate * dt).exp())
}

impl Manner {
    /// Somebody at `feet` who looks along `yaw`.
    pub fn new(feet: Vec3, yaw: f32, bearing: Bearing) -> Self {
        Self {
            feet,
            yaw,
            bearing,
            gaze: None,
            look: Vec2::ZERO,
            shoulders: 0.0,
            act: Act::Rest,
            hands: [bearing.rest(), mirrored(bearing.rest())],
            roll: 0.0,
            lift: 0.0,
            aloft: 0.0,
            cheer: 0.0,
            hops: false,
            hop: 0.0,
            since: 0.0,
            // Nobody waits in step with their neighbour.
            time: (feet.x * 3.7 + feet.z * 5.3).rem_euclid(20.0),
            rises: false,
            risen: 0.0,
            turns: false,
            bows: 0.0,
            bow: 0.0,
            size: 1.0,
            neck: NECK.0 * 0.5,
            sits: bearing.drop(),
            swing: 0.0,
            holds: None,
            clear: 0.0,
        }
    }

    /// The same guest without a head: they turn the whole of themselves to what they look at, and
    /// let their arms hang. Somebody can see how they sit, so they sit up on the seat.
    pub fn headless(mut self) -> Self {
        self.neck = 0.12;
        if self.bearing == Bearing::Seated {
            self.sits = PERCH;
        }
        self.act = Act::Hang;
        self
    }

    /// The same guest, `size` times as tall as a grown-up.
    pub fn sized(mut self, size: f32) -> Self {
        self.size = size.max(0.1);
        self
    }

    /// How tall they are; a grown-up is `1.0`.
    pub fn size(&self) -> f32 {
        self.size
    }

    /// The place on the floor that is theirs.
    pub fn feet(&self) -> Vec3 {
        self.feet
    }

    /// The floor under them. A child sits on the same seat as everybody, and its feet hang.
    fn base(&self) -> Vec3 {
        let sits = match self.bearing {
            Bearing::Seated => 1.0 - smooth(self.risen),
            Bearing::Standing => 0.0,
        };
        self.feet + Vec3::Y * (0.46 * (1.0 - self.size) * sits + self.jump())
    }

    /// Looks at `at` from now on, or ahead.
    pub fn watch(&mut self, at: Option<Vec3>) {
        self.gaze = at;
    }

    /// Lifts the hat, unless that is under way.
    pub fn tip(&mut self) {
        if !matches!(self.act, Act::Tip(_)) {
            (self.act, self.since) = (Act::Tip(0.0), 0.0);
        }
    }

    /// Does `act` from now on. A hat on its way up comes down first.
    pub fn act(&mut self, act: Act) {
        if !matches!(self.act, Act::Tip(_)) {
            if std::mem::discriminant(&self.act) != std::mem::discriminant(&act) {
                self.since = 0.0;
            }
            self.act = act;
        }
    }

    /// How far they have lifted what is on their head, `0.0..=1.0`.
    pub fn tipped(&self) -> f32 {
        self.lift
    }

    /// What they are doing.
    pub fn doing(&self) -> Act {
        self.act
    }

    /// Gets up, or sits down again.
    pub fn rise(&mut self, up: bool) {
        self.rises = up;
    }

    /// Lets somebody who gets up from a seat turn right round, or only as far as from a chair.
    pub fn turn_round(&mut self, on: bool) {
        self.turns = on;
    }

    /// Jumps up and down, or stops that.
    pub fn hop(&mut self, on: bool) {
        self.hops = on;
    }

    /// Bows by `angle` radians, or straightens up.
    pub fn bow(&mut self, angle: f32) {
        self.bows = angle;
    }

    /// How much lower everything over the hips is than for somebody on their feet.
    fn drop(&self) -> f32 {
        self.sits * (1.0 - smooth(self.risen))
    }

    /// Where the right hand rests, in their own space.
    fn rest(&self) -> Vec3 {
        let up = Bearing::Standing.rest();
        // The lap is higher for whoever sits higher.
        let lap = Vec3::Y * ((self.bearing.drop() - self.sits) * 0.6);
        (self.bearing.rest() + lap).lerp(up, smooth(self.risen))
    }

    /// Moves them `by` so much, as they are.
    pub fn shift(&mut self, by: Vec3) {
        self.feet += by;
    }

    /// Moves them to `feet`, looking along `yaw`.
    pub fn stand_at(&mut self, feet: Vec3, yaw: f32) {
        (self.feet, self.yaw) = (feet, yaw);
    }

    /// Where the middle of the brim is when the hat is on.
    fn crown(&self) -> Vec3 {
        Vec3::new(0.0, 1.66 - self.drop(), -0.03)
    }

    /// Where a hat would be if there were a head under it, in the room.
    pub fn head(&self) -> Vec3 {
        let turned = Quat::from_rotation_y(self.yaw + self.shoulders);
        self.base() + turned * self.crown() * self.size
    }

    /// Moves on by `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        let to = f32::from(u8::from(self.rises));
        self.risen += (to - self.risen).clamp(-dt / RISES, dt / RISES);
        self.bow = after(self.bow, self.bows, TURN, dt);
        let head = self.head();
        let to = self.gaze.map(|at| at - head).filter(|to| to.length() > 0.3);
        let (yaw, pitch) = to.map_or((0.0, 0.0), |to| {
            let turned = (-to.x).atan2(-to.z) - self.yaw;
            let turn = (turned + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            (turn, to.y.atan2(Vec2::new(to.x, to.z).length()))
        });
        let most = match self.bearing {
            Bearing::Standing => std::f32::consts::PI,
            Bearing::Seated if self.turns => 0.3 + (std::f32::consts::PI - 0.3) * self.risen,
            Bearing::Seated => 0.3 + 0.5 * self.risen,
        };
        let body = (yaw - yaw.clamp(-self.neck, self.neck)).clamp(-most, most);
        self.shoulders = after(self.shoulders, body, TURN * 0.6, dt);
        let neck = (yaw - self.shoulders).clamp(-NECK.0, NECK.0);
        self.look.x = after(self.look.x, neck, TURN, dt);
        self.look.y = after(self.look.y, pitch.clamp(-NECK.1, NECK.1), TURN, dt);

        self.gesture(dt);
    }

    fn shoulder(&self) -> Vec3 {
        Vec3::new(0.185, 1.375 - self.drop(), 0.0)
    }

    /// Where everything is now.
    pub fn posture(&self) -> Posture {
        let turned = Quat::from_rotation_y(self.yaw + self.shoulders);
        // A coat with nobody in it bows from the floor up.
        let turned = turned * Quat::from_rotation_x(-self.bow);
        let base = self.base();
        let place = |own: Vec3| base + turned * own * self.size;
        // Whoever gets up is lifted out of the one body, and has grown into the other.
        let (bearing, sunk) = match self.bearing {
            Bearing::Seated if self.risen > 0.5 => (Bearing::Standing, -self.drop()),
            Bearing::Seated => (Bearing::Seated, Bearing::Seated.drop() - self.drop()),
            Bearing::Standing => (Bearing::Standing, 0.0),
        };
        // Somebody breathes in there, if only just.
        let breath = (self.time * 1.5).sin() * 0.004;
        let nod = Quat::from_rotation_y(self.look.x) * Quat::from_rotation_x(self.look.y);
        let doff = Quat::from_rotation_x(-0.35 * self.lift);
        let hat =
            self.crown() + Vec3::Y * (breath + 0.2 * self.lift) + nod * Vec3::new(0.0, 0.0, -0.02);
        let arm = self.arm(1.0);
        let (hat, tilt) = self.hat_from(hat, nod * doff);
        Posture {
            bearing,
            body: (place(Vec3::Y * sunk), turned),
            hat: (place(hat), turned * tilt),
            upper: arm.upper,
            fore: arm.fore,
            palm: arm.palm,
        }
    }

    /// The left arm, which is no part of [`Posture`]: a [`Figure`] has it at rest.
    pub fn left(&self) -> Reach {
        self.arm(-1.0)
    }

    /// The arm on `side`, `1.0` for the right one.
    fn arm(&self, side: f32) -> Reach {
        let turned = Quat::from_rotation_y(self.yaw + self.shoulders);
        let turned = turned * Quat::from_rotation_x(-self.bow);
        let base = self.base();
        let place = |own: Vec3| base + turned * own * self.size;
        let breath = (self.time * 1.5).sin() * 0.004;
        let shoulder = self.shoulder();
        let own = |p: Vec3| if side > 0.0 { p } else { mirrored(p) };
        // Bent as a right arm, and put on the other side.
        let hand = self.hands[usize::from(side < 0.0)] + Vec3::Y * breath;
        let (elbow, palm) = bend(shoulder, own(hand));
        let (shoulder, elbow, palm) = (own(shoulder), own(elbow), own(palm));
        // The palm of the hand is towards `+Z` of its own, the outside of the sleeve towards `X`.
        let limb = |from: Vec3, to: Vec3, roll: f32| {
            let down = (to - from).normalize_or(Vec3::NEG_Y);
            let out = (Vec3::X - down * down.x).normalize_or(Vec3::Z);
            let axes = relic::glam::Mat3::from_cols(out, -down, out.cross(-down));
            turned * Quat::from_mat3(&axes) * Quat::from_rotation_y(roll)
        };
        Reach {
            upper: (place(shoulder), limb(shoulder, elbow, 0.0)),
            fore: (place(elbow), limb(elbow, palm, self.roll * side)),
            palm: place(palm),
        }
    }
}

/// The same place on the other side of somebody.
fn mirrored(p: Vec3) -> Vec3 {
    p * Vec3::new(-1.0, 1.0, 1.0)
}

/// The elbow of an arm from `shoulder` to `hand`, and how far the hand gets.
fn bend(shoulder: Vec3, hand: Vec3) -> (Vec3, Vec3) {
    let (a, b) = ARM;
    let to = hand - shoulder;
    let far = to.length().clamp((a - b).abs() + 0.02, (a + b) * 0.995);
    let way = to.normalize_or(Vec3::NEG_Y);
    // Elbows point down, back and a little out.
    let pole = Vec3::new(0.55, -0.8, 0.45);
    let side = (pole - way * pole.dot(way)).normalize_or(Vec3::X);
    let along = (a * a - b * b + far * far) / (2.0 * far);
    let off = (a * a - along * along).max(0.0).sqrt();
    (shoulder + way * along + side * off, shoulder + way * far)
}

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

#[cfg(test)]
mod tests;
