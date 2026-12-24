//! The lamps of the third lap on the headset. Its rooms have more of them than a headset shades
//! at once, and one that is switched off when another gets brighter blinks. Here the lamps that
//! matter least to the player fade out before they go, and one lamp a room throws shadows. In a room
//! whose light of 1936 is baked, only what burns brighter than it was baked, or somewhere else, is
//! left to choose from.

use relic::prelude::*;

use super::air::Filled;
use crate::bake::FilmLight;

/// What a room or ride may spend on lamps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Plan {
    /// How many burn at once, the one with the shadow and those without.
    lamps: usize,
    /// The spot light that may throw a shadow, if any of them is worth it.
    shadow: Option<usize>,
}

impl Plan {
    /// The plan for the scene called `name`; `None` for the rooms and rides of the first two laps.
    fn of(name: &str) -> Option<Self> {
        let lamps = match name {
            // One lamp for each of twelve rooms that are all seen at once. None reaches further
            // than its own room, so that a wall has the light of two or three.
            "hotel" => 16,
            "house" | "pier" | "miniature" => 8,
            "slide-greenhouse-house"
            | "film-house-pier"
            | "beam-pier-house"
            | "corridor-house-hotel"
            | "beam-hotel-house"
            | "model-house-miniature"
            | "beam-miniature-house" => 4,
            _ => return None,
        };
        // The projector of the picture house shines over everybody's head, onto its screen.
        let shadow = (name != "house").then_some(0);
        Some(Self { lamps, shadow })
    }
}

/// Whether the lamps of the scene called `name` are chosen here, and not by the cap on the lamps
/// of the older rooms.
pub(super) fn are_chosen(name: &str) -> bool {
    Plan::of(name).is_some()
}

/// The spot light of a room that shows nothing where the light of 1936 is baked, and costs as much as
/// any: what the projector of the picture house shines on is its screen, and the picture there has a
/// light of its own.
const SHOWS_NOTHING: [(&str, usize); 1] = [("house", 0)];
/// A lamp that reaches no further than this lights something on a table.
const ON_A_TABLE: f32 = 1.0;
/// From how near such a lamp burns as it should, and from how far nobody misses it.
const BENT_OVER: (f32, f32) = (0.5, 0.8);

/// How many lamps a room has room for whose others are baked: one that throws a shadow, or a follow
/// spot, and one that a puzzle has switched on.
const BESIDE_BAKED: usize = 2;
/// Most lamps of one scene that are looked after.
const MOST: usize = 32;
/// By how much a lamp must matter more than the first one left out to burn as bright as it should.
const FADE: f32 = 0.35;

/// How bright a lamp is meant to be, how much of that is not baked, and what was made of it.
#[derive(Clone, Copy, Debug, Default)]
struct Lamp {
    full: f32,
    live: f32,
    left: f32,
}

/// What is written for a lamp that is out because there is no room for it. It is as dark as zero, and
/// can be told from the zero of a lamp that the game has switched off.
const OUT: f32 = -0.0;

impl Lamp {
    /// Takes note of a lamp that burns with `now`: if that is not what was left of it, the game has
    /// set it since.
    fn meet(&mut self, now: f32) {
        if now.to_bits() != self.left.to_bits() {
            self.full = now;
        }
    }

    /// What is left of it with this `share` of its light.
    fn keep(&mut self, share: f32) -> f32 {
        let left = self.live * share;
        self.left = if left > 0.0 { left } else { OUT };
        self.left
    }
}

/// Fades the lamps that a scene cannot afford. It remembers how bright they were meant to be: many
/// are set once, when their room is built.
#[derive(Debug, Default)]
pub struct Dimmer {
    /// Fewer lamps than planned, for measuring.
    limit: Option<usize>,
    /// Seconds since the last time it chose.
    pub(super) dt: f32,
    scenes: Vec<Chosen>,
}

/// What was done to the scene called `name`.
#[derive(Debug)]
struct Chosen {
    name: &'static str,
    lamps: [Lamp; MOST],
    /// The spot lights, one bit for each, that throw no shadow here but would.
    unshadowed: u64,
    air: Filled,
}

impl Dimmer {
    /// Never leaves more than `limit` lamps on.
    #[must_use]
    pub const fn with_limit(mut self, limit: Option<usize>) -> Self {
        self.limit = limit;
        self
    }

