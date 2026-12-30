//! The guests of August 1988: what somebody came in, with nobody in it and nothing on top.
//!
//! [`Outfit`] says what they wear, [`Casual`] what they do, and [`Holiday`] draws all of them at
//! once. A [`Casual`] is a [`Manner`] with legs: it walks where it is told to, taps a foot to
//! music, sits, and can be turned upside down. Everything is pure state that a room or a ride
//! steps with its own `dt`.

pub mod aboard;
mod crowd;
#[cfg(test)]
mod tests;

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::model::summer::LEG;
use super::{Act, Bearing, Held, Manner, PERCH, Reach, after, smooth};
pub use crowd::Holiday;

/// What somebody has on above the waist. Colours are sRGB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Top {
    /// Thin and full, in two colours.
    Blouson { cloth: u32, trim: u32 },
    /// Short sleeves; with a second colour it has a collar and three stripes.
    Shirt { cloth: u32, trim: Option<u32> },
    /// The print of that summer, tinted.
    Print(u32),
    /// The same print down to the knee: no trousers go with it.
    Dress(u32),
    /// The jacket of somebody who works here, with a white shirt, a tie and white gloves.
    Uniform(u32),
}

/// What somebody has on below it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bottom {
    Trousers(u32),
    Shorts(u32),
    /// The dress is long enough.
    Nothing,
}

/// All of what somebody came in. The trainers are white if nothing else is said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outfit {
    /// Above the waist.
    pub top: Top,
    /// Below it.
    pub bottom: Bottom,
    /// White socks that stand up out of the shoes.
    pub socks: bool,
    /// White stockings up to the hip, with stripes of this colour.
    pub stockings: Option<u32>,
    /// A band round each wrist.
    pub bands: Option<u32>,
    /// Cotton gloves of this colour, so that whoever has short sleeves has hands to show things with.
    pub gloves: Option<u32>,
    /// Long sleeves to a shirt, instead of its short ones: without them gloves hang in the air.
    pub sleeves: Option<u32>,
    /// A swimming ring round the waist.
    pub ring: Option<u32>,
    /// What is under the jacket of a uniform; a white shirt if nothing is said.
    pub waistcoat: Option<u32>,
    /// What their shoes are of.
    pub shoes: u32,
    /// What they have with them, and its colour.
    pub holds: Option<(Held, u32)>,
}

/// How somebody is built, and how they stand. Nobody is like their neighbour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    /// How tall they are, how broad for that and how deep; everybody else is `1.0`.
    pub size: f32,
    pub wide: f32,
    pub deep: f32,
    /// How much of their weight is on one leg, `-1.0..=1.0`: the right one if it is more than nothing.
    pub leans: f32,
    /// How far they bend forward from the waist, in radians.
    pub stoops: f32,
}

impl Build {
    /// Somebody who is as people are.
    pub const PLAIN: Self = Self::new(1.0, 1.0, 1.0, 0.0, 0.0);

    /// Somebody who is not.
    pub const fn new(size: f32, wide: f32, deep: f32, leans: f32, stoops: f32) -> Self {
        Self {
            size,
            wide,
            deep,
            leans,
            stoops,
        }
    }
}

impl Outfit {
    /// Just these, with bare ankles that nobody can see.
    pub const fn new(top: Top, bottom: Bottom) -> Self {
        Self {
            top,
            bottom,
            socks: false,
            stockings: None,
            bands: None,
            gloves: None,
            sleeves: None,
            ring: None,
            waistcoat: None,
            shoes: 0xf4f1ea,
            holds: None,
        }
    }

    /// The same with socks.
    pub const fn socks(mut self) -> Self {
        self.socks = true;
        self
    }

    /// The same with long stockings that have stripes of this colour.
    pub const fn stockings(mut self, hex: u32) -> Self {
        self.stockings = Some(hex);
        self
    }

    /// The same with a band of this colour round each wrist.
    pub const fn bands(mut self, hex: u32) -> Self {
        self.bands = Some(hex);
        self
    }

    /// The same with gloves of this colour.
    pub const fn gloves(mut self, hex: u32) -> Self {
        self.gloves = Some(hex);
        self
    }

    /// The same with long sleeves of this colour.
    pub const fn sleeves(mut self, hex: u32) -> Self {
        self.sleeves = Some(hex);
        self
    }

    /// The same in shoes of this colour.
    pub const fn shoes(mut self, hex: u32) -> Self {
        self.shoes = hex;
        self
    }

