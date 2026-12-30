//! The dial in the middle of a wheel: one track from the start of its take to its end, a mark where something happens,
//! a hand, and a small picture of what the wheel winds.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::super::mats::Works;
use super::super::plan::Bay;
use super::super::take::{self, LONG};
use super::super::{gust, tower};
use crate::interact::kit::{Parts, plain};

const LEVEL: Quat = Quat::IDENTITY;
/// Its radius.
const DIAL: f32 = 0.205;
/// How far from its middle the hand goes round, and how large the picture inside of that is drawn.
const TRACK: f32 = 0.154;
const LARGE: f32 = 1.25;

/// Where on a dial `t` is, clockwise from the top.
pub fn angle(t: f32) -> f32 {
    (t / LONG - 0.5) * TAU * 0.86
}

/// Shared static geometry accumulated across all three dials so they draw in one batch per material.
#[derive(Default)]
pub struct Faces {
    enamel: Parts,
    print: Parts,
    stops: Parts,
    drops: Parts,
}

impl Faces {
    /// Spawns the merged static dial parts.
    pub fn finish(self, works: &mut Works<'_>) {
        let m = works.m;
        works.trinket(self.enamel, m.white, "cutting-dial");
        works.trinket(self.print, plain(PRINT, 0.6, 0.0), "cutting-picture");
        works.trinket(self.stops, m.iron.with_color_hex(0x14110e), "cutting-strokes");
        let amber = plain(0xff8a1e, 0.2, 0.0).with_emissive(1.6);
        works.trinket(self.drops, amber, "cutting-marks");
    }
}

/// Builds the one of the wheel of `bay`, round `hub`. Returns its hand.
pub fn build(works: &mut Works<'_>, bay: Bay, hub: Vec3, faces: &mut Faces) -> NodeId {
    let face = hub + Vec3::Z * 0.034;
    faces.enamel.turned(
        &[(0.0, 0.0), (DIAL, 0.0), (DIAL, 0.004), (0.0, 0.006)],
        40,
        face,
        Quat::from_rotation_x(FRAC_PI_2),
    );
    // One track for the hand, from where it begins to where it ends, broader and broader and with a point to it: that
    // way is forwards.
    let mut print = picture(bay, face + Vec3::Z * 0.0065);
    track(&mut print, face + Vec3::Z * 0.0065);
    faces.print.add(&print.mesh(), Mat4::IDENTITY);
    // A pin at either end, against which the hand knocks, and the end is a bar across.
    for t in [0.0, LONG] {
        let turn = Quat::from_rotation_z(-angle(t) - 0.09 * (t - 1.0).signum());
        let foot = face + turn * Vec3::Y * TRACK;
        faces.stops.rod(foot, foot + Vec3::Z * 0.020, 0.0065, 10);
        if t > 0.0 {
            let long = Vec3::new(0.007, 0.062, 0.006);
            faces.stops.cuboid(long, foot + Vec3::Z * 0.006, turn);
        }
    }
    for at in marks(bay) {
        let turn = Quat::from_rotation_z(-angle(*at));
        let spot = face + Vec3::Z * 0.0075 + turn * Vec3::Y * TRACK;
        faces.drops.egg(Vec3::new(0.018, 0.018, 0.004), spot, LEVEL);
    }
    // The hand rides on the track, clear of the picture.
    let mut hand = Parts::new();
    let at = |r: f32| Vec3::Y * r;
    hand.cone(at(TRACK - 0.050), at(TRACK + 0.036), 0.0085, 0.0025, 8);
    hand.egg(Vec3::new(0.011, 0.020, 0.006), at(TRACK), LEVEL);
    let red = plain(0xb3271a, 0.35, 0.1);
    works.mover(hand, red, "cutting-hand", face + Vec3::Z * 0.012)
}

/// The moments that are marked on the dial of `bay`: those at which something happens that one is after. With the
/// lifeguard there is one, when somebody throws the key.
fn marks(bay: Bay) -> &'static [f32] {
    const THROW: [f32; 1] = [tower::THROWN];
    match bay {
        Bay::Pool => &[take::CROWN, take::SPRING],
        Bay::Deck => &[gust::GUST, gust::DOWN],
        Bay::Tower => &THROW,
    }
}

/// The track of the hand round `face`: a wedge bent round, with an arrow's head at its end.
fn track(parts: &mut Parts, face: Vec3) {
    /// How long the head is, in seconds of the take, and half its breadth.
    const HEAD: (f32, f32) = (2.2, 0.036);
    let mut bent = |cells: u32, from: f32, to: f32, wide: (f32, f32)| {
        parts.sheet(cells, 1, |u, v| {
            let turn = Quat::from_rotation_z(-angle(from + (to - from) * u));
            let half = wide.0 + (wide.1 - wide.0) * u;
            let r = TRACK + half * (2.0 * v - 1.0);
            (face + turn * Vec3::Y * r, [u, v])
        });
    };
    let neck = LONG - HEAD.0;
    bent(72, 0.0, neck, (0.0035, 0.015));
    bent(10, neck, LONG, (HEAD.1, 0.0005));
}

/// The colour of the pictures on the dials.
const PRINT: u32 = 0x1f7f8c;