    /// Notes that `dt` seconds have passed since it last chose. Call it before each frame.
    pub const fn after(&mut self, dt: f32) -> &mut Self {
        self.dt = dt;
        self
    }

    /// Chooses the lamps of `scene`, the zone or link called `name`, for a player with the eyes at
    /// `eye`. Call it before each frame, once the game has set them. `baked` is the light of 1936 if
    /// the scene has one, and whether it is that year: here it is put into the scene, and what it
    /// shows is taken from the lamps, never one without the other.
    pub fn choose(
        &mut self,
        scene: &mut Scene,
        name: &'static str,
        eye: Vec3,
        baked: Option<(&mut FilmLight, bool)>,
    ) {
        let Some(plan) = Plan::of(name) else {
            return;
        };
        let at = (self.scenes.iter().position(|known| known.name == name)).unwrap_or_else(|| {
            self.scenes.push(Chosen {
                name,
                lamps: [Lamp::default(); MOST],
                unshadowed: 0,
                air: Filled::default(),
            });
            self.scenes.len() - 1
        });
        let Chosen {
            lamps,
            unshadowed,
            air,
            ..
        } = &mut self.scenes[at];
        air.fill(scene, name);
        let mut scores = [0.0_f32; MOST];
        let baked = baked.and_then(|(light, film)| {
            light.show(scene, film, (eye, self.dt));
            let light: &FilmLight = light;
            light.is_shown().then_some(light)
        });
        let most = baked.map_or(plan.lamps, |_| BESIDE_BAKED);
        let mut free = self.limit.map_or(most, |limit| limit.min(most));
        for (at, light) in scene.spot_lights_mut().iter_mut().enumerate() {
            if light.cast_shadow && plan.shadow != Some(at) {
                light.cast_shadow = false;
                *unshadowed |= 1_u64.checked_shl(at as u32).unwrap_or(0);
            }
        }
        let spots = scene.spot_lights().len();
        let idle =
            (baked.and(SHOWS_NOTHING.iter().find(|(room, _)| *room == name))).map(|(_, at)| *at);
        for (at, (light, (lamp, score))) in (scene.spot_lights().iter())
            .zip(lamps.iter_mut().zip(&mut scores))
            .enumerate()
        {
            lamp.meet(light.intensity);
            lamp.live = match baked {
                Some(_) if idle == Some(at) => 0.0,
                Some(baked) => baked.spot_left(at, light.position, lamp.full),
                None => lamp.full,
            };
            // The shadow stays, whatever it costs.
            if !light.cast_shadow {
                *score = matters(lamp.live, light.position, eye);
            } else if lamp.live > 0.0 {
                free = free.saturating_sub(1);
            }
        }
        for (at, (light, (lamp, score))) in (scene.point_lights().iter())
            .zip((lamps.iter_mut().zip(&mut scores)).skip(spots))
            .enumerate()
        {
            lamp.meet(light.intensity);
            lamp.live = baked.map_or(lamp.full, |b| {
                b.point_left(at, light.position, lamp.full) * worth(light, eye)
            });
            *score = matters(lamp.live, light.position, eye);
        }
        let first_out = nth(&scores, free);
        for (at, light) in scene.spot_lights_mut().iter_mut().enumerate().take(MOST) {
            let share = if light.cast_shadow {
                1.0
            } else {
                share(scores[at], first_out)
            };
            light.intensity = lamps[at].keep(share);
        }
        let points = scene.point_lights_mut().iter_mut();
        for (light, (lamp, score)) in points.zip(lamps.iter_mut().zip(scores).skip(spots)) {
            light.intensity = lamp.keep(share(score, first_out));
        }
    }

    /// Puts back what was done to `scene`, the zone or link called `name`, when its lamps are not
    /// chosen any longer: many of them are set only once. What the game has set since stays, and so
    /// does a scene that was built again in the meantime.
    pub fn release(&mut self, scene: &mut Scene, name: &str) {
        let Some(at) = self.scenes.iter().position(|known| known.name == name) else {
            return;
        };
        let mut done = self.scenes.swap_remove(at);
        done.air.clear(scene);
        let spots = scene.spot_lights().len();
        for (at, light) in scene.spot_lights_mut().iter_mut().enumerate() {
            let bit = 1_u64.checked_shl(at as u32).unwrap_or(0);
            light.cast_shadow |= done.unshadowed & bit != 0;
        }
        let spots_of = scene.spot_lights_mut().iter_mut().map(|l| &mut l.intensity);
        for (now, lamp) in spots_of.zip(&mut done.lamps) {
            lamp.meet(*now);
            *now = lamp.full;
        }
        let points_of = scene
            .point_lights_mut()
            .iter_mut()
            .map(|l| &mut l.intensity);
        for (now, lamp) in points_of.zip(done.lamps.iter_mut().skip(spots)) {
            lamp.meet(*now);
            *now = lamp.full;
        }
    }
}