    /// The same with something of this colour in their hands.
    pub const fn holds(mut self, what: Held, hex: u32) -> Self {
        self.holds = Some((what, hex));
        self
    }

    /// The same in a waistcoat of this colour under the jacket of a uniform.
    pub const fn waistcoat(mut self, hex: u32) -> Self {
        self.waistcoat = Some(hex);
        self
    }

    /// The same with a swimming ring of this colour.
    pub const fn ring(mut self, hex: u32) -> Self {
        self.ring = Some(hex);
        self
    }
}

/// How much further out the arms hang of somebody with a swimming ring, in metres.
const RING: f32 = 0.17;
/// How far a foot goes to either side of the hip in one step, in metres, and how high.
const STRIDE: (f32, f32) = (0.23, 0.075);
/// Seconds it takes to turn over onto the place where a head would be.
const TOPPLES: f32 = 1.1;
/// How high over the floor the collar is then: as high as a head.
const HEAD: f32 = 0.24;
/// How fast somebody spins there, in radians per second.
const SPINS: f32 = 5.2;

/// Where somebody is on the way to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Errand {
    /// Nowhere.
    Stands,
    /// There, so fast, and turned this way in the end.
    Goes { to: Vec3, pace: f32, yaw: f32 },
}

/// A guest of 1988, and what they do.
#[derive(Clone, Copy, Debug)]
pub struct Casual {
    /// Everything over the hips.
    pub manner: Manner,
    build: Build,
    errand: Errand,
    /// How far through a double step they are, in radians, and how much they walk, `0.0..=1.0`.
    stride: f32,
    walks: f32,
    /// Whether a foot taps, how much it does, and where in the beat it is.
    taps: bool,
    tap: f32,
    beat: f32,
    /// Whether they are to be upside down, how far they have got, and how far round they are.
    topples: bool,
    toppled: f32,
    spun: f32,
    /// Where the middle of them is and how they are turned, if something else says so: somebody in the
    /// air.
    flies: Option<(Vec3, Quat)>,
    /// How far they have got up onto their knees on a bench, `0.0..=1.0`.
    kneels: f32,
}

/// Where every part of somebody is for one picture.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pose {
    /// What goes round the body: its origin is on the floor under somebody standing.
    pub body: (Vec3, Quat),
    pub seated: bool,
    /// The right limb first.
    pub arms: [Reach; 2],
    pub thighs: [(Vec3, Quat); 2],
    pub shins: [(Vec3, Quat); 2],
    pub feet: [(Vec3, Quat); 2],
    /// Where what they have with them is.
    pub held: Option<(Held, Vec3, Quat)>,
    /// Whether the right hand has hold of a hat.
    pub grips: bool,
    /// Whether it points at something.
    pub points: bool,
    pub size: f32,
    /// How broad they are for that, and how deep.
    pub wide: f32,
    pub deep: f32,
}

/// How far a hip goes to the side over the leg that stands, in metres, and how far the shoulders come back
/// over it, in radians.
const EASE: (f32, f32) = (0.036, 0.062);
/// How far under a bench the feet would be of somebody who kneels on it, if they stood.
const KNEELS: f32 = 0.865 - LEG.0 - 0.055;
/// The middle of the waist, about which somebody bends.
const WAIST: Vec3 = Vec3::new(0.0, 0.96, 0.0);

impl Casual {
    /// Somebody at `feet` who looks along `yaw`; `0.0` is along `-Z`.
    pub fn new(feet: Vec3, yaw: f32, bearing: Bearing) -> Self {
        Self {
            manner: Manner::new(feet, yaw, bearing).headless(),
            build: Build::PLAIN,
            errand: Errand::Stands,
            stride: 0.0,
            walks: 0.0,
            taps: false,
            tap: 0.0,
            beat: 0.0,
            topples: false,
            toppled: 0.0,
            spun: 0.0,
            flies: None,
            kneels: 0.0,
        }
    }

    /// Somebody on their feet who can sit down later ([`Manner::rise`]).
    pub fn on_foot(feet: Vec3, yaw: f32) -> Self {
        let mut guest = Self::new(feet, yaw, Bearing::Seated);
        guest.manner.rises = true;
        guest.manner.risen = 1.0;
        guest.manner.turns = true;
        guest
    }

