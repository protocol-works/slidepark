//! How the whale swims: where every bone is at a given moment. A pure function of that
//! [`Moment`], so a still, a film and the game all show the same whale; what she is about and how
//! she gets from one moment to the next is in [`super::errand`].

use std::f32::consts::{PI, TAU};

use relic::core::glam::Mat3;
use relic::prelude::*;

use super::body::{self, EYE, FLIPPER, GROWN, LENGTH, SHOULDER, STUMP};
use super::kit::smooth;
use super::lids;
use super::way::{self, Way};
use crate::interact::spec::Pose3;

/// Bones down the spine.
pub const SPINE: usize = 18;
/// First of the three bones of the right flipper; the left one's follow.
pub const FLIPPERS: usize = SPINE;
/// First of the two bones of the right fluke; the left one's follow.
const FLUKES: usize = FLIPPERS + 6;
/// The pallet's.
pub const PALLET: usize = FLUKES + 4;
/// The right eyeball's; the left one's follows.
pub const EYES: usize = PALLET + 1;
/// The first of the two trolleys that she hung from in 1988, over her shoulders; the other is over
/// her tail.
pub const TROLLEYS: usize = EYES + 2;
/// Where along her each of them is, and how high over her in her own space.
pub const HUNG: [f32; 2] = [0.262, 0.700];
pub const ABOVE: f32 = 3.0;
/// The right eye's upper lid; the left one's follows.
pub const LIDS: usize = TROLLEYS + 2;
/// All of them.
pub const BONES: usize = LIDS + 2;

/// Loose ends: torn film, strap tails, cut cables.
pub const ENDS: usize = 12;
/// Bones down each.
pub const LINKS: usize = 5;

/// Metres per second.
pub const SPEED: f32 = 1.28;
/// Tail beats per second.
pub const BEAT: f32 = 0.170;
/// Where on its round it is at time zero.
const START: f32 = 0.195;
/// How much of the bend of its way its body takes up, on its round and on the way along the deck,
/// where its tail has no room to swing out.
const BEND: f32 = 0.70;
const FOLLOWS: f32 = 0.95;
/// How much of its stroke is left there: the tail comes by over the rail and under the beams.
const GENTLE: f32 = 0.45;
/// The spine bone at its middle.
const HEART: usize = 7;
/// How far under its axis the pallet's deck hangs.
pub const DROP: f32 = 2.50;
/// Beside the deck: how far it turns its head to it, nods and looks down at it, and how far it
/// rolls the pallet towards it, radians.
const TURNS: f32 = 1.0;
const NODS: f32 = 0.20;
const LOOKS: f32 = 0.20;
const SHOWS: f32 = 0.12;
/// Which way the right flipper points when it is laid back for speed.
const BACK: Vec3 = Vec3::new(0.45, -0.22, 0.866);

/// How the right flipper is held where there is no room for it as it glides.
#[derive(Clone, Copy)]
struct Held {
    way: Vec3,
    /// How far it is rolled about its length, so that its outer edge is up.
    roll: f32,
    /// How deep its root goes into her side, or its end would stand off her like a lid.
    sunk: f32,
}

/// On the way in, over the rail of the deck.
const OVER: Held = Held {
    way: Vec3::new(0.911, 0.62, 0.97),
    roll: 0.775,
    sunk: 0.10,
};
/// Beside the deck, over the heads of those on it.
const RAISED: Held = Held {
    way: Vec3::new(0.669, 0.49, 0.80),
    roll: 1.004,
    sunk: 0.10,
};
/// Along her side in the turn after it, close to the near wall.
const FOLDED: Held = Held {
    way: Vec3::new(0.22, 0.35, 0.97),
    roll: 1.20,
    sunk: 0.25,
};
/// How far its root then slides back through the collar.
const SLIDES: f32 = 0.40;

