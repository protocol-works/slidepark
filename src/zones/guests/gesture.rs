//! What the gloves say, since nobody here has a face: where both hands are for each [`Act`], and
//! where a hat is that is not on its place.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::{ARM, Act, Held, Manner, REACH, after, mirrored, smooth};

/// Seconds it takes to lift a hat and put it back.
pub(super) const TIP: f32 = 2.4;
/// Seconds a hat takes from its place up into the raised hand, and the part of that until the hand
/// has got hold of it.
const DOFFS: f32 = 0.85;
const GRIPS: f32 = 0.35;
/// Where the hand holds the brim, from the middle of that.
const BRIM: Vec3 = Vec3::new(0.15, 0.01, -0.05);
/// How far from the middle of what is passed along the gloves are that hold it.
pub(super) const GRIP: f32 = 0.2;
/// Seconds from one throw of a hat to the next, how long it is in the air, and how it is thrown.
const THROWS: f32 = 3.1;
const FLIES: f32 = 1.35;
const SWINGS: f32 = 0.45;
/// Seconds of one jump, the part of them in the air, and how high.
const HOP: (f32, f32, f32) = (0.72, 0.62, 0.17);
/// Seconds it takes to take off what nobody wears, and hold it out.
const TAKES_OFF: f32 = 3.4;

/// Where both hands are to go, and how.
struct Aim {
    hands: [Vec3; 2],
    /// How far the palms are turned about their arms: `0.0` is as they lie at rest, a quarter turn
    /// lets them face each other, and half a turn holds them up.
    roll: f32,
    lift: f32,
    /// How fast they get there, per second.
    rate: f32,
}

/// Whether the hat is in the air `cheer` seconds after it was in the hand, and how far through that.
fn flight(cheer: f32) -> Option<f32> {
    let t = cheer.rem_euclid(THROWS) - SWINGS;
    (cheer >= 0.0 && (0.0..FLIES).contains(&t)).then_some(t / FLIES)
}

impl Manner {
    /// Something of their own, `0.0..1.0`, that is not that of their neighbour.
    fn whim(&self, salt: f32) -> f32 {
        ((self.feet.x * 5.1 + self.feet.z * 2.3 + salt).sin() * 43.7).rem_euclid(1.0)
    }

    /// How far off the floor they are.
    pub(super) fn jump(&self) -> f32 {
        let (long, air, high) = HOP;
        let k = (self.time / (long * (0.9 + 0.2 * self.whim(3.0)))).fract() / air;
        self.hop * high * (4.0 * k * (1.0 - k)).max(0.0)
    }

