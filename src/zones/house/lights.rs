//! The light in the house in 1936: the projector, the lamps on the walls, and the screen. While
//! something is on that nobody has seen, the lamps go down, and what is left comes from the screen in
//! front and from the booth behind: rims on hats and gloves, and the dark between the rows.

use relic::prelude::*;

use super::premiere;
use super::state::House;
use crate::interact::film::Year;
use crate::shared::Shared;
use crate::zones::cinema::hash;

/// The cinema's two lamps, in the order it makes them: the projector, and the sun through its roof.
const LAMPS: (usize, usize) = (0, 1);
/// The projector's lamp in the film, and as the cinema has it.
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
const WARM: [f32; 3] = [1.0, 0.871, 0.716];

/// What a lamp of [`GLOWS`] burns with.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// What the screen gives back: it flickers.
    Screen,
    /// A lamp of the house.
    House,
}

/// Light that is only there on a night with a film on: from where, how much and how far.
const GLOWS: [(Kind, Vec3, f32, f32); 7] = [
    (Kind::Screen, Vec3::new(-2.2, 3.0, -7.6), 3.4, 8.0),
    (Kind::Screen, Vec3::new(2.2, 3.0, -7.6), 3.4, 8.0),
    // Over either side door.
    (Kind::House, Vec3::new(-5.7, 3.5, -4.4), 2.2, 6.0),
    (Kind::House, Vec3::new(5.7, 3.5, -4.4), 2.2, 6.0),
    // In front of the hoist, for whoever holds the reel out there.
    (Kind::House, Vec3::new(-0.3, 2.35, 8.0), 0.9, 4.5),
    // The two lamps in the ceiling under the balcony, onto the backs of the seats.
    (Kind::House, Vec3::new(-3.5, 3.2, 8.6), 3.1, 11.0),
    (Kind::House, Vec3::new(3.5, 3.2, 8.6), 3.1, 11.0),
];
/// What the screen throws as far as the last row, past the arch it hangs in. It only shows when the
/// lamps are down: from where, whereto, how much, and how wide.
const FAR: (Vec3, Vec3, f32, (f32, f32)) = (
    Vec3::new(0.0, 4.3, -9.8),
    Vec3::new(0.0, 2.0, 4.0),
    30.0,
    (0.42, 0.88),
);
/// The film's own white, and what it throws into the house once it is in colour.
const SILVER: [f32; 3] = [1.0, 0.96, 0.90];
const SUNSET: [f32; 3] = [1.0, 0.72, 0.47];

/// How much of the light of the lamps is left when they are down: baked, and what is seen of the
/// lamps themselves.
const DOWN: (f32, f32) = (0.27, 0.08);

/// What spills out of the booth besides the picture, over the balcony and down on the front rows.
/// It hangs in front of the balcony, which would throw no shadow. Where from, whereto, how much, and how wide.
const SPILL: (Vec3, Vec3, f32, (f32, f32)) = (
    Vec3::new(0.6, 5.7, 6.1),
    Vec3::new(0.0, 0.9, -2.2),
    45.0,
    (0.36, 0.64),
);

/// Hangs the lamps up, all of them out. Returns the first, and the one of the screen.
pub fn hang(scene: &mut Scene) -> (usize, usize) {
    let mut first = usize::MAX;
    for (_, at, _, far) in GLOWS {
        first = first.min(scene.add_point_light(PointLight::new(at, 0xffe6c4, 0.0, far)));
    }
    let (from, to, _, (inner, outer)) = FAR;
    let far = SpotLight::look_at(from, to, 0xffffff, 0.0, 36.0, outer).with_angles(inner, outer);
    (first, scene.add_spot_light(far))
}

/// The light of 1936 that is baked, with the lamps up: those on the walls, and the screen as bright as
/// it gets. The lamp over the hoist comes with the first reel and blinks while the hoist waits for one,
/// so there is a light for each way it burns. When the lamps are down there is one more, and one for
/// either height at which they stay on the last evening: both have the screen as well, as far as the last
/// row.
pub const BAKED: &[fn(&mut Scene) -> f32] = &[
    |scene| lit(scene, HOIST.0),
    |scene| lit(scene, HOIST.1),
    |scene| lit(scene, 0.0),
    dark,
    |scene| evening(scene, premiere::stay_up()[0]),
    |scene| evening(scene, premiere::stay_up()[1]),
];