impl Held {
    fn towards(self, to: Self, k: f32) -> Self {
        Self {
            way: (self.way.normalize_or_zero())
                .lerp(to.way.normalize_or_zero(), k)
                .normalize_or(to.way),
            roll: self.roll + (to.roll - self.roll) * k,
            sunk: self.sunk + (to.sunk - self.sunk) * k,
        }
    }
}

/// How low the tips of its flippers come, or a little lower as they bend.
const HEADROOM: f32 = 3.05;
/// Where along it the pallet hangs.
pub const PALLET_S: f32 = 0.425;

/// `s` of spine bone `i`.
pub fn station(i: usize) -> f32 {
    STUMP * i as f32 / (SPINE - 1) as f32
}

/// The bone's place in the whale's own space.
pub fn bind(bone: usize) -> Vec3 {
    let mirror = |p: Vec3, left: bool| if left { p.with_x(-p.x) } else { p };
    if bone < SPINE {
        axis(station(bone))
    } else if bone < FLUKES {
        let (side, link) = ((bone - FLIPPERS) / 3, (bone - FLIPPERS) % 3);
        let p = body::skin(SHOULDER.0, SHOULDER.1)
            + body::flipper_way() * (FLIPPER * [0.0, 0.36, 0.68][link])
            + Vec3::Z * ([0.0, 0.05, 0.16][link] * GROWN);
        mirror(p, side == 1)
    } else if bone < PALLET {
        let (side, link) = ((bone - FLUKES) / 2, (bone - FLUKES) % 2);
        mirror(
            [Vec3::new(0.0, 0.0, 3.95), Vec3::new(0.75, 0.0, 4.35)][link] * GROWN,
            side == 1,
        )
    } else if bone == PALLET {
        axis(PALLET_S) - Vec3::Y * DROP
    } else if (TROLLEYS..LIDS).contains(&bone) {
        axis(HUNG[bone - TROLLEYS]) + Vec3::Y * ABOVE
    } else {
        // An eye, or its lid, which turns about the same point.
        let (at, out) = body::eye(1.0);
        mirror(
            at - out * (0.012 * GROWN),
            bone == EYES + 1 || bone == LIDS + 1,
        )
    }
}

fn axis(s: f32) -> Vec3 {
    Vec3::Z * ((s - 0.5) * LENGTH)
}

/// The bones a point of the body at `s` follows, in a smooth blend of three.
pub fn along(s: f32) -> ([u16; 4], [f32; 4]) {
    let f = (s / STUMP * (SPINE - 1) as f32).clamp(0.0, (SPINE - 1) as f32);
    let i = f.round();
    let d = f - i;
    let w = [
        0.5 * (0.5 - d).powi(2),
        0.75 - d * d,
        0.5 * (0.5 + d).powi(2),
    ];
    let at = |k: f32| k.clamp(0.0, (SPINE - 1) as f32) as u16;
    (
        [at(i - 1.0), at(i), at(i + 1.0), 0],
        [w[0], w[1], w[2], 0.0],
    )
}

/// The bones a point of a flipper follows.
pub fn flipper(p: Vec3) -> ([u16; 4], [f32; 4]) {
    let side = if p.x < 0.0 { 3 } else { 0 };
    let root = bind(FLIPPERS + side);
    let way = body::flipper_way();
    let way = if side == 3 { way.with_x(-way.x) } else { way };
    let t = ((p - root).dot(way) / FLIPPER).clamp(0.0, 1.0);
    let k1 = smooth(0.18, 0.52, t);
    let k2 = smooth(0.50, 0.86, t);
    let b = (FLIPPERS + side) as u16;
    (
        [b, b + 1, b + 2, 0],
        [1.0 - k1, k1 * (1.0 - k2), k1 * k2, 0.0],
    )
}

