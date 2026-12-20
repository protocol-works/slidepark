//! The centrelines of the three slides, laid out the way a slide is designed: straights and
//! arcs of a given radius joined end to end, each with its own fall.
//!
//! Headings are in degrees in plan: `0` is `+X`, `90` is `+Z` (down the hill), and a turn to
//! the rider's right adds to the heading.

use relic::prelude::*;

/// Distance between the points a course is laid out with, in metres.
const STEP: f32 = 2.2;

/// A centreline under construction.
pub(in crate::links) struct Course {
    points: Vec<Vec3>,
    at: Vec3,
    heading: f32,
}

/// The unit direction of `heading` degrees.
fn direction(heading: f32) -> Vec3 {
    let a = heading.to_radians();
    Vec3::new(a.cos(), 0.0, a.sin())
}

/// The unit vector to the right of someone travelling along `heading` degrees.
fn right_of(heading: f32) -> Vec3 {
    direction(heading).cross(Vec3::Y)
}

impl Course {
    /// A course starting at `at`, travelling along `heading` degrees.
    pub(in crate::links) fn start(at: Vec3, heading: f32) -> Self {
        Self {
            points: vec![at],
            at,
            heading,
        }
    }

    /// Runs straight on for `length` metres, falling `drop` metres.
    pub(in crate::links) fn straight(mut self, length: f32, drop: f32) -> Self {
        let steps = (length / STEP).ceil().max(1.0) as u32;
        let from = self.at;
        let along = direction(self.heading);
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            self.at = from + along * (length * t) - Vec3::Y * (drop * t);
            self.points.push(self.at);
        }
        self
    }

    /// Turns through `turn` degrees (to the right when positive) on an arc of `radius` metres,
    /// falling `drop` metres.
    pub(in crate::links) fn arc(mut self, radius: f32, turn: f32, drop: f32) -> Self {
        let side = turn.signum();
        let length = radius * turn.abs().to_radians();
        let steps = (length / STEP).ceil().max(1.0) as u32;
        let (from, from_heading) = (self.at, self.heading);
        let center = from + right_of(from_heading) * (radius * side);
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let heading = from_heading + turn * t;
            let p = center - right_of(heading) * (radius * side);
            self.at = Vec3::new(p.x, from.y - drop * t, p.z);
            self.points.push(self.at);
        }
        self.heading = from_heading + turn;
        self
    }

    /// The finished centreline, its changes of gradient eased over a few metres.
    pub(in crate::links) fn finish(self) -> Vec<Vec3> {
        let mut points = self.points;
        for _ in 0..4 {
            let before = points.clone();
            for i in 1..points.len() - 1 {
                points[i].y = 0.25 * before[i - 1].y + 0.5 * before[i].y + 0.25 * before[i + 1].y;
            }
        }
        points
    }
}

/// Observatory to greenhouse: out of the drum and round over the edge of the summit, down into
/// a helix hung from a mast high over the slope, and a last plunge at the glasshouse roof.
pub(super) fn observatory() -> Vec<Vec3> {
    Course::start(Vec3::new(2.5, 65.2, 1.5), 30.0)
        .straight(10.0, 1.0)
        // Round to the south over the edge of the summit, the park on the low side.
        .arc(9.0, 95.0, 1.3)
        .straight(12.0, 2.6)
        // The helix: a turn and a quarter to the left about the mast.
        .arc(6.5, -463.0, 5.1)
        .arc(34.0, 48.0, 6.0)
        .straight(1.0, 0.3)
        .finish()
}

/// Greenhouse to cinema: out of the west gable, back along the glass roof, and in long banked
/// bends across the hill to hook round the back of the cinema.
pub(super) fn greenhouse() -> Vec<Vec3> {
    Course::start(Vec3::new(23.5, 50.0, 62.0), 180.0)
        .straight(11.0, 1.6)
        .arc(7.5, -180.0, 1.8)
        .straight(14.0, 0.7)
        .arc(7.5, 168.0, 3.0)
        // The bends across the meadow: the valley on the low side, then the hilltop, then
        // the cinema.
        .arc(15.0, -45.0, 2.0)
        .arc(15.0, 90.0, 4.0)
        .arc(15.0, -45.0, 2.0)
        .straight(18.0, 2.0)
        .arc(11.0, -168.0, 3.2)
        .straight(4.5, 0.5)
        .finish()
}

/// Cinema to depot: out of the east wall and round in front of the cinema's face, a second
/// sweep to line up, and the long fast run down the valley at the depot's roof.
pub(super) fn cinema() -> Vec<Vec3> {
    Course::start(Vec3::new(-19.5, 30.5, 128.0), 0.0)
        .straight(14.0, 1.4)
        .arc(10.0, 180.0, 2.6)
        .straight(16.0, 1.3)
        .arc(10.0, -152.0, 2.6)
        .straight(45.0, 11.0)
        .straight(5.0, 1.0)
        .finish()
}