/// Sets the lamps to what is baked, with so much of the one over the `hoist`.
fn lit(scene: &mut Scene, hoist: f32) -> f32 {
    for lamp in scene.spot_lights_mut() {
        let over_it = lamp.position == super::props::LAMP;
        lamp.intensity = if over_it { hoist } else { 0.0 };
    }
    for lamp in scene.point_lights_mut() {
        let known = GLOWS.iter().find(|(_, at, ..)| *at == lamp.position);
        lamp.intensity = known.map_or(0.0, |(.., bright, _)| *bright);
        if let Some((Kind::Screen, ..)) = known {
            lamp.color = SILVER;
            lamp.intensity *= SHINES;
        }
    }
    1.0
}

/// Sets the lamps to what is left when those of the house are down. The screen is baked in the hue of
/// the sunset it ends with, and as bright as between silver and that: on grey film nobody sees a hue.
fn dark(scene: &mut Scene) -> f32 {
    const HUE: f32 = 1.13;
    /// A little more than is left of the lamps in the end: for a new scene they stay up a little.
    const LAMPS: f32 = 0.125;
    for lamp in scene.spot_lights_mut() {
        lamp.intensity = 0.0;
    }
    if let Some(lamp) = scene.spot_lights_mut().get_mut(self::LAMPS.1) {
        spill(lamp, SHINES);
    }
    for lamp in scene.spot_lights_mut() {
        if lamp.position == FAR.0 {
            lamp.color = SUNSET;
            lamp.intensity = FAR.2 * SHINES * HUE;
        } else if lamp.position == super::props::LAMP {
            lamp.intensity = HOIST.0;
        }
    }
    for lamp in scene.point_lights_mut() {
        let known = GLOWS.iter().find(|(_, at, ..)| *at == lamp.position);
        lamp.intensity = match known {
            Some((Kind::Screen, _, bright, _)) => {
                lamp.color = SUNSET;
                bright * SHINES * 1.5 * HUE
            }
            Some((Kind::House, _, bright, _)) => bright * LAMPS,
            None => 0.0,
        };
    }
    DOWN.0
}

/// Sets the lamps to the last evening, with those of the house so far `up` and the sunset on the screen.
fn evening(scene: &mut Scene, up: f32) -> f32 {
    let down = 1.0 - up;
    for lamp in scene.spot_lights_mut() {
        lamp.intensity = 0.0;
    }
    if let Some(lamp) = scene.spot_lights_mut().get_mut(LAMPS.1) {
        spill(lamp, SHINES * down);
    }
    for lamp in scene.spot_lights_mut() {
        if lamp.position == FAR.0 {
            lamp.color = SUNSET;
            lamp.intensity = FAR.2 * SHINES * down;
        } else if lamp.position == super::props::LAMP {
            lamp.intensity = HOIST.0;
        }
    }
    for lamp in scene.point_lights_mut() {
        let known = GLOWS.iter().find(|(_, at, ..)| *at == lamp.position);
        lamp.intensity = match known {
            Some((Kind::Screen, _, bright, _)) => {
                lamp.color = SUNSET;
                bright * SHINES * (1.0 + 0.5 * down)
            }
            Some((Kind::House, _, bright, _)) => bright * (DOWN.1 + (1.0 - DOWN.1) * up),
            None => 0.0,
        };
    }
    DOWN.0 + (1.0 - DOWN.0) * up
}

/// Makes `lamp` what spills out of the booth, with `bright` of it.
fn spill(lamp: &mut SpotLight, bright: f32) {
    let (from, to, full, (inner, outer)) = SPILL;
    lamp.position = from;
    lamp.direction = (to - from).normalize_or(Vec3::NEG_Z);
    (lamp.inner_angle, lamp.outer_angle) = (inner, outer);
    lamp.color = WHITE;
    // Without one it leaves no trace in the air.
    lamp.cast_shadow = false;
    lamp.intensity = full * bright;
}

/// What the lamp over the hoist burns with, and what is left of that while it blinks.
pub const HOIST: (f32, f32) = (9.0, 3.0);
/// How bright the screen is baked: a little less than it gets, so that nothing is left to add.
const SHINES: f32 = 0.96;