/// The bones a point of a fluke follows: the spine's end, then its own two.
pub fn fluke(p: Vec3) -> ([u16; 4], [f32; 4]) {
    let side = if p.x < 0.0 { 2 } else { 0 };
    let b = (FLUKES + side) as u16;
    let p = p / GROWN;
    let k = smooth(0.35, 1.15, p.x.abs());
    let root = smooth(3.80, 4.05, p.z);
    (
        [SPINE as u16 - 1, b, b + 1, 0],
        [1.0 - root, root * (1.0 - k), root * k, 0.0],
    )
}

/// A loose end: where it is fixed on the body and how it hangs.
#[derive(Clone, Copy, Debug)]
pub struct End {
    /// `(s, a)` of where it is fixed.
    pub root: (f32, f32),
    /// Metres off the skin there.
    pub off: f32,
    /// Metres from one bone to the next.
    pub link: f32,
    /// How heavily it hangs: `0.0` streams behind like film, `1.0` hangs like chain.
    pub weight: f32,
    /// How far it flutters, radians.
    pub flutter: f32,
}

const fn end(root: (f32, f32), off: f32, link: f32, weight: f32, flutter: f32) -> End {
    End {
        root,
        off,
        link,
        weight,
        flutter,
    }
}

/// Every loose end: film first, then strap tails, then cut cables.
pub const LOOSE: [End; ENDS] = [
    end((0.610, 0.55), 0.030, 0.66, 0.16, 0.34),
    end((0.625, 1.60), 0.030, 0.52, 0.24, 0.40),
    end((0.605, 2.70), 0.030, 0.46, 0.42, 0.30),
    end((0.620, 4.10), 0.030, 0.58, 0.26, 0.38),
    end((0.600, 5.50), 0.030, 0.48, 0.18, 0.42),
    end((0.520, 5.05), 0.034, 0.40, 0.20, 0.36),
    end((0.405, 1.15), 0.034, 0.32, 0.22, 0.40),
    end((0.575, 1.35), 0.050, 0.17, 0.62, 0.14),
    end((0.372, 5.00), 0.050, 0.20, 0.66, 0.13),
    end((0.478, 1.25), 0.050, 0.15, 0.62, 0.15),
    end((HUNG[0], 0.02), 0.120, 0.16, 0.55, 0.05),
    end((HUNG[1], 0.02), 0.110, 0.19, 0.55, 0.06),
];

/// Where every bone is.
#[derive(Clone, Copy)]
pub struct Pose {
    /// The body's bones, in the order of [`bind`].
    pub bones: [Pose3; BONES],
    /// The loose ends' bones, [`LINKS`] to each.
    pub ends: [[Pose3; LINKS]; ENDS],
}

/// All there is to know of her at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// How far round she is, in laps.
    pub lap: f32,
    /// On her round at `0.0`, on the way along the deck at `1.0`.
    pub aside: f32,
    /// Swimming at `0.0`, lying still at `1.0`.
    pub calm: f32,
    /// How fast she goes, against her usual [`SPEED`].
    pub haste: f32,
    /// How far she is through a stroke of the tail, and through something half as quick.
    pub beat: f32,
    pub slow: f32,
    /// Seconds, for what flutters.
    pub time: f32,
    /// How far the pallet hangs from where it does at rest, in the hall.
    pub swing: Vec3,
}

impl Default for Moment {
    fn default() -> Self {
        Self {
            lap: START,
            aside: 0.0,
            calm: 0.0,
            haste: 1.0,
            beat: 0.0,
            slow: 0.0,
            time: 0.0,
            swing: Vec3::ZERO,
        }
    }
}

impl Moment {
    /// How near she is to the deck, on the way along it.
    fn beside(&self) -> f32 {
        self.aside * smooth(0.26, 0.41, self.lap) * smooth(0.96, 0.86, self.lap)
    }
}

/// Her way near where she is, as the directions it has from bone to bone: so many behind her
/// heart's, so many before it.
struct Track {
    on: [Vec3; BEHIND + BEFORE + 1],
}

const BEHIND: usize = 12;
const BEFORE: usize = 9;
/// Metres from one bone of the spine to the next.
const GAP: f32 = STUMP * LENGTH / (SPINE - 1) as f32;

