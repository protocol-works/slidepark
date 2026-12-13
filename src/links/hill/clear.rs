//! Where nothing may grow: along the rides and in front of the review cameras.

use relic::prelude::*;

use super::terrain::{self, ground};

/// Paths plants must stay off: the slides and the tram track.
pub(in super::super) struct KeepClear<'a> {
    /// Rail points of every slide, in hill space.
    pub tubes: &'a [&'a [Vec3]],
    /// Review cameras as `(eye, target)`: no tree may stand on one or right in front of it.
    pub views: &'a [(Vec3, Vec3)],
}

impl KeepClear<'_> {
    /// Distance in plan to the nearest slide that runs lower than `height` above the ground.
    pub(super) fn tube_distance(&self, x: f32, z: f32, height: f32) -> f32 {
        let mut best = f32::MAX;
        for rail in self.tubes {
            for p in rail.iter().step_by(4) {
                let d = (p.x - x) * (p.x - x) + (p.z - z) * (p.z - z);
                if d < best && p.y - ground(p.x, p.z) < height {
                    best = d;
                }
            }
        }
        best.sqrt()
    }

    /// Whether a tree at `(x, z)` would stand between a slide and the evening sun.
    pub(super) fn shades_a_tube(&self, x: f32, z: f32, sun: Vec3) -> bool {
        let toward = Vec2::new(sun.x, sun.z).normalize_or(Vec2::Y);
        self.tubes.iter().any(|rail| {
            rail.iter().step_by(6).any(|p| {
                let v = Vec2::new(x - p.x, z - p.z);
                let along = v.dot(toward);
                along > 0.0 && along < 55.0 && v.perp_dot(toward).abs() < 6.5
            })
        })
    }

    /// Whether a crown of radius `crown` at `(x, z)` would block a review camera.
    pub(super) fn blocks_a_view(&self, x: f32, z: f32, crown: f32) -> bool {
        self.views.iter().any(|(eye, target)| {
            let v = Vec2::new(x - eye.x, z - eye.z);
            let toward = Vec2::new(target.x - eye.x, target.z - eye.z).normalize_or(Vec2::Y);
            let along = v.dot(toward);
            v.length() < crown + 5.0
                || (along > 0.0
                    && along < 26.0
                    && v.perp_dot(toward).abs() < crown + 1.0 + along * 0.2)
        })
    }

    /// Distance in plan to the nearest review camera.
    pub(super) fn view_distance(&self, x: f32, z: f32) -> f32 {
        self.views
            .iter()
            .map(|(eye, _)| Vec2::new(x - eye.x, z - eye.z).length())
            .fold(f32::MAX, f32::min)
    }

    /// Distance in plan to the nearest slide or the track: where the rides pass close by.
    pub(super) fn ride_distance(&self, x: f32, z: f32) -> f32 {
        self.tube_distance(x, z, f32::MAX)
            .min(terrain::track_near(x, z).0)
    }
}
