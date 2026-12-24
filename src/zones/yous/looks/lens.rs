//! What is in the ball of water, as it is seen from outside.
//!
//! The water shows what is behind it by bending the picture of the room. Something in the middle of the ball is far off
//! that picture's own depth, and would mostly be bent out of sight. So it is drawn where the eye sees it instead: on the
//! line from the eye to it, before the skin of the water, so much smaller that it covers the same part of the picture,
//! and a little larger again, as water makes things.

use relic::prelude::*;

use super::robes::Figure;
use crate::zones::yous::bath::{BALLS, ROUND};
use crate::zones::yous::plan::BALL;
use crate::zones::yous::state::Yous;

/// How much larger things seem in water, and how far under its skin they have to be for all of it.
const MAGNIFIES: f32 = 0.28;
const DEEP: f32 = 0.9;
/// How far the swells of the ball reach.
const SKIN: f32 = BALL * 1.06;

/// How something looks from `eye` that is at `at`, `size` from its middle to its edge: how much nearer, and how much
/// larger than that makes it. `None` if it is not in the water, or the eye is.
fn seen(eye: Vec3, at: Vec3, size: f32) -> Option<(f32, f32)> {
    let under = BALL - at.length();
    let free = eye.length() - SKIN;
    if under <= 0.0 || free < 0.3 {
        return None;
    }
    let larger = 1.0 + MAGNIFIES * (under / DEEP).clamp(0.0, 1.0);
    let nearer = (free / (eye.distance(at) + size * larger)).min(1.0);
    Some((nearer, larger))
}

/// What the balls hang on: the game puts each where it is, and this brings it from there to where it is seen.
pub struct Lens {
    balls: [NodeId; BALLS],
}

impl Lens {
    /// To be made before the balls: what hangs on something has to come after it.
    pub fn new(scene: &mut Scene) -> Self {
        Self {
            balls: std::array::from_fn(|_| scene.add_group("yous-seen", Transform::IDENTITY)),
        }
    }

    /// Takes the `balls`, each of the nodes that it is made of.
    pub fn takes<'a>(&self, scene: &mut Scene, balls: impl Iterator<Item = &'a [NodeId]>) {
        for (group, parts) in self.balls.iter().zip(balls) {
            for part in parts {
                scene.graph_mut().set_parent(*part, Some(*group));
            }
        }
    }

    /// Brings the balls that are in the water to where they are seen.
    pub fn show(&self, scene: &mut Scene, yous: &Yous) {
        for (index, group) in self.balls.iter().enumerate() {
            let at = yous.ball_at(index);
            let moved = match seen(yous.eye, at, ROUND) {
                Some((nearer, larger)) => {
                    let size = nearer * larger;
                    let place = yous.side.own(yous.eye + (at - yous.eye) * nearer);
                    Transform::from_translation(place - yous.side.own(at) * size)
                        .with_scale(Vec3::splat(size))
                }
                None => Transform::IDENTITY,
            };
            if let Some(node) = scene.graph_mut().transform_mut(*group) {
                *node = moved;
            }
        }
    }
}

/// The same for somebody who swims in it.
pub fn swims(figure: &mut Figure, eye: Vec3) {
    let middle = figure.at + figure.turn * Vec3::Y * 0.9;
    if let Some((nearer, larger)) = seen(eye, middle, 1.1) {
        let at = figure.at - middle;
        figure.at = eye + (middle - eye) * nearer + at * (nearer * larger);
        figure.size *= nearer * larger;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_in_the_water_is_seen_before_it_in_the_same_place() {
        let eye = Vec3::new(3.0, -6.9, 8.0);
        for at in [
            Vec3::ZERO,
            Vec3::new(1.5, -1.0, 0.4),
            Vec3::new(0.0, -BALL + 0.05, 0.0),
            Vec3::new(-2.0, 0.6, 0.8),
        ] {
            let (nearer, larger) = seen(eye, at, ROUND).expect("it is in the water");
            let there = eye + (at - eye) * nearer;
            // As large as before or a little larger, and nothing of it is in the water.
            assert!((1.0..1.3).contains(&larger));
            assert!(
                there.length() - ROUND * nearer * larger > BALL,
                "{there:.2}"
            );
        }
        assert!(seen(eye, Vec3::NEG_Y * (BALL + 0.1), ROUND).is_none());
        assert!(seen(Vec3::X, Vec3::ZERO, ROUND).is_none());
    }
}