impl Track {
    fn new(way: Way, lap: f32) -> Self {
        let here = way.slope(lap).normalize_or(Vec3::NEG_Z);
        let mut on = [here; BEHIND + BEFORE + 1];
        let mut at = lap;
        for on in &mut on[BEHIND + 1..] {
            at = way.on(at, GAP);
            *on = way.slope(at).normalize_or(here);
        }
        at = lap;
        for on in on[..BEHIND].iter_mut().rev() {
            at = way.on(at, -GAP);
            *on = way.slope(at).normalize_or(here);
        }
        Self { on }
    }

    /// The way it goes so many `metres` on from her heart.
    fn on(&self, metres: f32) -> Vec3 {
        let f = (metres / GAP + BEHIND as f32).clamp(0.0, (BEHIND + BEFORE) as f32 - 1e-3);
        let i = f as usize;
        self.on[i].lerp(self.on[i + 1], f - i as f32)
    }
}

/// Where every bone is at the moment `now`. `greet` is how far it is through an answering roll,
/// `0.0..=1.0`; both ends are its plain swimming.
pub fn pose(now: &Moment, greet: f32) -> Pose {
    let (beat, slow) = (now.beat * TAU, now.slow * TAU);
    let (calm, beside) = (now.calm, now.beside());
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let mut pose = Pose {
        bones: [still; BONES],
        ends: [[still; LINKS]; ENDS],
    };
    let way = Way(now.aside);
    let track = Track::new(way, now.lap);
    // She goes on breathing where she lies.
    let high = calm * 0.034 * (slow * 2.0).sin();
    let (heart, on) = (way.at(now.lap) + Vec3::Y * high, track.on(0.0));
    // Beside the deck there is no room to roll over.
    let hello = (greet.clamp(0.0, 1.0) * PI).sin().powi(2) * (1.0 - beside) * (1.0 - calm);

    // The middle line: each part looks some of the way round the bend. Lying still she is
    // straighter, and turns her head to the deck and whoever is on it.
    let head = |i: usize| {
        ((HEART as f32 - i as f32) / HEART as f32)
            .max(0.0)
            .powf(0.8)
            * calm
    };
    let look = |i: usize| {
        let ahead = (HEART as f32 - i as f32) * GAP;
        let bend = (BEND + (FOLLOWS - BEND) * now.aside) * (1.0 - 0.6 * calm);
        let way = on.lerp(track.on(ahead), bend).normalize_or(on);
        let way = way - Vec3::Y * (NODS * head(i));
        (Quat::from_rotation_y(-TURNS * head(i)) * way).normalize_or(on)
    };
    let mut line = [(heart, on); SPINE];
    for i in (0..HEART).rev() {
        let on = look(i);
        line[i] = (line[i + 1].0 + (on + line[i + 1].1) * (GAP * 0.5), on);
    }
    for i in HEART + 1..SPINE {
        let on = look(i);
        line[i] = (line[i - 1].0 - (on + line[i - 1].1) * (GAP * 0.5), on);
    }

    let gentle = 1.0 - (1.0 - GENTLE) * beside;
    let strength = (0.75 + 0.25 * now.haste.min(1.6)) * (1.0 - 0.80 * calm) * gentle + 0.55 * hello;
    for (i, (place, on)) in line.into_iter().enumerate() {
        let s = station(i);
        let ahead = (HEART as f32 - i as f32) * GAP;
        // It leans into the turn, the tail a moment after the head.
        let (before, after) = (track.on(ahead * 0.6 - 2.0), track.on(ahead * 0.6 + 2.0));
        let side = on.cross(Vec3::Y).normalize_or(Vec3::X);
        let turning = (after - before).dot(side) / 4.0;
        // Beside the deck she shows it her belly and what hangs there, and looks down at it.
        let shows = SHOWS * calm * smooth(0.24, 0.36, s) * smooth(0.72, 0.50, s);
        let lean = turning * 2.7 * (1.0 - 0.7 * beside)
            + 0.035 * (1.0 - 0.5 * calm) * (slow + 1.0).sin()
            + hello * 0.75 * (1.0 - 0.25 * s)
            + LOOKS * head(i)
            - shows;
        let up = side.cross(on);
        let (sin, cos) = lean.sin_cos();
        let top = up * cos + side * sin;
        let (lift, slope) = wave(s, beat, strength);
        let ahead = (on + top * slope).normalize_or(on);
        pose.bones[i] = Pose3::new(place + top * lift, turn(ahead, top));
    }

    fins(&mut pose, (beat, slow), hello, now);
    hang(&mut pose, now);
    for (k, end) in LOOSE.iter().enumerate() {
        stream(&mut pose, k, end, now);
    }
    for side in 0..2 {
        let head = pose.frame(EYE.0);
        let at = head.position + head.rotation * (bind(EYES + side) - axis(EYE.0));
        pose.bones[EYES + side] = Pose3::new(at, head.rotation);
        let open = lids::open(1.0 - 2.0 * side as f32, now);
        pose.bones[LIDS + side] = Pose3::new(at, head.rotation * open);
    }
    for (k, s) in HUNG.into_iter().enumerate() {
        let lap = way.on(now.lap, (station(HEART) - s) * LENGTH);
        let (along, at) = (way.slope(lap), way::rail(way.at(lap)));
        let ahead = along.with_y(0.0).normalize_or(Vec3::NEG_Z);
        pose.bones[TROLLEYS + k] = Pose3::new(at, turn(ahead, Vec3::Y));
    }
    pose
}