    /// The same guest, `size` times as tall as a grown-up.
    pub fn sized(mut self, size: f32) -> Self {
        self.manner = self.manner.sized(size);
        self
    }

    /// The same guest, built like this.
    pub fn built(mut self, build: Build) -> Self {
        self.build = build;
        self.sized(build.size)
    }

    /// The same guest with something in their hands.
    pub fn holding(mut self, what: Option<Held>) -> Self {
        self.manner.holds = what;
        self
    }

    /// The same guest with arms that hang clear of a swimming ring, if they have one.
    pub fn ringed(mut self, ring: bool) -> Self {
        self.manner.clear = if ring { RING } else { 0.0 };
        self
    }

    /// Walks to `to` at `pace` metres per second, and looks along `yaw` there.
    pub fn go(&mut self, to: Vec3, pace: f32, yaw: f32) {
        self.errand = Errand::Goes { to, pace, yaw };
    }

    /// Steps over to `at` without turning, and without anybody seeing how.
    pub fn slide(&mut self, at: Vec3) {
        let yaw = self.manner.yaw;
        let moved = at.distance(self.manner.feet());
        self.manner.stand_at(at, yaw);
        self.stride += moved * 6.0;
        self.walks = self.walks.max((moved * 40.0).min(0.35));
    }

    /// Sits down on a seat over the floor at `at`, looking along `yaw`.
    pub fn stand_and_sit(&mut self, at: Vec3, yaw: f32) {
        self.go(at, 0.9, yaw);
    }

    /// Once they are at their seat they sit down in it, and go up and down with it.
    pub fn settle(&mut self, at: Vec3, yaw: f32, dt: f32) {
        if self.there() {
            let turned = turn_to(self.manner.yaw, yaw, 3.0 * dt);
            self.manner.stand_at(at, turned);
            if arc(yaw - turned).abs() < 0.3 {
                self.manner.rise(false);
            }
        }
    }

    /// Gets up, and kneels on a bench that is `bench` high over the floor at `at`, looking along `yaw` out of its
    /// window.
    pub fn look_out(&mut self, at: Vec3, bench: f32, yaw: f32, dt: f32) {
        let near = (self.manner.feet() - at).with_y(0.0).length() < 0.35;
        self.kneels = (self.kneels + if near { dt / 1.1 } else { -dt / 1.1 }).clamp(0.0, 1.0);
        // Their hips are as high over the bench as a thigh is long.
        let at = at + Vec3::Y * (bench - KNEELS * self.manner.size()) * smooth(self.kneels);
        let feet = self.manner.feet();
        let next = feet.lerp(at, 1.0 - (-1.8 * dt).exp()).with_y(at.y);
        let turned = turn_to(self.manner.yaw, yaw, 1.6 * dt);
        self.manner.stand_at(next, turned);
        self.manner.rise(true);
    }

    /// Gets down from the bench again after [`Self::look_out`], and sits in the seat over the floor at `at`, looking
    /// along `yaw`.
    pub fn look_in(&mut self, at: Vec3, bench: f32, yaw: f32, dt: f32) {
        self.kneels = (self.kneels - dt / 1.1).max(0.0);
        let high = (bench - KNEELS * self.manner.size()) * smooth(self.kneels);
        let feet = self.manner.feet();
        let next = feet.lerp(at, 1.0 - (-1.8 * dt).exp()).with_y(at.y + high);
        let turned = turn_to(self.manner.yaw, yaw, 1.6 * dt);
        self.manner.stand_at(next, turned);
        self.manner.rise(self.kneels > 0.3 || arc(yaw - turned).abs() > 0.5);
    }

    /// Whether they are where they were sent.
    pub fn there(&self) -> bool {
        self.errand == Errand::Stands
    }

    /// Taps a foot to music, or stops that.
    pub fn tap(&mut self, on: bool) {
        self.taps = on;
    }

    /// Turns over onto the head they do not have and spins there, or gets up again.
    pub fn topple(&mut self, on: bool) {
        self.topples = on;
    }

    /// Has the middle of them `at` and all of them turned by `turn`, as a leap has it, or lets them stand
    /// where they are again.
    pub fn carried(&mut self, by: Option<(Vec3, Quat)>) {
        self.flies = by;
    }

    /// How far over they are, `0.0..=1.0`.
    pub fn toppled(&self) -> f32 {
        smooth(self.toppled)
    }

    /// Where a head would be, in the room.
    pub fn head(&self) -> Vec3 {
        let (turn, shift) = self.over();
        turn * self.manner.head() + shift
    }