    /// Where the hands go for what somebody does now.
    fn aim(&self) -> Aim {
        let shoulder = self.shoulder();
        let own = Quat::from_rotation_y(-(self.yaw + self.shoulders));
        let toward = |at: Vec3| own * (at - self.base()) / self.size;
        // Nobody folds their hands inside a swimming ring.
        let rest = if self.clear > 0.0 && self.drop() < 0.1 {
            self.hanging()[0]
        } else {
            self.rest()
        };
        let resting = mirrored(rest);
        let one = |hand: Vec3, roll: f32| Aim {
            hands: [hand, resting],
            roll,
            lift: 0.0,
            rate: REACH,
        };
        let both = |hand: Vec3, roll: f32, rate: f32| Aim {
            hands: [hand, mirrored(hand)],
            roll,
            lift: 0.0,
            rate,
        };
        // Gloves that clap are quick, but they get up there first.
        let quick = 6.0 + 40.0 * smooth(self.since / 0.6);
        // Nobody claps quite in time, and nobody quite as widely as their neighbour.
        let beat = (2.5 + 1.1 * self.whim(0.0)) * TAU;
        let apart = 0.5 + 0.5 * (self.time * beat).sin();
        match self.act {
            Act::Rest => one(rest, 0.0),
            Act::Tip(t) => {
                let k = t / TIP;
                // Up to the brim, up with it, a moment there, and back.
                let up = smooth((k - 0.22) / 0.2) * (1.0 - smooth((k - 0.62) / 0.2));
                let there = smooth(k / 0.2) * (1.0 - smooth((k - 0.84) / 0.16));
                let brim = self.crown() + BRIM + Vec3::Y * (0.2 * up);
                Aim {
                    lift: up,
                    rate: 14.0,
                    ..one(rest.lerp(brim, there), 0.0)
                }
            }
            Act::Point(at) => {
                let way = (toward(at) - shoulder).normalize_or(Vec3::NEG_Z);
                one(shoulder + way * (ARM.0 + ARM.1) * 0.97, 0.0)
            }
            Act::Offer(at) => {
                let way = toward(at) - shoulder;
                let way = Vec3::new(way.x, 0.0, way.z);
                // No further than there, if that is close.
                let far = way.length().clamp(0.24, 0.46);
                one(shoulder + way.normalize_or(Vec3::NEG_Z) * far - Vec3::Y * 0.22, PI)
            }
            Act::Want(at) => {
                let to = toward(at);
                let way = Vec3::new(to.x, 0.0, to.z).normalize_or(Vec3::NEG_Z);
                let across = Vec3::Y.cross(way);
                // Close together, as for a tray, and they ask a little.
                let asks = 0.035 * (self.time * 5.2).sin().max(0.0);
                let mid = Vec3::Y * (shoulder.y - 0.20 + asks) + way * 0.45;
                let hands = [mid - across * 0.10, mid + across * 0.10];
                Aim {
                    hands,
                    roll: PI,
                    lift: 0.0,
                    rate: 7.0,
                }
            }
            Act::Hang => Aim {
                hands: self.hanging(),
                roll: if self.holds == Some(Held::Radio) { FRAC_PI_2 } else { 0.0 },
                lift: 0.0,
                rate: if self.swing == 0.0 { REACH } else { 16.0 },
            },
            Act::Take { left, at } => {
                let mut hands = self.hanging();
                hands[usize::from(left)] = toward(at);
                Aim {
                    hands,
                    roll: 0.0,
                    lift: 0.0,
                    rate: REACH,
                }
            }
            Act::Shade => {
                // Flat before the collar and over it, with the elbow well out: where a peak would be.
                let eyes = Vec3::new(0.05, shoulder.y + 0.17, -0.20);
                Aim {
                    hands: [eyes, mirrored(Vec3::new(0.262 + self.clear, shoulder.y - 0.585, -0.05))],
                    roll: 0.0,
                    lift: 0.0,
                    rate: REACH,
                }
            }
            Act::Pat => {
                // Twice, a pause, and again.
                let k = (self.since / 2.6).fract();
                let pats = if k < 0.5 {
                    (k * 8.0 * PI).sin().abs()
                } else {
                    1.0
                };
                let over = self.crown() + Vec3::new(0.02, 0.10 + 0.07 * pats, -0.02);
                Aim {
                    hands: [over, mirrored(Vec3::new(0.262 + self.clear, shoulder.y - 0.585, -0.05))],
                    roll: 0.0,
                    lift: 0.0,
                    rate: 9.0,
                }
            }
            Act::Watch => {
                // The right hand holds the wrist that has it.
                let left = Vec3::new(-0.04, shoulder.y - 0.17, -0.31);
                Aim {
                    hands: [left + Vec3::new(0.10, -0.03, 0.03), left],
                    roll: 0.0,
                    lift: 0.0,
                    rate: REACH,
                }
            }
            Act::HangUp(at) => {
                let to = toward(at);
                let way = Vec3::new(to.x, 0.0, to.z).normalize_or(Vec3::NEG_Z);
                let across = Vec3::Y.cross(way);
                let k = (self.since / 4.2).fract();
                // Picked up at the waist, lifted, let down on the hook, and the hands come away.
                let low = Vec3::Y * (shoulder.y - 0.35) + way * 0.30;
                let high = Vec3::Y * (shoulder.y + 0.12) + way * 0.50;
                let on = high - Vec3::Y * 0.09;
                let mid = if k < 0.45 {
                    low.lerp(high, smooth(k / 0.45))
                } else {
                    high.lerp(on, smooth((k - 0.45) / 0.15))
                };
                let away = 0.5 * smooth((k - 0.68) / 0.2);
                let mid = mid.lerp(low, away);
                let half = 0.17 + 0.14 * away;
                Aim {
                    hands: [mid - across * half, mid + across * half],
                    roll: -FRAC_PI_2,
                    lift: 0.0,
                    rate: 9.0,
                }
            }
            Act::Dance => {
                let beat = self.time * TAU * 0.95;
                let one = 0.5 + 0.5 * beat.sin();
                let hand = |k: f32| {
                    Vec3::new(
                        0.24 + 0.05 * k,
                        shoulder.y - 0.12 + 0.34 * k,
                        -0.26 + 0.06 * k,
                    )
                };
                Aim {
                    hands: [hand(one), mirrored(hand(1.0 - one))],
                    roll: -0.6,
                    lift: 0.0,
                    rate: 9.0,
                }
            }
            Act::Clap => {
                let wide = 0.13 + 0.07 * self.whim(1.0);
                let high = -0.10 + 0.13 * self.whim(2.0);
                let hand = Vec3::new(
                    0.026 + wide * apart,
                    shoulder.y + high + 0.03 * apart,
                    -0.37,
                );
                both(hand, -FRAC_PI_2, quick)
            }
            Act::ClapHigh => {
                let wide = 0.15 + 0.06 * self.whim(1.0);
                let hand = Vec3::new(0.026 + wide * apart, shoulder.y + 0.52, -0.17);
                both(hand, -FRAC_PI_2, quick)
            }
            Act::Wave | Act::Toss => {
                // The hand without the hat is up as well.
                let sway = (self.time * beat * 0.36).sin();
                let left = mirrored(shoulder) + Vec3::new(-0.10 + 0.06 * sway, 0.45, -0.20);
                Aim {
                    hands: [self.waves(), left],
                    roll: -0.4,
                    lift: 0.0,
                    rate: 9.0,
                }
            }
            Act::Raise(at) => {
                let at = toward(at);
                // As near to it as an arm gets.
                let side = |sign: f32| {
                    let from = Vec3::new(shoulder.x * sign, shoulder.y, 0.0);
                    let to = at + Vec3::X * (GRIP * sign) - from;
                    from + to.clamp_length_max((ARM.0 + ARM.1) * 0.985)
                };
                Aim {
                    hands: [side(1.0), side(-1.0)],
                    roll: -FRAC_PI_2,
                    lift: 0.0,
                    rate: 11.0,
                }
            }
            Act::Peer => {
                let k = (self.since / TAKES_OFF).fract();
                let eyes = self.crown() + Vec3::new(0.15, -0.055, -0.09);
                let off = eyes + Vec3::new(0.0, 0.03, -0.17);
                let out = Vec3::new(0.115, shoulder.y + 0.02, -0.53);
                // To the temples, a tug at it, off, and out to whoever ought to do the same.
                let tug = 0.012 * (k * 60.0).sin() * smooth((k - 0.2) / 0.05);
                let hand = if k < 0.36 {
                    eyes + Vec3::Z * tug
                } else if k < 0.5 {
                    eyes.lerp(off, smooth((k - 0.36) / 0.14))
                } else {
                    let nudge = 0.02 * (k * 40.0).sin();
                    off.lerp(out + Vec3::Z * nudge, smooth((k - 0.5) / 0.14))
                };
                // The strap goes past the hat.
                let lift = 0.3 * smooth((k - 0.34) / 0.08) * (1.0 - smooth((k - 0.5) / 0.1));
                Aim {
                    lift,
                    ..both(hand, -FRAC_PI_2, 9.0)
                }
            }
        }
    }