fn fins(pose: &mut Pose, (beat, slow): (f32, f32), hello: f32, now: &Moment) {
    let shoulder = pose.frame(SHOULDER.0);
    let calm = now.calm;
    let held = OVER
        .towards(FOLDED, smooth(0.58, 0.68, now.lap))
        .towards(RAISED, calm);
    for side in 0..2 {
        let sign = if side == 0 { 1.0 } else { -1.0 };
        // Held out to glide, sculling a little, each in its own time.
        let scull = (0.10 - 0.05 * calm) * (slow + 0.9 * side as f32).sin() + 0.16 * hello;
        let twist = 0.07 * (slow + 1.2 + 0.9 * side as f32).cos();
        let way = body::flipper_way();
        // Going fast she lays them back; beside the deck the one over it is held up, so that one
        // can stand under it.
        let swept = smooth(1.2, 2.2, now.haste) * 0.35;
        let mut laid = Quat::IDENTITY.slerp(Quat::from_rotation_arc(way, BACK), swept);
        if side == 0 {
            let raised =
                Quat::from_rotation_arc(way, held.way) * Quat::from_axis_angle(way, held.roll);
            laid = laid.slerp(raised, now.beside());
        } else {
            laid = Quat::from_xyzw(laid.x, -laid.y, -laid.z, laid.w);
        }
        let mut turned = shoulder.rotation
            * Quat::from_rotation_z(scull * sign)
            * Quat::from_rotation_x(twist)
            * laid;
        let first = FLIPPERS + side * 3;
        let mut at = shoulder.position + shoulder.rotation * (bind(first) - axis(SHOULDER.0));
        if side == 0 {
            let into = held.way * SLIDES + Vec3::new(0.97, -0.243, 0.0) * held.sunk;
            at -= shoulder.rotation * into * now.beside();
        }
        // In a turn the inner one would sweep the floor: it is held up, over people's heads.
        let down = (turned * way.with_x(way.x * sign))
            .y
            .clamp(-1.0, 1.0)
            .asin();
        let least = ((HEADROOM - at.y) / (FLIPPER + 0.4))
            .clamp(-1.0, 1.0)
            .asin();
        let short = least - down;
        let held = 0.5 * (short + short.hypot(0.10)) * 1.25;
        turned = shoulder.rotation
            * Quat::from_rotation_z(held * sign)
            * shoulder.rotation.inverse()
            * turned;
        for link in 0..3 {
            if link > 0 {
                at += turned * (bind(first + link) - bind(first + link - 1));
                let lag = 0.13
                    * (1.0 - 0.5 * calm)
                    * (slow + 0.9 * side as f32 - 0.8 * link as f32).sin();
                turned *= Quat::from_rotation_z(lag * sign);
            }
            pose.bones[first + link] = Pose3::new(at, turned);
        }
    }
    // The flukes trail the stroke: they feather while the tail moves and flip at its ends.
    let tail = pose.bones[SPINE - 1];
    let phase = beat - TAU / 1.12;
    let hard = 1.0 - 0.75 * calm;
    let feather = 0.36 * hard * (phase - 0.15).cos();
    for side in 0..2 {
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let first = FLUKES + side * 2;
        let turned = tail.rotation * Quat::from_rotation_x(-feather);
        let at = tail.position + tail.rotation * (bind(first) - axis(STUMP));
        pose.bones[first] = Pose3::new(at, turned);
        let flex = -0.26 * hard * (phase - 0.35).cos();
        let at = at + turned * (bind(first + 1) - bind(first));
        let turned = turned
            * Quat::from_rotation_z(flex * sign)
            * Quat::from_rotation_x(-0.10 * hard * (phase - 0.5).cos());
        pose.bones[first + 1] = Pose3::new(at, turned);
    }
}

