//! Every reel comes down the slide after the player, and rolls to where they can see it. The first
//! does not wait to be picked up. It lands on its rim, rolls off the stage and up the
//! aisle, which it should not, and stops now and then to see whether anybody is coming; at the back
//! it lies down under the place where the hoist is. That is one way to say where a reel belongs.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use crate::interact::film::Acts;
use crate::interact::spec::Pose3;
use crate::zones::cinema::{STAGE_Y, floor_y, reel};

/// Its way over the floor, clear of what came down from the ceiling: a turn on the stage as if it looked about, off the edge, up the aisle, and
/// round to the hoist.
const HOUSE: [(f32, f32); 16] = [
    (3.0, -7.85),
    (1.6, -7.75),
    (0.2, -7.9),
    (-1.2, -7.95),
    (-2.1, -7.7),
    (-2.15, -7.35),
    (-1.5, -7.2),
    (-0.9, -6.8),
    (-0.4, -5.8),
    (0.1, -4.6),
    (0.42, -2.6),
    (0.5, 1.5),
    (-0.15, 4.3),
    (0.1, 6.4),
    (0.3, 8.9),
    (1.05, 9.75),
];
/// The way of the later ones: across the picture in front of whoever has just got up from the mat, and
/// no further.
const STAGE: [(f32, f32); 5] = [
    (3.0, -7.85),
    (1.6, -7.75),
    (0.2, -7.9),
    (-1.2, -7.95),
    (-2.05, -7.7),
];
/// How far the first has come when it is at the edge of the stage. There it waits until somebody has
/// looked at it for so long, once the title has gone, or for so many seconds at most.
const AT_EDGE: f32 = 5.1;
const SEEN: f32 = 0.5;
const TITLE: (f32, f32) = (6.0, 15.0);
/// The edge of the stage.
const EDGE: f32 = -6.2;
/// How fast it goes with somebody close behind it, and how fast it gets there.
const SPEED: f32 = 2.7;
const EAGER: f32 = 3.6;
/// How fast it is as long as nobody has looked at it, and as it comes out of the slide.
const SHY: f32 = 1.5;
/// Seconds it stays on the lip of that for whoever stands there.
const PEEPS: f32 = 0.8;
/// How far ahead it runs, and how far off somebody is for whom it waits.
const AHEAD: (f32, f32) = (2.2, 3.4);
/// How far round it turns to see who is coming, in radians, and how fast.
const LOOKS: (f32, f32) = (1.25, 2.6);
/// The booth's lamp stays on it: from over the picture as far as the balcony lets it, and from under
/// that on. Where the one hands over to the other, how much of the one falls on the floor and how bright
/// the other is, and how wide.
const BOOTH: Vec3 = Vec3::new(1.2, 6.5, 8.6);
const UNDER: Vec3 = Vec3::new(0.35, 3.85, 6.9);
const HANDS_OVER: f32 = 4.6;
const BRIGHT: (f32, f32) = (1.1, 13.0);
const WIDE: (f32, f32) = (0.05, 0.17);
/// Metres per second squared, and what is left of a fall.
const GRAVITY: f32 = 9.81;
const BOUNCE: f32 = 0.38;
/// Seconds it takes to lie down.
const LIES: f32 = 1.5;

/// Which way a reel goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Up the aisle to the hoist.
    House,
    /// Only across the stage.
    Stage,
}

