//! A second light for the rooms that have a 1936: today's, and the lamps of that year which never
//! move on top of it. Lamps in the scene cost a headset more than everything else it draws; in the
//! lightmap and the probes they cost nothing. The flat game does without and keeps them all alive.

use std::path::PathBuf;

use relic::core::{BakeSettings, bake_irradiance_volume, bake_lightmaps};
use relic::prelude::*;

use super::{BakeQuality, BakedLight, LightStore, cache};
use crate::clock::Stopwatch;
use crate::zone::{BakedLights, BuildResult};

/// Whether the rooms get the light of 1936 as a second bake.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SecondLight {
    /// No: the lamps of that year stay in the scene.
    #[default]
    Off,
    /// Yes, baked or taken from where the first one is.
    On,
    /// Yes, and also written to `<folder>/<room>-1936.{png,bin}`, to be shipped.
    Export(PathBuf),
}

/// The brightest texel kept. Lamps hang close to a wall now and then; what is brighter than this is
/// white in the picture, and a larger scale would leave the dark corners too few steps.
const BRIGHTEST: f32 = 4.0;
/// How much brighter than it was baked a lamp must burn before the rest is added to the scene.
const MARGIN: f32 = 1.05;
/// How far from where it was baked a lamp is another one.
const SAME: f32 = 0.02;

/// A lamp that is in the second light.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lamp {
    at: Vec3,
    intensity: f32,
}

/// The second light of a scene that is ready to be shown.
#[derive(Clone, Debug)]
pub struct FilmLight {
    atlases: [(TextureId, f32); 2],
    /// The probes that are not in the scene.
    probes: IrradianceVolume,
    spots: Vec<Option<Lamp>>,
    points: Vec<Option<Lamp>>,
    shown: bool,
}

impl FilmLight {
    /// Shows the light of 1936 in `scene`, or today's. Call it before each frame: it does something
    /// only when the year changes.
    pub fn show(&mut self, scene: &mut Scene, film: bool) {
        if film == self.shown {
            return;
        }
        self.shown = film;
        let [from, to] = if film { [0, 1] } else { [1, 0] }.map(|at| self.atlases[at]);
        for at in 0..scene.meshes().len() {
            let mesh = &scene.meshes()[at];
            if mesh.lightmap.is_none_or(|map| map.texture != from.0) {
                continue;
            }
            let node = mesh.node;
            if let Some(map) = scene.mesh_mut(node).and_then(|m| m.lightmap.as_mut()) {
                (map.texture, map.intensity) = to;
            }
        }
        if let Some(probes) = &mut scene.irradiance_volume {
            std::mem::swap(probes, &mut self.probes);
        }
    }

    /// Whether the light of 1936 is in the scene.
    pub const fn is_shown(&self) -> bool {
        self.shown
    }

    /// What the spot light number `at`, which is at `place` and burns with `now`, has still to add
    /// to the light on the walls.
    pub fn spot_left(&self, at: usize, place: Vec3, now: f32) -> f32 {
        self.left(&self.spots, at, place, now)
    }

    /// Like [`Self::spot_left`] for the point light number `at`.
    pub fn point_left(&self, at: usize, place: Vec3, now: f32) -> f32 {
        self.left(&self.points, at, place, now)
    }

    fn left(&self, lamps: &[Option<Lamp>], at: usize, place: Vec3, now: f32) -> f32 {
        match lamps.get(at).copied().flatten() {
            Some(lamp) if self.shown && lamp.at.distance_squared(place) < SAME * SAME => {
                (now - lamp.intensity * MARGIN).max(0.0)
            }
            _ => now,
        }
    }
}

/// Bakes or loads the second light of the scene called `name`, which has its first one already:
/// `day`, laid out by `settings`. `lamps` sets the lamps of 1936 that never move, and puts out all
/// others. `None` when it is not wanted or was not shipped.
pub(super) fn second(
    name: &str,
    scene: &mut Scene,
    day: &BakedLight,
    lamps: fn(&mut Scene),
    settings: &BakeSettings,
    quality: BakeQuality,
    store: &LightStore<'_>,
) -> BuildResult<Option<FilmLight>> {
    if store.second == &SecondLight::Off {
        return Ok(None);
    }
    let name = format!("{name}-1936");
    let mut lit = scene.clone();
    only(&mut lit, lamps);
    let light = if quality == BakeQuality::Shipped {
        let Some(light) = cache::shipped(store.files, &name) else {
            eprintln!("warning: no shipped light for '{name}': its lamps stay in the scene");
            return Ok(None);
        };
        light
    } else {
        let bounds = [day.volume_min, day.volume_max].map(Vec3::from);
        let none = BakedLights::default();
        let key = cache::bake_key(
            &lit,
            &none,
            settings,
            bounds[0],
            bounds[1],
            day.volume_counts,
        );
        let label = quality.label();
        let file = format!("{name}-{label}-{:016x}", cache::on_top(key, day));
        let path = store.cache_dir.join(file);
        match cache::load(&path) {
            Some(light) => light,
            None => {
                let began = Stopwatch::start();
                let light = on_top(day, &lit, settings);
                eprintln!("  {name}: lamps traced ({:.1}s)", began.seconds());
                cache::store(store.cache_dir, &name, label, &path, &light)?;
                light
            }
        }
    };
    if let SecondLight::Export(folder) = store.second {
        cache::write(&folder.join(&name), &light)?;
    }
    Ok(prepare(scene, &lit, day, &light))
}