/// How far the wave of the stroke lifts the spine at `s`, and its slope towards the head.
fn wave(s: f32, beat: f32, strength: f32) -> (f32, f32) {
    let swell = |s: f32| {
        let k = ((s - 0.16) / 0.84).max(0.0);
        let nod = ((0.16 - s) / 0.16).max(0.0);
        (0.04 + 0.92 * k * k * (0.35 + 0.65 * k) + 0.05 * nod) * strength
    };
    let h = |s: f32| swell(s) * (beat - TAU * s / 1.12).sin();
    (h(s), -(h(s + 0.01) - h(s - 0.01)) / (0.02 * LENGTH))
}

/// The turn that faces `-Z` along `ahead` with `+Y` near `top`.
fn turn(ahead: Vec3, top: Vec3) -> Quat {
    let right = ahead.cross(top).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(right, right.cross(ahead), -ahead))
}

/// The pallet swings under the belly on its two straps, a little behind the body's roll.
fn hang(pose: &mut Pose, now: &Moment) {
    let (time, air) = (now.time, 1.0 - 0.75 * now.calm);
    let body = pose.frame(PALLET_S);
    let down = (body.rotation * Vec3::NEG_Y)
        .lerp(Vec3::NEG_Y, 0.70 - 0.30 * now.calm)
        .normalize_or(Vec3::NEG_Y);
    let ahead = body.rotation * Vec3::NEG_Z;
    let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
    let sway = side * (0.045 * (time * 1.71).sin() + 0.02 * (time * 2.9).sin())
        + ahead * (0.035 * (time * 1.43 + 1.0).sin() - 0.05);
    let down = (down + sway * air + now.swing.with_y(0.0) / DROP).normalize_or(down);
    let turned = turn((ahead - down * ahead.dot(down)).normalize_or(ahead), -down);
    let yaw = Quat::from_axis_angle(down, 0.05 * air * (time * 0.83).sin());
    let at = body.position + down * DROP + Vec3::Y * now.swing.y;
    pose.bones[PALLET] = Pose3::new(at, yaw * turned);
}