impl Way {
    fn points(self) -> &'static [(f32, f32)] {
        match self {
            Self::House => &HOUSE,
            Self::Stage => &STAGE,
        }
    }

    /// How long it is.
    fn whole(self) -> f32 {
        (self.points().windows(2))
            .map(|pair| Vec2::from(pair[0]).distance(Vec2::from(pair[1])))
            .sum()
    }

    /// Where it is `run` metres from its start, and which way it goes there.
    fn along(self, run: f32) -> (Vec2, Vec2) {
        let points = self.points();
        let point = |k: usize| Vec2::from(points[k.min(points.len() - 1)]);
        let mut left = run.max(0.0);
        let mut k = 0;
        while k + 2 < points.len() && left > point(k).distance(point(k + 1)) {
            left -= point(k).distance(point(k + 1));
            k += 1;
        }
        let (a, b) = (point(k), point(k + 1));
        let u = (left / a.distance(b)).min(1.0);
        // Round the corners, through every point.
        let before = if k == 0 { a * 2.0 - b } else { point(k - 1) };
        let after = if k + 2 < points.len() {
            point(k + 2)
        } else {
            b * 2.0 - a
        };
        let (m, n) = ((b - before) * 0.5, (after - a) * 0.5);
        let (u2, u3) = (u * u, u * u * u);
        let at = a * (2.0 * u3 - 3.0 * u2 + 1.0)
            + m * (u3 - 2.0 * u2 + u)
            + b * (3.0 * u2 - 2.0 * u3)
            + n * (u3 - u2);
        let way = a * (6.0 * u2 - 6.0 * u)
            + m * (3.0 * u2 - 4.0 * u + 1.0)
            + b * (6.0 * u - 6.0 * u2)
            + n * (3.0 * u2 - 2.0 * u);
        (at, way.normalize_or(Vec2::NEG_Y))
    }
}

/// The reel on its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roll {
    way: Way,
    /// Seconds it has been on the way, and those of them it was looked at for at the edge.
    time: f32,
    seen: f32,
    /// How far it has come, and how fast that goes, along the floor and up.
    run: f32,
    speed: f32,
    y: f32,
    fall: f32,
    /// Seconds it has stood still, and seconds it has been lying down.
    waits: f32,
    lies: f32,
    /// How far it has turned to whoever it waits for, `0.0..=1.0`.
    looks: f32,
}

fn ground(z: f32) -> f32 {
    if z < EDGE { STAGE_Y } else { floor_y(z) }
}

impl Roll {
    /// It comes out of the slide at `at`, to go that `way`.
    pub fn out_of(at: Vec3, way: Way) -> Self {
        Self {
            way,
            time: 0.0,
            seen: 0.0,
            run: 0.0,
            speed: if way == Way::House { SHY } else { 2.4 },
            y: at.y,
            fall: 0.0,
            waits: 0.0,
            lies: 0.0,
            looks: 0.0,
        }
    }

    /// Whether it still waits at the edge of the stage to be looked at.
    pub fn is_shy(&self) -> bool {
        let (title, most) = TITLE;
        let known = self.time > title && self.seen > SEEN || self.time > most;
        self.way == Way::House && !known
    }

    /// Moves on by `dt`, with somebody at `feet` who looks at it now if it is `seen`. Returns whether
    /// it lies where it wants to.
    pub fn step(&mut self, dt: f32, feet: Option<Vec3>, seen: bool, acts: &mut Acts) -> bool {
        self.time += dt;
        if seen {
            self.seen += dt;
        }
        // It looks out of the slide before it lets itself go.
        if self.way == Way::House && self.time < PEEPS {
            self.waits = self.time;
            return false;
        }
        let here = self.pose().position;
        let far = feet.map_or(f32::MAX, |feet| (feet - here).with_y(0.0).length());
        let left = self.way.whole() - self.run;
        let (near, off) = AHEAD;
        // It leaves the stage by itself, and is well on its way before it waits for anybody.
        let calls = if self.run < 8.6 {
            1.0
        } else {
            ((off - far) / (off - near)).clamp(0.0, 1.0)
        };
        // The first one only shows itself, and looks round for whoever is to come along.
        let left_here = if self.is_shy() {
            AT_EDGE - self.run
        } else {
            left
        };
        let pace = if self.is_shy() { SHY } else { SPEED };
        let to = pace * calls * (left_here * 0.9).clamp(0.0, 1.0);
        self.speed += (to - self.speed) * (1.0 - (-EAGER * dt).exp());
        self.waits = if self.speed < 0.25 && left > 0.3 {
            self.waits + dt
        } else {
            0.0
        };
        let to = f32::from(u8::from(self.waits > 0.25));
        self.looks += (to - self.looks) * (1.0 - (-LOOKS.1 * dt).exp());
        self.run += self.speed * dt;
        self.fall -= GRAVITY * dt;
        self.y += self.fall * dt;
        let low = ground(self.way.along(self.run).0.y) + reel::RADIUS;
        if self.y <= low {
            if self.fall < -1.6 {
                acts.cue("reel-falls", here, 0.6);
                self.fall *= -BOUNCE;
            } else {
                self.fall = 0.0;
            }
            self.y = low;
        }
        if left < 0.12 {
            if self.lies == 0.0 {
                acts.cue("reel-lies-down", here, 0.6);
            }
            self.lies += dt;
        }
        self.lies >= LIES
    }