    /// Where the hands are that have nothing to do: they hang a sleeve's breadth from the hips and sway a
    /// little, or hold what somebody has with them.
    fn hanging(&self) -> [Vec3; 2] {
        let sway = 0.012 * (self.time * 0.9).sin();
        let high = self.shoulder().y;
        let low = high - (ARM.0 + ARM.1) * 0.975;
        let hand = |swing: f32| Vec3::new(0.262 + self.clear, low + 0.3 * swing.abs(), -0.05 + sway - swing);
        let right = match self.holds {
            Some(Held::Radio) => Vec3::new(0.27, high + 0.20, -0.17),
            Some(Held::Ball) => Vec3::new(0.40, high - 0.50, -0.10),
            Some(Held::Cone) => Vec3::new(0.12, high - 0.20 + sway, -0.31),
            Some(Held::Towel) | None => hand(-self.swing),
        };
        [right, mirrored(hand(self.swing))]
    }

    /// Where the right hand is while the hat is on its way into it, or waved with it.
    fn waves(&self) -> Vec3 {
        let brim = self.crown() + BRIM;
        let swing = (self.time * (1.35 + 0.5 * self.whim(4.0)) * TAU).sin();
        let mut up = self.shoulder() + Vec3::new(0.10 + 0.13 * swing, 0.53, -0.12);
        if self.act == Act::Toss || self.flies().is_some() {
            // Down with it, and up it goes; and the hand stays there to catch it.
            let t = self.cheer.rem_euclid(THROWS);
            let dip = smooth(t / (SWINGS * 0.6)) * (1.0 - smooth((t / SWINGS - 0.6) / 0.4));
            up = self.shoulder() + Vec3::new(0.10, 0.53 - 0.30 * dip, -0.16);
        }
        brim.lerp(up, smooth((self.aloft - GRIPS) / (1.0 - GRIPS)))
    }