/// Loose end `k` trails from its place on the skin, or hangs there when she lies still.
fn stream(pose: &mut Pose, k: usize, end: &End, now: &Moment) {
    let time = now.time;
    let weight = end.weight + (0.80 - end.weight).max(0.0) * now.calm;
    let flutter = end.flutter * (1.0 - 0.7 * now.calm);
    let (s, a) = end.root;
    let body = pose.frame(s);
    let local = body::skin(s, a) + body::normal(s, a) * end.off;
    let out = body.rotation * body::normal(s, a);
    let behind = body.rotation * Vec3::Z;
    let across = (body.rotation * Vec3::NEG_Z)
        .cross(out)
        .normalize_or(Vec3::X);
    let mut at = body.position + body.rotation * (local - axis(s));
    // Straight down the skin for what is heavy, straight back for what is not.
    let down = (Vec3::NEG_Y - out * Vec3::NEG_Y.dot(out)).normalize_or(behind);
    let mut last = behind.lerp(down, weight).normalize_or(behind);
    for link in 0..LINKS {
        let far = (link as f32 + 1.0) / LINKS as f32;
        let own = k as f32 * 2.4;
        let phase = time * (5.1 + 0.37 * k as f32) - link as f32 * 0.95 + own;
        let flap = flutter * far * (phase.sin() + 0.45 * (phase * 0.43 + own).sin());
        let veer = flutter * 0.45 * far * (time * 2.3 - link as f32 * 0.6 + own * 1.7).sin();
        // Behind it, down by its weight, off the skin, and to and fro.
        let light = 1.0 - weight;
        let way = behind * (light + 0.12)
            + Vec3::NEG_Y * (weight * (0.7 + 0.8 * far))
            + out * (0.22 * light + flap)
            + across * veer;
        // It lies on the body rather than going through it.
        let way = way + out * (0.03 - way.dot(out)).max(0.0) * (1.0 - 0.5 * far);
        // No link turns sharply from the one before.
        let way = last
            .lerp(way.normalize_or(behind), 0.75)
            .normalize_or(behind);
        let side = (across - way * across.dot(way)).normalize_or(Vec3::X);
        let basis = Mat3::from_cols(side, way.cross(side), way);
        pose.ends[k][link] = Pose3::new(at, Quat::from_mat3(&basis));
        at += way * end.link;
        last = way;
    }
}

impl Pose {
    /// Turns the eyes to `target`, as far as they go. `much` is how much they care, `0.0..=1.0`.
    pub fn look(&mut self, target: Vec3, much: f32) {
        const FAR: f32 = 0.42;
        for side in 0..2 {
            let eye = &mut self.bones[EYES + side];
            let out = body::eye(1.0 - 2.0 * side as f32).1;
            let Some(to) = (eye.rotation.inverse() * (target - eye.position)).try_normalize()
            else {
                continue;
            };
            // What is behind her head she does not look round for.
            let sees = smooth(-0.1, 0.5, to.dot(out));
            let turn = Quat::from_rotation_arc(out, to);
            let angle = turn.angle_between(Quat::IDENTITY).max(1e-4);
            let k = (FAR / angle).min(1.0) * much * sees;
            eye.rotation = (eye.rotation * Quat::IDENTITY.slerp(turn, k)).normalize();
        }
    }

    /// The body's place and turn at `s`, between the spine's bones.
    pub fn frame(&self, s: f32) -> Pose3 {
        let f = (s / STUMP * (SPINE - 1) as f32).clamp(0.0, (SPINE - 1) as f32 - 1e-3);
        let i = f as usize;
        let t = f - i as f32;
        let (a, b) = (self.bones[i], self.bones[i + 1]);
        Pose3::new(
            a.position.lerp(b.position, t),
            a.rotation.slerp(b.rotation, t),
        )
    }

    /// The world place of a point of the whale's own space that follows bones as given.
    #[cfg(test)]
    pub fn carry(&self, p: Vec3, bones: [u16; 4], weights: [f32; 4]) -> Vec3 {
        let mut sum = Vec3::ZERO;
        for (bone, weight) in bones.into_iter().zip(weights) {
            if weight > 0.0 {
                let b = self.bones[usize::from(bone)];
                sum += (b.position + b.rotation * (p - bind(usize::from(bone)))) * weight;
            }
        }
        sum
    }
}