/// The lamps that change with the evening.
#[derive(Debug)]
pub struct Lights {
    /// The first of [`GLOWS`].
    first: usize,
    /// The lamp of [`FAR`].
    far: usize,
    /// The sun, as the cinema has it.
    sun: Option<SpotLight>,
    /// Everything with baked light on it and how much, and that of the probes.
    baked: Vec<(NodeId, f32)>,
    probes: f32,
    /// What is seen of the lamps of the house.
    burning: Vec<(NodeId, f32)>,
    /// How far the lamps were up when they were last set.
    set: Shared<f32>,
}

impl Lights {
    /// Finds everything in `scene`, whose light is baked and which is all there.
    pub fn find(scene: &Scene, (first, far): (usize, usize)) -> Self {
        let baked = (scene.meshes().iter())
            .filter_map(|mesh| Some((mesh.node, mesh.lightmap?.intensity)))
            .collect();
        let burning = ["sconce-lit", "sconce-dead", "soffit-lit"]
            .into_iter()
            .flat_map(|name| crate::interact::kit::find(scene, name))
            .filter_map(|node| {
                let mesh = scene.meshes().iter().find(|mesh| mesh.node == node)?;
                Some((node, mesh.material.emissive))
            })
            .collect();
        Self {
            first,
            far,
            sun: scene.spot_lights().get(LAMPS.1).copied(),
            baked,
            probes: scene
                .irradiance_volume
                .as_ref()
                .map_or(1.0, |v| v.intensity),
            burning,
            set: Shared::new(1.0),
        }
    }

    /// Turns everything to how it is with `house`, after the cinema has set it for today.
    pub fn draw(&self, scene: &mut Scene, house: &House) {
        let film = house.year == Year::Film;
        let up = if film { house.lamps() } else { 1.0 };
        let dark = 1.0 - up;
        let frame = (house.time * 12.0).max(0.0) as u32;
        let flicker = hash(frame, 17);
        let shines = 0.82 + 0.18 * flicker;
        let colour = house.gala.colour();
        let screen = std::array::from_fn(|k| SILVER[k] + (SUNSET[k] - SILVER[k]) * colour);
        let lamps = scene.spot_lights_mut();
        if let Some(projector) = lamps.get_mut(LAMPS.0) {
            projector.color = if film { WHITE } else { WARM };
            if film {
                // Its haze lies over the picture, which has none to spare while it is dark.
                projector.intensity *= 1.25 - 0.7 * dark;
            }
        }
        // The roof is whole, so there is no sun, and its lamp is free for what the booth spills.
        if let (Some(lamp), Some(sun)) = (lamps.get_mut(LAMPS.1), &self.sun) {
            if film {
                spill(lamp, dark * (0.9 + 0.1 * flicker));
            } else {
                *lamp = SpotLight {
                    intensity: lamp.intensity,
                    ..*sun
                };
            }
        }
        if let Some(lamp) = lamps.get_mut(self.far) {
            lamp.color = screen;
            lamp.intensity = if film { FAR.2 * shines * dark } else { 0.0 };
        }
        let points = scene.point_lights_mut().iter_mut().skip(self.first);
        for (lamp, (kind, _, bright, _)) in points.zip(GLOWS) {
            lamp.intensity = match (film, kind) {
                (false, _) => 0.0,
                (true, Kind::Screen) => bright * shines * (1.0 + 0.5 * dark),
                (true, Kind::House) => bright * (DOWN.1 + (1.0 - DOWN.1) * up),
            };
            if kind != Kind::House {
                lamp.color = screen;
            }
        }
        if film {
            for (node, full) in &self.burning {
                if let Some(material) = scene.material_mut(*node) {
                    material.emissive = full * (DOWN.1 + (1.0 - DOWN.1) * up);
                }
            }
        }
        // Everything baked at once is a lot to touch: only in steps nobody sees.
        let up = (up * 48.0).round() / 48.0;
        if self.set.replace(up) == up {
            return;
        }
        let left = DOWN.0 + (1.0 - DOWN.0) * up;
        for (node, full) in &self.baked {
            if let Some(mesh) = scene.mesh_mut(*node)
                && let Some(map) = &mut mesh.lightmap
            {
                map.intensity = full * left;
            }
        }
        if let Some(volume) = &mut scene.irradiance_volume {
            volume.intensity = self.probes * left;
        }
    }
}