/// How much a lamp matters to somebody at `eye`.
fn matters(intensity: f32, at: Vec3, eye: Vec3) -> f32 {
    intensity.max(0.0) / (1.0 + at.distance_squared(eye))
}

/// How much of its light somebody at `eye` would miss.
fn worth(light: &PointLight, eye: Vec3) -> f32 {
    if light.range > ON_A_TABLE {
        return 1.0;
    }
    let (near, far) = BENT_OVER;
    let there = ((far - light.position.distance(eye)) / (far - near)).clamp(0.0, 1.0);
    there * there * (3.0 - 2.0 * there)
}

/// How much of its light a lamp keeps that matters as much as `score`, when the most important one
/// for which there is no room matters as much as `first_out`.
fn share(score: f32, first_out: f32) -> f32 {
    if first_out <= 0.0 {
        return 1.0;
    }
    let over = ((score - first_out) / (score * FADE).max(1e-9)).clamp(0.0, 1.0);
    over * over * (3.0 - 2.0 * over)
}

/// The largest of `scores` after the `n` largest.
fn nth(scores: &[f32; MOST], n: usize) -> f32 {
    let mut sorted = *scores;
    sorted.sort_unstable_by(|a, b| b.total_cmp(a));
    sorted.get(n).copied().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::blank_scene;

    const RIDE: &str = "corridor-house-hotel";

    /// A row of lamps four metres apart along `x`.
    fn row(count: usize) -> Scene {
        let mut scene = blank_scene(0);
        for at in 0..count {
            let place = Vec3::X * (at as f32 * 4.0);
            scene.add_point_light(PointLight::new(place, 0xffffff, 1.5, 3.4));
        }
        scene
    }

    fn lit(scene: &Scene) -> Vec<f32> {
        scene.point_lights().iter().map(|l| l.intensity).collect()
    }

    #[test]
    fn lamps_nearby_burn_and_no_more_than_planned() {
        let (mut scene, mut dimmer) = (row(12), Dimmer::default());
        dimmer.choose(&mut scene, RIDE, Vec3::X * 13.0, None);
        let lit = lit(&scene);
        assert!(lit.iter().filter(|i| **i > 0.0).count() <= 4, "{lit:?}");
        assert_eq!(lit[3], 1.5);
        assert_eq!(lit[9], 0.0);
    }

    #[test]
    fn no_lamp_jumps_while_one_rides_past_and_all_come_back() {
        let (mut scene, mut dimmer) = (row(12), Dimmer::default());
        let mut before = None;
        for step in 0..2200 {
            dimmer.choose(&mut scene, RIDE, Vec3::X * (step as f32 * 0.02), None);
            let now = lit(&scene);
            if let Some(before) = before.replace(now.clone()) {
                for (a, b) in before.iter().zip(&now) {
                    assert!((a - b).abs() < 0.06, "{a} to {b} at {step}");
                }
            }
        }
        dimmer.choose(&mut scene, RIDE, Vec3::ZERO, None);
        assert_eq!(lit(&scene)[0], 1.5);
    }

    #[test]
    fn a_lamp_the_game_sets_is_taken_as_it_is() {
        let (mut scene, mut dimmer) = (row(12), Dimmer::default());
        dimmer.choose(&mut scene, RIDE, Vec3::ZERO, None);
        assert_eq!(lit(&scene)[11], 0.0);
        scene.point_lights_mut()[11].intensity = 900.0;
        dimmer.choose(&mut scene, RIDE, Vec3::ZERO, None);
        assert_eq!(lit(&scene)[11], 900.0);
        // Switched off while there is no room for it.
        scene.point_lights_mut()[0].intensity = 1.5;
        dimmer.choose(&mut scene, RIDE, Vec3::X * 44.0, None);
        assert_eq!(lit(&scene)[0], 0.0);
        scene.point_lights_mut()[0].intensity = 0.0;
        for x in [44.0, 0.0] {
            dimmer.choose(&mut scene, RIDE, Vec3::X * x, None);
            assert_eq!(lit(&scene)[0], 0.0);
        }
    }

    #[test]
    fn one_spot_throws_a_shadow_and_it_never_fades() {
        let mut scene = row(6);
        for power in [0.5, 400.0] {
            let light = SpotLight::look_at(Vec3::Y * 9.0, Vec3::ZERO, 0xffffff, power, 20.0, 0.6);
            scene.add_spot_light(light.with_cast_shadow(true));
        }
        let mut dimmer = Dimmer::default().with_limit(Some(2));
        dimmer.choose(&mut scene, "pier", Vec3::ZERO, None);
        let spots = scene.spot_lights();
        assert_eq!((spots[0].cast_shadow, spots[1].cast_shadow), (true, false));
        assert_eq!((spots[0].intensity, spots[1].intensity), (0.5, 400.0));
        assert!(lit(&scene).iter().all(|i| *i == 0.0));
    }

    #[test]
    fn what_is_baked_burns_only_on_the_walls() {
        let mut scene = row(4);
        let light = SpotLight::look_at(Vec3::Y * 9.0, Vec3::ZERO, 0xffffff, 40.0, 20.0, 0.6);
        scene.add_spot_light(light.with_cast_shadow(true));
        let mut baked = FilmLight::with_lamps_of(&scene);
        let mut dimmer = Dimmer::default();
        for _ in 0..3 {
            dimmer.choose(&mut scene, "hotel", Vec3::ZERO, Some((&mut baked, true)));
            assert_eq!(lit(&scene), [0.0; 4]);
            assert_eq!(scene.spot_lights()[0].intensity, 0.0);
        }
        // One that the game makes brighter, and one that it moves.
        scene.point_lights_mut()[2].intensity = 11.0;
        scene.point_lights_mut()[1].position.y = 2.0;
        dimmer.choose(&mut scene, "hotel", Vec3::ZERO, Some((&mut baked, true)));
        assert!(lit(&scene)[2] > 9.0 && lit(&scene)[1] == 1.5);
        // Back in today, whose light has none of them, they burn as they are set.
        dimmer.choose(&mut scene, "hotel", Vec3::ZERO, None);
        assert_eq!(lit(&scene), [1.5, 1.5, 11.0, 1.5]);
        assert_eq!(scene.spot_lights()[0].intensity, 40.0);
        assert!(scene.spot_lights()[0].cast_shadow);
    }

    #[test]
    fn lamps_that_are_not_chosen_any_longer_burn_as_they_were_set() {
        let mut scene = row(12);
        for _ in 0..2 {
            let light = SpotLight::look_at(Vec3::Y * 9.0, Vec3::ZERO, 0xffffff, 5.0, 20.0, 0.6);
            scene.add_spot_light(light.with_cast_shadow(true));
        }
        let mut dimmer = Dimmer::default();
        for x in [0.0, 40.0] {
            dimmer.choose(&mut scene, RIDE, Vec3::X * x, None);
        }
        assert!(lit(&scene).contains(&0.0) && !scene.spot_lights()[1].cast_shadow);
        // The game switches one off in between.
        scene.point_lights_mut()[4].intensity = 0.0;
        for _ in 0..2 {
            dimmer.release(&mut scene, RIDE);
            let now = lit(&scene);
            assert!((now.iter().enumerate()).all(|(at, i)| *i == if at == 4 { 0.0 } else { 1.5 }));
            assert!((scene.spot_lights().iter()).all(|l| l.cast_shadow && l.intensity == 5.0));
        }
    }

    #[test]
    fn older_rooms_are_left_alone() {
        let mut scene = row(12);
        Dimmer::default().choose(&mut scene, "whale", Vec3::ZERO, None);
        assert!(lit(&scene).iter().all(|i| *i == 1.5));
        assert!(!are_chosen("whale") && are_chosen("hotel"));
    }

    #[test]
    fn every_plan_is_for_a_place_there_is() {
        let known = |name: &str| {
            crate::world::zone_index(name).is_some() || crate::world::link_index(name).is_some()
        };
        for name in [
            "hotel",
            "house",
            "pier",
            "miniature",
            "slide-greenhouse-house",
            "film-house-pier",
            "beam-pier-house",
            RIDE,
            "beam-hotel-house",
            "model-house-miniature",
            "beam-miniature-house",
        ] {
            assert!(known(name) && are_chosen(name), "{name}");
        }
    }
}
