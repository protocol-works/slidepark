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
mod model;

use relic::prelude::*;

pub use crowd::Crowd;
pub use model::{Detail, Dress, Figure, Hat, Style, hat};

/// Seconds it takes to lift a hat and put it back.
const TIP: f32 = 2.4;
/// Seconds it takes to get up out of a seat.
const RISES: f32 = 0.9;
/// How fast a hat turns after what it looks at, and an arm goes where it should, per second.
const TURN: f32 = 3.2;
const REACH: f32 = 4.0;
/// How far a hat turns to the side, and up and down, before the shoulders have to.
const NECK: (f32, f32) = (1.25, 0.6);
/// The two halves of an arm, to the wrist and to the middle of the palm.
const ARM: (f32, f32) = (0.29, 0.31);

/// How somebody is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bearing {
    /// On their feet.
    Standing,
    /// In a seat, whose cushion is 45 cm over the floor.
    Seated,
}

/// What somebody is doing with their right hand.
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
    /// Clapping: the right glove on the left.
    Clap,
    /// Holding something up to where their eyes would be, and pushing it up on the forehead there
    /// is none of: how one says "goggles" without a mouth.
    Peer,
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
    /// Where the right hand is, in their own space.
    hand: Vec3,
    /// How high the hat is over where it sits, `0.0..=1.0`.
    lift: f32,
    /// Seconds, for the small movements of somebody who waits.
    time: f32,
    /// Whether somebody who has a seat is to get up, and how far they have, `0.0..=1.0`.
    rises: bool,
    risen: f32,
    /// How far they are to lean forward in a bow, and how far they do, in radians.
    bows: f32,
    bow: f32,
    /// How tall they are; a grown-up is `1.0`.
    size: f32,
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
            hand: bearing.rest(),
            lift: 0.0,
            // Nobody waits in step with their neighbour.
            time: (feet.x * 3.7 + feet.z * 5.3).rem_euclid(20.0),
            rises: false,
            risen: 0.0,
            bows: 0.0,
            bow: 0.0,
            size: 1.0,
        }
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

    /// The floor under them. A child sits on the same seat as everybody, and its feet hang.
    fn base(&self) -> Vec3 {
        let sits = match self.bearing {
            Bearing::Seated => 1.0 - smooth(self.risen),
            Bearing::Standing => 0.0,
        };
        self.feet + Vec3::Y * (0.46 * (1.0 - self.size) * sits)
    }

    /// Looks at `at` from now on, or ahead.
    pub fn watch(&mut self, at: Option<Vec3>) {
        self.gaze = at;
    }

    /// Lifts the hat, unless that is under way.
    pub fn tip(&mut self) {
        if !matches!(self.act, Act::Tip(_)) {
            self.act = Act::Tip(0.0);
        }
    }

    /// Does `act` from now on. A hat on its way up comes down first.
    pub fn act(&mut self, act: Act) {
        if !matches!(self.act, Act::Tip(_)) {
            self.act = act;
        }
    }

    /// What they are doing.
    pub fn doing(&self) -> Act {
        self.act
    }

    /// Gets up, or sits down again.
    pub fn rise(&mut self, up: bool) {
        self.rises = up;
    }

    /// Bows by `angle` radians, or straightens up.
    pub fn bow(&mut self, angle: f32) {
        self.bows = angle;
    }

    /// How much lower everything over the hips is than for somebody on their feet.
    fn drop(&self) -> f32 {
        self.bearing.drop() * (1.0 - smooth(self.risen))
    }

    /// Where the right hand rests, in their own space.
    fn rest(&self) -> Vec3 {
        let up = Bearing::Standing.rest();
        (self.bearing.rest()).lerp(up, smooth(self.risen))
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
            Bearing::Seated => 0.3 + 0.5 * self.risen,
        };
        let body = (yaw - yaw.clamp(-NECK.0 * 0.5, NECK.0 * 0.5)).clamp(-most, most);
        self.shoulders = after(self.shoulders, body, TURN * 0.6, dt);
        let neck = (yaw - self.shoulders).clamp(-NECK.0, NECK.0);
        self.look.x = after(self.look.x, neck, TURN, dt);
        self.look.y = after(self.look.y, pitch.clamp(-NECK.1, NECK.1), TURN, dt);

        let own = Quat::from_rotation_y(-(self.yaw + self.shoulders));
        let toward = |at: Vec3| own * (at - self.base()) / self.size;
        let shoulder = self.shoulder();
        let (hand, lift) = match self.act {
            Act::Rest => (self.rest(), 0.0),
            Act::Tip(t) => {
                let k = t / TIP;
                // Up to the brim, up with it, a moment there, and back.
                let up = smooth((k - 0.22) / 0.2) * (1.0 - smooth((k - 0.62) / 0.2));
                let there = smooth(k / 0.2) * (1.0 - smooth((k - 0.84) / 0.16));
                let brim = self.crown() + Vec3::new(0.15, 0.01 + 0.2 * up, -0.05);
                (self.rest().lerp(brim, there), up)
            }
            Act::Point(at) => {
                let way = (toward(at) - shoulder).normalize_or(Vec3::NEG_Z);
                (shoulder + way * (ARM.0 + ARM.1) * 0.97, 0.0)
            }
            Act::Offer(at) => {
                let way = toward(at) - shoulder;
                let way = Vec3::new(way.x, 0.0, way.z).normalize_or(Vec3::NEG_Z);
                (shoulder + way * 0.46 - Vec3::Y * 0.22, 0.0)
            }
            Act::Clap => {
                // Nobody claps quite in time.
                let beat = 3.4 + 0.9 * (self.feet.x * 5.1 + self.feet.z * 2.3).sin();
                let apart = (self.time * beat * std::f32::consts::PI).sin().abs();
                let left = self.rest() * Vec3::new(-1.0, 1.0, 1.0);
                (left + Vec3::new(0.022 + 0.165 * apart, 0.05, 0.0), 0.0)
            }
            Act::Peer => {
                // Down over the eyes, a moment there, and up on the brow again.
                let up = smooth(0.5 + 0.9 * (self.time * 2.1).sin());
                let eyes = Vec3::new(0.07, -0.115 + 0.095 * up, -0.17);
                (self.crown() + eyes, 0.0)
            }
        };
        if let Act::Tip(t) = &mut self.act {
            // The hand and the hat go together, so they follow the clock, not each other.
            self.hand = self.hand.lerp(hand, (dt * 14.0).min(1.0));
            self.lift = lift;
            *t += dt;
            if *t >= TIP {
                self.act = Act::Rest;
            }
        } else {
            self.lift = after(self.lift, 0.0, REACH, dt);
            let rate = if self.act == Act::Clap { 26.0 } else { REACH };
            let k = 1.0 - (-rate * dt).exp();
            self.hand = self.hand.lerp(hand, k);
        }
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
        let shoulder = self.shoulder();
        let (elbow, palm) = bend(shoulder, self.hand + Vec3::Y * breath);
        // The back of the hand and the outside of the sleeve.
        let limb = |from: Vec3, to: Vec3| {
            let down = (to - from).normalize_or(Vec3::NEG_Y);
            let out = (Vec3::X - down * down.x).normalize_or(Vec3::Z);
            let axes = relic::glam::Mat3::from_cols(out, -down, out.cross(-down));
            turned * Quat::from_mat3(&axes)
        };
        Posture {
            bearing,
            body: (place(Vec3::Y * sunk), turned),
            hat: (place(hat), turned * nod * doff),
            upper: (place(shoulder), limb(shoulder, elbow)),
            fore: (place(elbow), limb(elbow, palm)),
            palm: place(palm),
        }
    }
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
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn wait(guest: &mut Manner, seconds: f32) {
        for _ in 0..(seconds / DT) as u32 {
            guest.step(DT);
        }
    }

    #[test]
    fn a_guest_looks_at_what_it_is_told_to() {
        for bearing in [Bearing::Standing, Bearing::Seated] {
            let mut guest = Manner::new(Vec3::new(1.0, 0.0, 2.0), 0.7, bearing);
            let ahead = Quat::from_rotation_y(0.7) * Vec3::NEG_Z;
            let at = guest.head() + ahead * 4.0 + Vec3::new(0.8, 0.6, 0.0);
            guest.watch(Some(at));
            wait(&mut guest, 4.0);
            let (hat, turn) = guest.posture().hat;
            let off = (turn * Vec3::NEG_Z).angle_between(at - hat);
            assert!(off < 0.12, "{bearing:?} looks {off} rad past it");
        }
    }

    #[test]
    fn a_hat_goes_up_and_comes_back_and_the_glove_goes_with_it() {
        let mut guest = Manner::new(Vec3::ZERO, 0.0, Bearing::Standing);
        wait(&mut guest, 1.0);
        let on = guest.posture().hat.0.y;
        guest.tip();
        wait(&mut guest, TIP * 0.52);
        let up = guest.posture();
        assert!(up.hat.0.y > on + 0.15);
        assert!(
            up.palm.distance(up.hat.0) < 0.24,
            "the glove holds the brim"
        );
        wait(&mut guest, TIP);
        assert_eq!(guest.doing(), Act::Rest);
        assert!((guest.posture().hat.0.y - on).abs() < 0.02);
    }

    #[test]
    fn whoever_gets_up_is_as_tall_as_anybody_and_nothing_jumps_on_the_way() {
        let mut guest = Manner::new(Vec3::ZERO, 0.0, Bearing::Seated);
        wait(&mut guest, 1.0);
        guest.rise(true);
        let mut last = guest.posture();
        for _ in 0..90 {
            guest.step(DT);
            let now = guest.posture();
            assert!(now.hat.0.distance(last.hat.0) < 0.03);
            assert!(now.palm.distance(last.palm) < 0.06);
            last = now;
        }
        assert_eq!(last.bearing, Bearing::Standing);
        assert!(last.body.0.length() < 1e-4, "their shoes are on the floor");
        assert!((guest.head().y - 1.66).abs() < 1e-4);
    }

    #[test]
    fn gloves_that_clap_meet() {
        let mut guest = Manner::new(Vec3::ZERO, 0.0, Bearing::Standing);
        guest.act(Act::Clap);
        wait(&mut guest, 1.0);
        let left = guest.rest() * Vec3::new(-1.0, 1.0, 1.0);
        let apart = (0..120).map(|_| {
            guest.step(DT);
            (guest.posture().palm - left).x
        });
        let (low, high) = apart.fold((f32::MAX, 0.0_f32), |(l, h), x| (l.min(x), h.max(x)));
        assert!(low < 0.07 && high > 0.12, "{low}..{high}");
    }

    #[test]
    fn a_child_is_smaller_and_sits_as_high_as_anybody() {
        let size = Style::Child.size();
        let child = Manner::new(Vec3::ZERO, 0.0, Bearing::Seated).sized(size);
        let tall = Manner::new(Vec3::ZERO, 0.0, Bearing::Seated);
        assert!(child.head().y < tall.head().y - 0.1);
        // Its shoes hang over the floor, the seat of its trousers is on the cushion.
        let body = child.posture().body.0.y;
        assert!(body > 0.1 && (body + 0.52 * size - 0.52).abs() < 0.03);
        let up = Manner::new(Vec3::ZERO, 0.0, Bearing::Standing).sized(size);
        assert!((up.head().y - 1.66 * size).abs() < 1e-4);
        assert!(up.posture().body.0.length() < 1e-4);
    }

    #[test]
    fn a_guest_that_peers_has_a_glove_where_goggles_go() {
        let mut guest = Manner::new(Vec3::ZERO, 0.0, Bearing::Standing);
        guest.act(Act::Peer);
        wait(&mut guest, 2.0);
        let palms = (0..180).map(|_| {
            guest.step(DT);
            guest.posture().palm - guest.head()
        });
        let (low, high) = palms.fold((f32::MAX, f32::MIN), |(l, h), p| {
            assert!(p.z < -0.05 && p.length() < 0.3, "{p}");
            (l.min(p.y), h.max(p.y))
        });
        assert!(low < -0.07 && high > -0.05, "{low}..{high}");
    }

    #[test]
    fn an_arm_never_comes_apart() {
        let shoulder = Vec3::new(0.18, 1.4, 0.0);
        for k in 0..200 {
            let a = k as f32 * 0.37;
            let hand = shoulder + Vec3::new(a.cos(), (a * 1.7).sin(), a.sin()) * (k as f32 * 0.01);
            let (elbow, palm) = bend(shoulder, hand);
            assert!((elbow.distance(shoulder) - ARM.0).abs() < 1e-3);
            assert!((elbow.distance(palm) - ARM.1).abs() < 1e-3);
        }
    }

    #[test]
    fn a_point_goes_the_right_way() {
        let mut guest = Manner::new(Vec3::ZERO, 0.0, Bearing::Standing);
        let at = Vec3::new(3.0, 4.0, -6.0);
        guest.watch(Some(at));
        guest.act(Act::Point(at));
        wait(&mut guest, 4.0);
        let posture = guest.posture();
        let arm = posture.palm - posture.upper.0;
        assert!(arm.angle_between(at - posture.upper.0) < 0.1);
    }
}