/// Leaves nothing in `scene` that gives light but the lamps.
fn only(scene: &mut Scene, lamps: fn(&mut Scene)) {
    lamps(scene);
    scene.set_environment(None);
    scene.ambient_light.intensity = 0.0;
    scene.hemisphere_light = None;
    scene.directional_light.intensity = 0.0;
    let nodes: Vec<NodeId> = scene.meshes().iter().map(|m| m.node).collect();
    for node in nodes {
        if let Some(material) = scene.material_mut(node) {
            material.emissive = 0.0;
        }
    }
}

/// `lit` with only those lamps that throw a shadow, or only those that throw none, which here as in
/// the game shine through everything.
fn part(lit: &Scene, shadows: bool) -> Scene {
    let mut scene = lit.clone();
    for lamp in scene.spot_lights_mut() {
        lamp.intensity *= f32::from(u8::from(lamp.cast_shadow == shadows));
    }
    for lamp in scene.point_lights_mut() {
        lamp.intensity *= f32::from(u8::from(lamp.cast_shadow == shadows));
    }
    if !shadows {
        let nodes: Vec<NodeId> = scene.meshes().iter().map(|m| m.node).collect();
        for node in nodes {
            if let Some(mesh) = scene.mesh_mut(node) {
                mesh.cast_shadow = false;
            }
        }
    }
    scene
}

/// The light `day` with that of the lamps in `lit` added to it, as the game would draw it: without
/// what they throw back from the walls.
fn on_top(day: &BakedLight, lit: &Scene, settings: &BakeSettings) -> BakedLight {
    let mut light = day.clone();
    let settings = settings.clone().with_bounces(0);
    let mut texels: Vec<[f32; 3]> = (day.rgba.as_chunks::<4>().0.iter())
        .map(|old| {
            std::array::from_fn(|c| {
                let old = f32::from(old[c]) / 255.0;
                relic::core::color::srgb_channel_to_linear(old) * day.intensity
            })
        })
        .collect();
    let bounds = [day.volume_min, day.volume_max].map(Vec3::from);
    for lit in [true, false].map(|shadows| part(lit, shadows)) {
        let maps = bake_lightmaps(&lit, &settings);
        if [maps.width(), maps.height()] != [day.width, day.height] {
            eprintln!("bake: the lamps of 1936 are laid out differently and are left out");
            continue;
        }
        for (value, more) in (texels.iter_mut().flatten()).zip(maps.texels().iter().flatten()) {
            *value += more;
        }
        let counts = day.volume_counts;
        let volume = bake_irradiance_volume(&lit, bounds[0], bounds[1], counts, &settings);
        for (probe, lamps) in light.probes.iter_mut().zip(super::probe_faces(&volume)) {
            for (value, more) in (probe.iter_mut().flatten()).zip(lamps.iter().flatten()) {
                *value += more;
            }
        }
    }
    (light.rgba, light.intensity) = super::encode(&texels, BRIGHTEST);
    light
}

/// Puts the second atlas into `scene` and keeps what else there is to show it.
fn prepare(
    scene: &mut Scene,
    lit: &Scene,
    day: &BakedLight,
    light: &BakedLight,
) -> Option<FilmLight> {
    let today = (scene.meshes().iter()).find_map(|m| m.lightmap)?.texture;
    if (light.width, light.height) != (day.width, day.height)
        || light.probes.len() != day.probes.len()
    {
        return None;
    }
    let texture = super::atlas(scene, light)?;
    let lamp = |at: Vec3, intensity: f32| (intensity > 0.0).then_some(Lamp { at, intensity });
    Some(FilmLight {
        atlases: [(today, day.intensity), (texture, light.intensity)],
        probes: super::volume(light),
        spots: (lit.spot_lights().iter())
            .map(|l| lamp(l.position, l.intensity))
            .collect(),
        points: (lit.point_lights().iter())
            .map(|l| lamp(l.position, l.intensity))
            .collect(),
        shown: false,
    })
}