    /// How far the hat is through its flight, if it is in the air.
    fn flies(&self) -> Option<f32> {
        flight(self.cheer).filter(|_| self.aloft >= 1.0)
    }

    /// Moves the hands, and the hat with them.
    pub(super) fn gesture(&mut self, dt: f32) {
        self.since += dt;
        // A hat that is in the air comes down before it goes back to where it belongs.
        let cheers = matches!(self.act, Act::Wave | Act::Toss);
        if cheers || self.flies().is_some() {
            self.aloft = (self.aloft + dt / DOFFS).min(1.0);
        } else {
            self.aloft = (self.aloft - dt / DOFFS).max(0.0);
        }
        let throws = self.act == Act::Toss || self.flies().is_some();
        self.cheer = if self.aloft >= 1.0 && throws {
            self.cheer + dt
        } else {
            // The first throw is not everybody's at once.
            -1.6 * self.whim(5.0) - 0.05
        };
        let mut aim = self.aim();
        if self.aloft > 0.0 && !cheers {
            aim.hands[0] = self.waves();
            aim.rate = 9.0;
        }
        let k = 1.0 - (-aim.rate * dt).exp();
        for (hand, to) in self.hands.iter_mut().zip(aim.hands) {
            *hand = hand.lerp(to, k);
        }
        self.roll = after(self.roll, aim.roll, aim.rate.min(8.0), dt);
        let to = f32::from(u8::from(self.hops));
        self.hop = after(self.hop, to, 3.0, dt);
        if let Act::Tip(t) = &mut self.act {
            // The hand and the hat go together, so they follow the clock, not each other.
            self.lift = aim.lift;
            *t += dt;
            if *t >= TIP {
                self.act = Act::Rest;
            }
        } else {
            self.lift = after(self.lift, aim.lift, REACH * 2.0, dt);
        }
    }

    /// Where the hat is and how it is turned, in their own space, if it would sit at `on` turned by
    /// `nod`.
    pub(super) fn hat_from(&self, on: Vec3, nod: Quat) -> (Vec3, Quat) {
        if self.aloft <= 0.0 {
            return (on, nod);
        }
        let held = smooth((self.aloft - GRIPS) / 0.14);
        let up = smooth((self.aloft - GRIPS) / (1.0 - GRIPS));
        let (_, palm) = super::bend(self.shoulder(), self.hands[0]);
        // It swings with the hand that has it by the brim.
        let tilt = Quat::from_rotation_z(-0.5 * up) * Quat::from_rotation_x(0.35 * up);
        let mut at = palm - tilt * BRIM;
        let mut turn = tilt;
        if let Some(k) = self.flies() {
            let high = 0.5 * 9.81 * FLIES * FLIES * k * (1.0 - k);
            at.y += high * (0.8 + 0.2 * self.whim(6.0));
            turn = tilt
                * Quat::from_rotation_x(TAU * smooth(k) * (1.0 + 2.0 * self.whim(7.0)).floor());
        }
        // Children jump out from under theirs, a little.
        (on.lerp(at, held), nod.slerp(turn, held))
    }
}