    /// The floor under them and the turn of their body, for what hangs from it. Whoever sits has it
    /// lower.
    pub fn stands(&self) -> (Vec3, Quat) {
        self.pose().body
    }

    /// Which way they are turned.
    pub fn facing(&self) -> f32 {
        self.manner.yaw + self.manner.shoulders
    }

    /// Moves on by `dt` seconds; `beat` is how far the music is, in beats, for whoever taps to it.
    pub fn step(&mut self, dt: f32, beat: f32) {
        self.beat = beat;
        let mut walks = 0.0;
        if let Errand::Goes { to, pace, yaw } = self.errand {
            let feet = self.manner.feet();
            let way = to - feet;
            let flat = Vec3::new(way.x, 0.0, way.z);
            let far = way.length();
            if far < 0.012 {
                let turned = turn_to(self.manner.yaw, yaw, 3.4 * dt);
                self.manner.stand_at(to, turned);
                if arc(yaw - turned).abs() < 0.01 {
                    self.errand = Errand::Stands;
                }
            } else {
                let ahead = if flat.length() > 0.02 {
                    (-flat.x).atan2(-flat.z)
                } else {
                    self.manner.yaw
                };
                let off = arc(ahead - self.manner.yaw).abs();
                // Nobody walks sideways: they turn first.
                let ready = 1.0 - smooth((off - 0.35) / 0.9);
                let near = (far / 0.35).clamp(0.25, 1.0);
                let moved = (pace * ready * near * dt).min(far);
                let turned = turn_to(self.manner.yaw, ahead, 4.2 * dt);
                self.manner.stand_at(feet + way / far * moved, turned);
                walks = ready * near;
                self.stride += moved / (STRIDE.0 * 4.0 * self.manner.size()) * TAU;
            }
        }
        self.stride %= TAU;
        self.walks = after(self.walks, walks, 7.0, dt);
        self.manner.swing = if self.walks > 0.01 {
            0.17 * self.walks * self.stride.cos()
        } else {
            0.0
        };
        self.tap = after(self.tap, f32::from(u8::from(self.taps)), 3.0, dt);
        let to = f32::from(u8::from(self.topples));
        self.toppled += (to - self.toppled).clamp(-dt / TOPPLES, dt / TOPPLES);
        if self.toppled >= 1.0 {
            self.spun += SPINS * dt;
        } else if self.toppled > 0.0 && !self.topples {
            // On to the next whole turn on the way back up.
            let left = (TAU - self.spun % TAU) % TAU;
            self.spun += left.min(SPINS * dt);
        } else if self.toppled <= 0.0 {
            self.spun = 0.0;
        }
        self.manner.step(dt);
    }

    /// The turn and the shift that put somebody on their head, about the middle of them.
    fn over(&self) -> (Quat, Vec3) {
        if let Some((at, turn)) = self.flies {
            let middle = self.manner.feet() + Vec3::Y * (0.87 * self.manner.size());
            return (turn, at - turn * middle);
        }
        if self.toppled <= 0.0 {
            return (Quat::IDENTITY, Vec3::ZERO);
        }
        let k = smooth(self.toppled);
        let feet = self.manner.feet();
        let facing = Quat::from_rotation_y(self.facing());
        let turn = Quat::from_rotation_y(self.spun)
            * facing
            * Quat::from_rotation_x(PI * k)
            * facing.inverse();
        // The middle stays over their place, high enough for what is lowest.
        let size = self.manner.size();
        let middle = 0.87 * size;
        let high = middle + ((HEAD + 1.478 - 0.87) * size - middle) * k;
        let high = high + 0.10 * (PI * k).sin();
        let pivot = feet + Vec3::Y * middle;
        (turn, feet + Vec3::Y * high - turn * pivot)
    }