/// The small picture on the dial of `bay`, whose middle is at `face`: what its wheel winds. Somebody dives, the wind
/// blows, and the lifeguard gets a key.
fn picture(bay: Bay, face: Vec3) -> Parts {
    const FLAT: f32 = 0.0016;
    let mut parts = Parts::new();
    let at = |x: f32, y: f32| face + Vec3::new(x, y, 0.0) * LARGE;
    let head = Vec3::new(0.0105 * LARGE, 0.0105 * LARGE, FLAT);
    // A line of ink through `points`, each with where it goes along X and along Y.
    let line = |parts: &mut Parts, points: &[(f32, f32)], wide: f32| {
        let on = |k: f32| {
            let last = points.len() - 1;
            let low = ((k * last as f32) as usize).min(last.saturating_sub(1));
            let part = k * last as f32 - low as f32;
            let get = |n: usize| points.get(n).copied().unwrap_or_default();
            let ((a, b), (c, d)) = (get(low), get(low + 1));
            Vec2::new(a + (c - a) * part, b + (d - b) * part)
        };
        let cells = (points.len() as u32 - 1) * 2;
        parts.sheet(cells, 1, |u, v| {
            let along = (on((u + 0.02).min(1.0)) - on((u - 0.02).max(0.0))).normalize_or(Vec2::X);
            let side = Vec2::new(-along.y, along.x) * (wide * (v - 0.5));
            let spot = on(u) + side;
            (at(spot.x, spot.y) + Vec3::Z * 0.0006, [u, v])
        });
    };
    let waves = |parts: &mut Parts, y: f32, half: f32| {
        let points: Vec<(f32, f32)> = (0..=24)
            .map(|k| {
                let x = half * (k as f32 / 12.0 - 1.0);
                (x, y + 0.0055 * (x * TAU / 0.036).sin())
            })
            .collect();
        line(parts, &points, 0.0055);
    };
    match bay {
        Bay::Pool => {
            // Head down, arms first.
            line(&mut parts, &[(-0.034, 0.062), (-0.012, 0.030)], 0.011);
            line(&mut parts, &[(-0.012, 0.032), (0.012, -0.004)], 0.021);
            line(&mut parts, &[(0.010, -0.002), (0.030, -0.030)], 0.008);
            parts.egg(head, at(0.024, -0.008), LEVEL);
            waves(&mut parts, -0.046, 0.050);
            waves(&mut parts, -0.062, 0.034);
        }
        Bay::Deck => {
            // Three gusts, two of which curl over at their end.
            for (y, from, to, curl) in [
                (0.026, -0.058, 0.026, 0.017),
                (0.0, -0.068, 0.054, 0.0),
                (-0.026, -0.050, 0.022, -0.017),
            ] {
                let mut points = vec![(from, y), (to, y)];
                if curl != 0.0 {
                    points.extend((1..=14).map(|k| {
                        let a = k as f32 / 14.0 * 1.45 * PI;
                        let r = curl * (1.0 - 0.25 * k as f32 / 14.0);
                        (to + r.abs() * a.sin(), y + curl - r * a.cos())
                    }));
                }
                line(&mut parts, &points, 0.0075);
            }
        }
        Bay::Tower => {
            // Somebody with both arms up, and the key that comes down to them.
            line(&mut parts, &[(-0.034, -0.068), (-0.029, -0.026)], 0.009);
            line(&mut parts, &[(-0.012, -0.068), (-0.017, -0.026)], 0.009);
            line(&mut parts, &[(-0.023, -0.032), (-0.023, 0.010)], 0.024);
            line(&mut parts, &[(-0.032, 0.004), (-0.043, 0.044)], 0.008);
            line(&mut parts, &[(-0.014, 0.004), (0.006, 0.038)], 0.008);
            parts.egg(head, at(-0.022, 0.024), LEVEL);
            let bow: Vec<(f32, f32)> = (0..=18)
                .map(|k| {
                    let (s, c) = (k as f32 / 18.0 * TAU).sin_cos();
                    (0.036 + 0.014 * s, 0.050 + 0.014 * c)
                })
                .collect();
            line(&mut parts, &bow, 0.0075);
            line(&mut parts, &[(0.036, 0.038), (0.036, -0.014)], 0.0075);
            for y in [-0.010, 0.004] {
                line(&mut parts, &[(0.036, y), (0.050, y)], 0.007);
            }
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::super::super::state::moment;
    use super::*;

    #[test]
    fn the_hand_goes_one_way_from_the_start_to_the_end_with_the_wheel() {
        for bay in Bay::ALL {
            let shows = |turned: f32| angle(moment(turned, bay.moments()));
            let all: Vec<f32> = (0..=400).map(|k| shows(LONG * k as f32 / 400.0)).collect();
            assert!(all.windows(2).all(|pair| pair[1] > pair[0]), "{bay:?}");
            assert!((all[0] - angle(0.0)).abs() < 0.01);
            assert!((all[400] - angle(LONG)).abs() < 0.01);
        }
        // From the seven to the five of a clock, with room between the two.
        assert!((-2.8..-2.5).contains(&angle(0.0)) && (2.5..2.8).contains(&angle(LONG)));
    }

    #[test]
    fn the_throw_is_marked_once_and_well_past_where_the_take_starts() {
        let [thrown] = marks(Bay::Tower) else {
            panic!("one mark");
        };
        assert_eq!(*thrown, tower::falls().0);
        assert!(angle(*thrown) - angle(Bay::Tower.start()) > 2.0);
    }
}