    /// How far it has fallen over, in radians: it rings round on its rim before it lies.
    fn tipped(&self) -> f32 {
        let k = (self.lies / LIES).min(1.0);
        let down = FRAC_PI_2 * (1.0 - (1.0 - k).powi(3));
        down - 0.16 * (k * 26.0).sin().abs() * (1.0 - k) * (k * 6.0).min(1.0)
    }

    /// Where it is and how it is turned.
    pub fn pose(&self) -> Pose3 {
        // It rocks where it waits.
        let rocks = 0.05 * (self.waits * 3.4).sin() * (self.waits * 1.5).min(1.0);
        let (at, way) = self.way.along(self.run + rocks);
        let ahead = Quat::from_rotation_y(LOOKS.0 * self.looks) * Vec3::new(way.x, 0.0, way.y);
        let side = Vec3::Y.cross(ahead);
        let tipped = self.tipped();
        let rolled = Quat::from_axis_angle(side, (self.run + rocks) / reel::RADIUS)
            * Quat::from_rotation_arc(Vec3::Y, side);
        let floor = self.y - reel::RADIUS;
        let high = reel::RADIUS * tipped.cos() + (reel::THICK + 0.002) * tipped.sin();
        // It goes over to its side, over the lower edge of its rim.
        let turn = Quat::from_axis_angle(ahead, -tipped);
        let over = turn * Vec3::Y - Vec3::Y * tipped.cos();
        Pose3::new(
            Vec3::new(at.x, floor + high, at.y) + over.with_y(0.0) * reel::RADIUS,
            turn * rolled,
        )
    }
}

/// The lamp that follows it.
pub fn lamp(scene: &mut Scene) -> usize {
    let there = Vec3::new(0.0, STAGE_Y, HOUSE[0].1);
    scene.add_spot_light(
        SpotLight::look_at(BOOTH, there, 0xfff0d8, 0.0, 26.0, WIDE.0)
            .with_angles(WIDE.0 * 0.7, WIDE.0),
    )
}

/// What has the light of that lamp, and where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Beam {
    /// Something that rolls or lies about.
    On(Vec3),
    /// White paper, which needs less.
    Paper(Vec3),
    /// Boards on the stage that wait for somebody. For that it hangs over them, and is seen in the
    /// air unless they `hold` somebody, whom it would blind.
    Above(Vec3, bool),
    /// The same light and softer, on somebody or something in front of the stage or on it, and
    /// never to be seen in the air: it would hang like fog before those behind.
    Soft(Vec3),
}

/// Where it hangs under the ceiling in front of the arch, from where it shines, how bright and how wide it is there.
const ARCH: Vec3 = Vec3::new(0.2, 7.5, -4.5);
const LIME: (f32, f32) = (190.0, 0.12);
/// How much of that somebody gets.
const SOFT: f32 = 0.32;
/// How much of the light paper gets.
const PAPER: f32 = 0.42;