    /// Where everything is now.
    pub(super) fn pose(&self) -> Pose {
        let manner = &self.manner;
        let posture = manner.posture();
        let size = manner.size();
        let turned = posture.body.1;
        let drop = manner.drop();
        let sits = drop / PERCH;
        let Build { wide, deep, .. } = self.build;
        // The weight is on one leg while they stand, and on both as soon as they go or sit down.
        let stands = (1.0 - self.walks) * (1.0 - sits).max(0.0) * (1.0 - self.toppled());
        let leans = self.build.leans * stands;
        let aside = Vec3::X * EASE.0 * leans;
        let base = manner.base();
        // Up and down once with every step.
        let bob = 0.018 * self.walks * (self.stride * 2.0).cos();
        let lifted = base + Vec3::Y * bob * size;
        let place = |own: Vec3| base + turned * own * size;
        let limb = |from: Vec3, to: Vec3| {
            let down = (to - from).normalize_or(Vec3::NEG_Y);
            let out = (Vec3::X - down * down.x).normalize_or(Vec3::Z);
            let axes = relic::glam::Mat3::from_cols(out, -down, out.cross(-down));
            turned * Quat::from_mat3(&axes)
        };
        let mut thighs = [(Vec3::ZERO, Quat::IDENTITY); 2];
        let (mut shins, mut feet) = (thighs, thighs);
        for (i, side) in [1.0_f32, -1.0].into_iter().enumerate() {
            let hip = Vec3::new(side * 0.088 * wide, 0.865 - drop + bob, 0.02 * sits) + aside;
            // The other leg has nothing to do: it stands out and ahead, with a bend in the knee.
            let idle = (-leans * side).max(0.0);
            let phase = self.stride + if side > 0.0 { 0.0 } else { PI };
            let ahead = -STRIDE.0 * phase.cos() * self.walks;
            let up = STRIDE.1 * phase.sin().max(0.0) * self.walks;
            // The right foot taps, and the heel stays where it is.
            let taps = if side > 0.0 { self.tap } else { 0.0 };
            let toe = 0.42 * taps * (self.beat * TAU).cos().max(0.0);
            let heel = 0.55 * self.walks * (phase + 0.9).sin().max(0.0);
            let rest = Vec3::new(
                side * (0.105 * wide + 0.055 * idle),
                0.0,
                0.01 - 0.45 * sits - 0.115 * idle,
            );
            // Whoever is upside down holds the legs nearly together, one knee a little bent.
            let split = self.toppled() * side;
            let bent = split.abs() * if side > 0.0 { 0.03 } else { 0.13 };
            let foot = rest + Vec3::new(-0.035 * split, up + bent, ahead);
            let pitch = Quat::from_rotation_x(toe - heel);
            let out = Quat::from_rotation_y(-side * (0.13 + 0.24 * idle));
            // A foot goes round its heel or its toe, not round its ankle.
            let about = if toe > 0.0 {
                Vec3::Z * 0.05
            } else {
                Vec3::NEG_Z * 0.13
            };
            let stands = foot + about - pitch * about;
            let ankle = stands + pitch * Vec3::Y * 0.088;
            let (mut knee, mut end) = knee(hip, ankle, sits);
            let (mut stands, mut pitch) = (stands, pitch);
            let kneels = smooth(self.kneels);
            if kneels > 0.0 {
                // The thigh goes straight down, the shin back over the bench, and the toes hang over its edge.
                let on = Vec3::new(side * 0.115 * wide, hip.y - LEG.0 * 0.995, hip.z - 0.03);
                let back = on + Vec3::new(0.0, 0.012, LEG.1);
                (knee, end) = (knee.lerp(on, kneels), end.lerp(back, kneels));
                pitch = Quat::from_rotation_x(-2.85 * kneels) * pitch;
                stands = stands.lerp(back - pitch * Vec3::Y * 0.088, kneels);
            }
            thighs[i] = (place(hip), limb(hip, knee));
            shins[i] = (place(knee), limb(knee, end));
            feet[i] = (place(stands), turned * out * pitch);
        }
        let mut pose = Pose {
            body: (lifted - Vec3::Y * drop * size, turned),
            seated: sits > 0.5,
            arms: [
                Reach {
                    upper: posture.upper,
                    fore: posture.fore,
                    palm: posture.palm,
                },
                manner.left(),
            ],
            thighs,
            shins,
            feet,
            held: None,
            grips: matches!(manner.act, Act::Tip(_) | Act::Wave | Act::Toss),
            points: matches!(manner.act, Act::Point(_)),
            size,
            wide,
            deep,
        };
        for (arm, side) in pose.arms.iter_mut().zip([1.0_f32, -1.0]) {
            // A shoulder comes in and up with a raised arm, so that the sleeve still grows out of the
            // armhole and not out of the side.
            let up = (arm.upper.1 * Vec3::NEG_Y).y;
            let raised = smooth((up + 0.35) / 1.1);
            let shrug = turned * Vec3::new(-0.030 * side * raised, 0.010 * raised + bob, 0.0);
            // Broad shoulders are further apart.
            let out = turned * Vec3::X * (0.185 * side * (wide - 1.0));
            for part in [&mut arm.upper.0, &mut arm.fore.0, &mut arm.palm] {
                *part += (shrug + out) * size;
            }
        }
        // Everything over the waist comes back over the leg that stands, and bends.
        let bend = Quat::from_rotation_z(EASE.1 * leans)
            * Quat::from_rotation_x(-self.build.stoops * (1.0 - 0.6 * sits) * (1.0 - self.toppled()));
        if bend != Quat::IDENTITY || leans != 0.0 {
            let waist = place(WAIST - Vec3::Y * drop);
            let bend = turned * bend * turned.inverse();
            let aside = turned * aside * size;
            let sway = |part: &mut (Vec3, Quat)| {
                *part = (waist + bend * (part.0 - waist) + aside, bend * part.1);
            };
            sway(&mut pose.body);
            for arm in &mut pose.arms {
                sway(&mut arm.upper);
                sway(&mut arm.fore);
                arm.palm = waist + bend * (arm.palm - waist) + aside;
            }
        }
        pose.held = manner.holds.and_then(|what| {
            let (at, turn) = pose.body;
            // On the lap of whoever sits.
            let lap = |high: f32| Vec3::new(0.0, high, -0.27);
            let on = |own: Vec3| at + turn * own * size;
            let quarter = Quat::from_rotation_y(-FRAC_PI_2);
            Some(match what {
                Held::Radio if sits > 0.5 => {
                    (what, on(lap(0.98)), turn * Quat::from_rotation_y(std::f32::consts::PI))
                }
                Held::Radio => (what, on(Vec3::new(0.215 * wide, 1.545, -0.01)), turn * quarter),
                Held::Ball if sits > 0.5 => (what, on(lap(1.02)), turn),
                Held::Ball => (what, on(Vec3::new(0.235 * wide + 0.125, 1.04, -0.03)), turn),
                // It does not last until the tram goes.
                Held::Cone if sits > 0.0 => return None,
                Held::Cone => (what, pose.arms[0].palm, turned * Quat::from_rotation_x(-0.12)),
                Held::Towel => (what, at, turn),
            })
        });
        if self.toppled > 0.0 || self.flies.is_some() {
            let (turn, shift) = self.over();
            let put = |part: &mut (Vec3, Quat)| *part = (turn * part.0 + shift, turn * part.1);
            put(&mut pose.body);
            if let Some((_, at, turned)) = &mut pose.held {
                (*at, *turned) = (turn * *at + shift, turn * *turned);
            }
            for i in 0..2 {
                put(&mut pose.arms[i].upper);
                put(&mut pose.arms[i].fore);
                put(&mut pose.thighs[i]);
                put(&mut pose.shins[i]);
                put(&mut pose.feet[i]);
            }
        }
        pose
    }