#[cfg(test)]
impl FilmLight {
    /// A light that is shown and has the lamps of `scene` in it, for the tests of what is left.
    pub(crate) fn with_lamps_of(scene: &Scene) -> Self {
        let lamp = |at: Vec3, intensity: f32| (intensity > 0.0).then_some(Lamp { at, intensity });
        Self {
            atlases: [(TextureId::from_raw(0), 1.0); 2],
            probes: IrradianceVolume::new(Vec3::ZERO, Vec3::ONE, [2; 3]),
            spots: (scene.spot_lights().iter())
                .map(|l| lamp(l.position, l.intensity))
                .collect(),
            points: (scene.point_lights().iter())
                .map(|l| lamp(l.position, l.intensity))
                .collect(),
            shown: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::Files;
    use crate::zone::BakeSpec;

    const LAMP: Vec3 = Vec3::new(1.0, 2.0, 1.0);

    /// A floor, daylight, a lamp that is out today and one that moves in 1936.
    fn room() -> (Scene, BakeSpec) {
        let mut scene = crate::zone::blank_scene(0);
        scene.ambient_light = AmbientLight::new(0xffffff, 0.2);
        let look = StandardMaterial::from_hex(0x808080);
        scene.add(Mesh::new(PlaneGeometry::new(4.0, 4.0), look));
        for at in [LAMP, -LAMP] {
            let mut lamp = PointLight::new(at, 0xffffff, 1.0, 10.0);
            lamp.intensity = 0.0;
            scene.add_point_light(lamp);
        }
        let mut spec = BakeSpec::default().with_texels_per_unit(6.0);
        spec.film_lamps = Some(|scene| {
            if let Some(lamp) = scene.point_lights_mut().first_mut() {
                lamp.intensity = 2.0;
            }
        });
        (scene, spec)
    }

    fn lit(quality: BakeQuality, store: &LightStore<'_>) -> (Scene, Option<FilmLight>) {
        let (mut scene, spec) = room();
        let none = BakedLights::default();
        let (_, light) = super::super::light_scene_with_predecoded(
            "t", &mut scene, &none, &spec, quality, store, None,
        )
        .expect("lit");
        (scene, light)
    }

    /// The light on the floor, summed up, and that of the first probe.
    fn light_in(scene: &Scene) -> (f32, f32) {
        let map = scene.meshes()[0].lightmap.expect("lightmap");
        let texels = scene.texture(map.texture).expect("atlas").rgba();
        let floor = (texels.as_chunks::<4>().0.iter())
            .map(|t| relic::core::color::srgb_channel_to_linear(f32::from(t[1]) / 255.0))
            .sum::<f32>();
        let probes = scene.irradiance_volume.as_ref().expect("probes");
        let probe = probes.probe([0; 3]).expect("probe").mean()[1];
        (floor * map.intensity, probe)
    }

    #[test]
    fn the_lamps_of_1936_come_and_go_with_the_year() {
        let dir = std::env::temp_dir().join(format!("slidepark-film-{}", std::process::id()));
        let files = Files::default();
        let plain = LightStore::new(&dir, &files);
        let (today, none) = lit(BakeQuality::Draft, &plain);
        assert!(none.is_none());

        let export = SecondLight::Export(dir.join("bake"));
        let store = LightStore {
            second: &export,
            ..plain
        };
        let (mut scene, light) = lit(BakeQuality::Draft, &store);
        let mut light = light.expect("a second light");
        // The lamps in the scene are as they were, and so is today.
        assert!(scene.point_lights().iter().all(|l| l.intensity == 0.0));
        assert_eq!(light_in(&scene), light_in(&today));
        light.show(&mut scene, true);
        let (floor, probe) = light_in(&scene);
        assert!(
            floor > light_in(&today).0 * 1.2,
            "{floor}, {:?}",
            light_in(&today)
        );
        assert!(probe > light_in(&today).1);
        light.show(&mut scene, false);
        assert_eq!(light_in(&scene), light_in(&today));

        // What is exported is what a shipped game shows, without tracing anything.
        let store = LightStore {
            export: Some(&dir),
            ..store
        };
        let (mut baked, light) = lit(BakeQuality::Final, &store);
        light.expect("baked").show(&mut baked, true);
        let shipped = Files::disk(&dir);
        let store = LightStore {
            second: &SecondLight::On,
            ..LightStore::new(&dir, &shipped)
        };
        let (mut scene, light) = lit(BakeQuality::Shipped, &store);
        light.expect("shipped").show(&mut scene, true);
        assert_eq!(light_in(&scene), light_in(&baked));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_baked_lamp_adds_only_what_was_not_baked() {
        let (mut scene, _) = room();
        scene.point_lights_mut()[0].intensity = 2.0;
        let mut light = FilmLight::with_lamps_of(&scene);
        assert_eq!(light.point_left(0, LAMP, 2.0), 0.0);
        assert_eq!(light.point_left(0, LAMP, 1.5), 0.0);
        assert!((light.point_left(0, LAMP, 5.0) - 2.9).abs() < 1e-5);
        assert_eq!(light.point_left(0, LAMP + Vec3::X, 2.0), 2.0);
        assert_eq!(light.point_left(1, -LAMP, 3.0), 3.0);
        assert_eq!(light.spot_left(0, LAMP, 3.0), 3.0);
        light.shown = false;
        assert_eq!(light.point_left(0, LAMP, 2.0), 2.0);
    }
}
