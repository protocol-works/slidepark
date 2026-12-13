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

    /// Distance in plan to the nearest slide or the track: where the rides pass close by.
    pub(super) fn ride_distance(&self, x: f32, z: f32) -> f32 {
        self.tube_distance(x, z, f32::MAX)
            .min(terrain::track_near(x, z).0)
    }
}

/// A distance sampled over the site on a grid, read back with bilinear filtering. Planting
/// asks for these distances hundreds of thousands of times.
pub(super) struct Field {
    step: f32,
    columns: usize,
    rows: usize,
    values: Vec<f32>,
}

impl Field {
    const STEP: f32 = 3.0;

    /// A field of `distance(x, z)` sampled over the site.
    pub(super) fn sample(distance: impl Fn(f32, f32) -> f32) -> Self {
        let (west, east, north, south) = terrain::BOUNDS;
        let columns = ((east - west) / Self::STEP) as usize + 2;
        let rows = ((south - north) / Self::STEP) as usize + 2;
        let mut values = Vec::with_capacity(columns * rows);
        for row in 0..rows {
            for column in 0..columns {
                values.push(distance(
                    west + column as f32 * Self::STEP,
                    north + row as f32 * Self::STEP,
                ));
            }
        }
        Self {
            step: Self::STEP,
            columns,
            rows,
            values,
        }
    }

    /// The distance at `(x, z)`.
    pub(super) fn at(&self, x: f32, z: f32) -> f32 {
        let (west, _, north, _) = terrain::BOUNDS;
        let fx = ((x - west) / self.step).clamp(0.0, self.columns as f32 - 1.001);
        let fz = ((z - north) / self.step).clamp(0.0, self.rows as f32 - 1.001);
        let (ix, iz) = (fx as usize, fz as usize);
        let (tx, tz) = (fx - ix as f32, fz - iz as f32);
        let v = |i: usize, k: usize| self.values[k * self.columns + i];
        let top = v(ix, iz) + (v(ix + 1, iz) - v(ix, iz)) * tx;
        let bottom = v(ix, iz + 1) + (v(ix + 1, iz + 1) - v(ix, iz + 1)) * tx;
        top + (bottom - top) * tz
    }
}

impl KeepClear<'_> {
    /// The path the camera of this scene travels: the slide its playthrough pictures are taken
    /// on (those are the views whose eye sits on a rail), or the tram track when none is.
    pub(super) fn camera_path(&self) -> Vec<Vec3> {
        let on_rail = |rail: &[Vec3]| {
            self.views
                .iter()
                .filter(|(eye, _)| rail.iter().any(|p| p.distance_squared(*eye) < 1.0))
                .count()
        };
        let ridden = self
            .tubes
            .iter()
            .map(|rail| (on_rail(rail), *rail))
            .max_by_key(|(count, _)| *count)
            .filter(|(count, _)| *count >= 2);
        match ridden {
            Some((_, rail)) => rail.iter().step_by(4).copied().collect(),
            // The tram car's windows are a couple of metres above the rails.
            None => terrain::track()
                .iter()
                .map(|p| *p + Vec3::Y * 2.0)
                .collect(),
        }
    }

    /// Distance from the ground at each place to where this scene's camera passes, or to a
    /// review camera: what decides how finely a place is planted.
    pub(super) fn camera_field(&self) -> Field {
        let path = self.camera_path();
        Field::sample(|x, z| {
            let p = Vec3::new(x, ground(x, z), z);
            let ride = path
                .iter()
                .map(|q| {
                    // Height counts for less: the rider looks down on what is below.
                    let d = *q - p;
                    d.x * d.x + d.z * d.z + 0.3 * d.y * d.y
                })
                .fold(f32::MAX, f32::min)
                .sqrt();
            let review = self
                .views
                .iter()
                .map(|(eye, _)| eye.distance(p))
                .fold(f32::MAX, f32::min);
            ride.min(review + 6.0)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_camera_rides_the_slide_its_pictures_are_taken_on() {
        let rails: Vec<Vec<Vec3>> = (0..2)
            .map(|k| {
                (0..200)
                    .map(|i| Vec3::new(k as f32 * 40.0, 50.0 - i as f32 * 0.1, i as f32 * 0.5))
                    .collect()
            })
            .collect();
        let tubes: Vec<&[Vec3]> = rails.iter().map(Vec::as_slice).collect();
        let views = [
            (rails[1][20], Vec3::ZERO),
            (rails[1][120], Vec3::ZERO),
            (Vec3::new(-30.0, 60.0, 10.0), Vec3::ZERO),
        ];
        let clear = KeepClear {
            tubes: &tubes,
            views: &views,
        };
        let path = clear.camera_path();
        assert!(path.iter().all(|p| (p.x - 40.0).abs() < 1e-3));
        let field = clear.camera_field();
        assert!(field.at(40.0, 30.0) < field.at(0.0, 30.0));
        // With no picture taken on a slide, the camera is on the tram.
        let tram = KeepClear {
            tubes: &tubes,
            views: &views[2..],
        };
        assert_eq!(tram.camera_path().len(), terrain::track().len());
    }
}
