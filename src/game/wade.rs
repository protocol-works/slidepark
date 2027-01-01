//! The rings that feet make in shallow water: one where each step is set down, to the left and to
//! the right in turn, stronger the faster one goes. Whoever stands still leaves the water in peace.

use relic::core::WaterRippleImpulse;
use relic::prelude::*;

/// Metres from one step to the next, and how far from the middle the feet are.
const STRIDE: f32 = 0.38;
const APART: f32 = 0.11;
/// How far around a foot the water gives way, in metres, and how hard at a walk: a drop is 0.24 and 0.32.
const RADIUS: f32 = 0.26;
const PUSH: f32 = 1.0;
/// Water less deep than this is a film, and deeper than this is not waded through but swum in.
const DEPTHS: std::ops::Range<f32> = 0.02..1.1;
/// Whoever moves further than this in a frame has been put somewhere else.
const JUMP: f32 = 1.0;

/// How far the player has come since their last step in the water.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Wade {
    from: Vec3,
    gone: f32,
    left: bool,
}

impl Wade {
    /// Follows `feet` to where they are now, `dt` seconds after the last time.
    pub(super) fn step(&mut self, scene: &mut Scene, feet: Vec3, dt: f32) {
        let Some((at, strength)) = self.tread(feet, dt) else {
            return;
        };
        if stands_in(scene, feet) {
            scene.push_water_ripple(WaterRippleImpulse::new(at.to_array(), RADIUS, strength));
        }
    }

    /// Where the next foot comes down, if it does now, and how hard.
    fn tread(&mut self, feet: Vec3, dt: f32) -> Option<(Vec2, f32)> {
        let way = (feet - self.from).with_y(0.0);
        self.from = feet;
        let far = way.length();
        if far > JUMP || far < 1e-5 || dt <= 0.0 {
            self.gone = if far > JUMP { 0.0 } else { self.gone };
            return None;
        }
        self.gone += far;
        if self.gone < STRIDE {
            return None;
        }
        self.gone %= STRIDE;
        self.left = !self.left;
        let way = way / far;
        let side = way.cross(Vec3::Y) * if self.left { -APART } else { APART };
        let at = feet + way * 0.12 + side;
        let pace = (far / dt / 2.5).clamp(0.3, 1.4);
        Some((Vec2::new(at.x, at.z), -PUSH * pace))
    }
}

/// Whether someone with their feet there stands in water that takes ripples.
fn stands_in(scene: &Scene, feet: Vec3) -> bool {
    scene.waters().iter().any(|water| {
        if !water.surface.ripples_sim || !scene.graph().world_visible(water.node) {
            return false;
        }
        let world = scene.world_matrix(water.node);
        let at = world.inverse().transform_point3(feet);
        // Water that lies on a ceiling has its other side up.
        world.transform_vector3(Vec3::Y).y > 0.9
            && at.x.abs() < water.size.x * 0.5
            && at.z.abs() < water.size.y * 0.5
            && DEPTHS.contains(&-at.y)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f32 = 1.0 / 60.0;

    fn walk(wade: &mut Wade, pace: f32, seconds: f32) -> Vec<(Vec2, f32)> {
        let from = wade.from;
        let frames = (seconds / TICK).round() as u32;
        (1..=frames)
            .filter_map(|k| wade.tread(from + Vec3::X * (pace * TICK * k as f32), TICK))
            .collect()
    }

    #[test]
    fn steps_fall_left_and_right_in_turn_and_harder_at_a_run() {
        let mut wade = Wade::default();
        let slow = walk(&mut wade, 1.5, 2.0);
        assert!((6..=8).contains(&slow.len()), "{}", slow.len());
        for pair in slow.windows(2) {
            assert!(pair[0].0.y * pair[1].0.y < 0.0, "{pair:?}");
        }
        let fast = walk(&mut wade, 4.0, 1.0);
        assert!(fast[1].1 < slow[1].1, "{fast:?} {slow:?}");
    }

    #[test]
    fn whoever_stands_still_or_is_put_elsewhere_makes_no_ring() {
        let mut wade = Wade::default();
        assert!(walk(&mut wade, 0.0, 5.0).is_empty());
        assert!(wade.tread(Vec3::new(40.0, 0.0, 3.0), TICK).is_none());
        assert_eq!(wade.gone, 0.0);
    }

    #[test]
    fn only_shallow_water_that_takes_ripples_is_waded_in() {
        let mut scene = Scene::new();
        let surface = WaterSurface::lake().with_ripples_sim(true);
        let water = |y: f32| {
            relic::core::Water::new(4.0, 4.0)
                .with_surface(surface)
                .with_transform(Transform::from_translation(Vec3::Y * y))
        };
        scene.add_water(water(0.14));
        assert!(stands_in(&scene, Vec3::ZERO));
        assert!(!stands_in(&scene, Vec3::X * 3.0), "beside it");
        assert!(!stands_in(&scene, Vec3::Y * 0.3), "on a stone");
        assert!(!stands_in(&scene, Vec3::Y * -2.0), "on the ground");
        let mut ceiling = Scene::new();
        let mut above = water(1.0);
        above.transform.rotation = Quat::from_rotation_x(std::f32::consts::PI);
        ceiling.add_water(above);
        assert!(!stands_in(&ceiling, Vec3::Y * 0.5));
    }
}