    /// Does `act` from now on.
    pub fn act(&mut self, act: Act) {
        self.manner.act(act);
    }

    /// Turns to `at` from now on, or stands as they were put.
    pub fn watch(&mut self, at: Option<Vec3>) {
        self.manner.watch(at);
    }

    /// Where the middle of the right hand would be.
    pub fn palm(&self) -> Vec3 {
        let (turn, shift) = self.over();
        turn * self.manner.posture().palm + shift
    }
}

/// `angle` as one between half a turn to either side.
fn arc(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// `from` turned towards `to` by at most `most`, the short way round.
fn turn_to(from: f32, to: f32, most: f32) -> f32 {
    from + arc(to - from).clamp(-most, most)
}

/// The knee between `hip` and `ankle`, and how far the leg gets.
fn knee(hip: Vec3, ankle: Vec3, sits: f32) -> (Vec3, Vec3) {
    let (a, b) = LEG;
    let to = ankle - hip;
    let far = to.length().clamp(0.12, (a + b) * 0.998);
    let way = to.normalize_or(Vec3::NEG_Y);
    // Knees point ahead, and up for somebody who sits.
    let pole = Vec3::new(0.0, sits, -1.0);
    let side = (pole - way * pole.dot(way)).normalize_or(Vec3::NEG_Z);
    let along = (a * a - b * b + far * far) / (2.0 * far);
    let off = (a * a - along * along).max(0.0).sqrt();
    (hip + way * along + side * off, hip + way * far)
}