/// Turns the lamp to whatever is to have its light, if anything is.
pub fn follow(scene: &mut Scene, lamp: usize, beam: Option<Beam>) {
    let Some(lamp) = scene.spot_lights_mut().get_mut(lamp) else {
        return;
    };
    let (at, part) = match beam {
        None => {
            lamp.intensity = 0.0;
            // Without one it leaves no trace in the air, and costs nothing.
            lamp.cast_shadow = false;
            return;
        }
        Some(Beam::Above(at, _) | Beam::Soft(at)) => {
            let (bright, wide) = LIME;
            let (part, seen) = match beam {
                Some(Beam::Above(_, holds)) => (1.0, !holds),
                _ => (SOFT, false),
            };
            *lamp = SpotLight::look_at(ARCH, at, 0xfff0d8, bright * part, 12.0, wide)
                .with_angles(wide * 0.86, wide)
                .with_cast_shadow(seen);
            return;
        }
        Some(Beam::On(at)) => (at, 1.0),
        Some(Beam::Paper(at)) => (at, PAPER),
    };
    let under = at.z > HANDS_OVER;
    let (from, bright, wide) = if under {
        (UNDER, BRIGHT.1, WIDE.1)
    } else {
        // As bright on the stage, far off and at a slant, as it is in the aisle; and the boards are
        // darker than the carpet.
        let far = BOOTH.distance(at);
        let dark = if at.z < EDGE { 1.8 } else { 1.0 };
        (
            BOOTH,
            BRIGHT.0 * dark * far.powi(3) / (BOOTH.y - at.y).max(1.0),
            WIDE.0,
        )
    };
    let fades = ((at.z - HANDS_OVER).abs() / 0.5).min(1.0);
    *lamp = SpotLight::look_at(from, at, 0xfff0d8, bright * fades * part, 26.0, wide)
        .with_angles(wide * 0.8, wide)
        // The rail of the balcony would be in its way.
        .with_cast_shadow(false);
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn it_gets_to_the_back_with_somebody_after_it_and_waits_for_whoever_is_slow() {
        let mut roll = Roll::out_of(Vec3::new(3.0, 2.15, -7.85), Way::House);
        let mut last = roll.pose().position;
        let mut feet = Vec3::new(-0.2, 0.0, -4.5);
        let mut acts = Acts::default();
        // Nobody comes.
        for _ in 0..(18.0 / DT) as u32 {
            assert!(!roll.step(DT, Some(feet), true, &mut acts));
            let at = roll.pose().position;
            assert!(at.distance(last) < 0.12, "{last} to {at}");
            assert!(at.y > ground(at.z) + 0.02, "{at} is in the floor");
            last = at;
        }
        assert!(last.z < 0.4 && last.z > -1.8, "it waits at {last}");
        // Somebody does.
        let mut there = false;
        for _ in 0..(14.0 / DT) as u32 {
            feet.z = (feet.z + 2.4 * DT).min(9.2);
            if roll.step(DT, Some(feet), true, &mut acts) {
                there = true;
                break;
            }
        }
        let end = roll.pose();
        assert!(there, "it is still at {}", end.position);
        assert!(
            (end.position - Vec3::new(1.05, 1.53, 9.75)).length() < 0.35,
            "{}",
            end.position
        );
        // Flat on its side.
        assert!((end.rotation * Vec3::Y).y.abs() > 0.99);
    }

    #[test]
    fn the_first_waits_to_be_looked_at_and_the_later_ones_stay_on_the_stage() {
        let start = Vec3::new(3.0, 2.15, -7.85);
        let feet = Some(Vec3::new(2.1, STAGE_Y, -8.45));
        let mut acts = Acts::default();
        let mut roll = Roll::out_of(start, Way::House);
        for _ in 0..(9.0 / DT) as u32 {
            roll.step(DT, feet, false, &mut acts);
        }
        assert!(roll.is_shy());
        assert!(roll.pose().position.y > STAGE_Y, "it is off already");
        for _ in 0..(3.0 / DT) as u32 {
            roll.step(DT, feet, true, &mut acts);
        }
        assert!(!roll.is_shy() && roll.pose().position.y < STAGE_Y);

        let mut roll = Roll::out_of(start, Way::Stage);
        let ticks = (0..(9.0 / DT) as u32).find(|_| roll.step(DT, feet, false, &mut acts));
        let at = roll.pose().position;
        assert!(ticks.is_some_and(|t| (t as f32) * DT < 7.0), "{ticks:?}");
        assert!(at.y > STAGE_Y && at.y < STAGE_Y + 0.1, "{at}");
    }
}
