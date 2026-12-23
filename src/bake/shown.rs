//! The second light of a room in the game: which of its atlases, probes and reflections are in the
//! scene, and what the lamps have still to add to them.

use relic::prelude::*;

/// How much brighter than it was baked a lamp must burn before the rest is added to the scene.
const MARGIN: f32 = 1.05;
/// How much of what was baked of it a lamp must burn with for the light it is in to be shown.
const BURNS: f32 = 0.5;
/// How far from where it was baked a lamp is another one.
const SAME: f32 = 0.02;
/// The scene's share of the brightness of its reflections; the map's own makes up for it. The
/// engine measures its studio lights by the first, and there are none here.
const FAINT: f32 = 1e-4;

/// A lamp that is baked: where, and how bright.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lamp {
    at: Vec3,
    intensity: f32,
}

impl Lamp {
    fn new(at: Vec3, intensity: f32) -> Option<Self> {
        (intensity > 0.0).then_some(Self { at, intensity })
    }
}

/// What a room makes of its baked light: some turn it down and up again. A room knows only the light
/// it was built with, so what it writes is a share of `full`, that of today.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Level {
    full: f32,
    share: f32,
    left: f32,
}

impl Level {
    const fn new(full: f32) -> Self {
        Self {
            full,
            share: 1.0,
            left: full,
        }
    }

    /// Reads what is there `now`. Whether the room has written it since [`Self::write`].
    fn read(&mut self, now: f32) -> bool {
        let fresh = now.to_bits() != self.left.to_bits();
        if fresh {
            self.share = now / self.full.max(1e-6);
            self.left = now;
        }
        fresh
    }

    /// What to put there for a light as strong as `full` with this `share` of it. For the light of
    /// 1936 it is the number next to it, which no room writes itself: a room that goes back to all
    /// of its light would write just what is there, and seem to have written nothing.
    fn write(&mut self, full: f32, share: f32, film: bool) -> f32 {
        let level = full * share;
        self.left = if film { level.next_up() } else { level };
        self.left
    }
}

/// One light a room can be shown in: today's, or 1936 with certain lamps on.
#[derive(Clone, Debug)]
pub(super) struct Look {
    pub(super) texture: TextureId,
    pub(super) intensity: f32,
    /// How much of today's light is in it.
    pub(super) daylight: f32,
    /// Its probes, while they are not in the scene.
    pub(super) probes: Option<IrradianceVolume>,
    /// What there is to reflect, and how much of it the scene shows.
    mirror: (Option<EnvironmentConfig>, f32),
    spots: Vec<Option<Lamp>>,
    points: Vec<Option<Lamp>>,
    /// Something small that wears the light, for [`FilmLight::hidden`].
    sample: Scene,
}

/// A scene with something small that wears `texture` of `scene` and reflects `mirror`.
fn sample(scene: &Scene, texture: TextureId, mirror: Option<EnvironmentConfig>) -> Scene {
    let mut sample = Scene::new();
    sample.set_environment(mirror);
    if let Some(atlas) = scene.texture(texture) {
        let map = Lightmap::new(sample.add_texture(atlas.clone()));
        let look = StandardMaterial::from_hex(0x808080);
        let node = sample.add(Mesh::new(PlaneGeometry::new(0.01, 0.01), look));
        if let Some(mesh) = sample.mesh_mut(node) {
            mesh.lightmap = Some(map);
        }
    }
    sample
}

impl Look {
    /// The light that is in `scene` as it was built, on the walls as `map`.
    pub(super) fn today(scene: &Scene, map: Lightmap) -> Self {
        Self {
            texture: map.texture,
            intensity: map.intensity,
            daylight: 1.0,
            probes: None,
            mirror: (scene.environment().cloned(), scene.environment_intensity),
            sample: sample(scene, map.texture, scene.environment().cloned()),
            spots: Vec::new(),
            points: Vec::new(),
        }
    }

    /// The light of the lamps in `lit`, baked as `texture` and `probes`, with `mirror` to reflect.
    /// The texture is in `scene`, the room.
    pub(super) fn of_lamps(
        (scene, lit): (&Scene, &Scene),
        (texture, intensity): (TextureId, f32),
        probes: IrradianceVolume,
        mirror: EnvironmentMap,
        daylight: f32,
    ) -> Self {
        // Nobody sees it as a sky.
        let map = EnvironmentConfig::new(mirror)
            .with_intensity(1.0 / FAINT)
            .with_skybox(false);
        Self {
            texture,
            intensity,
            daylight,
            probes: Some(probes),
            sample: sample(scene, texture, Some(map.clone())),
            mirror: (Some(map), FAINT),
            spots: (lit.spot_lights().iter())
                .map(|l| Lamp::new(l.position, l.intensity))
                .collect(),
            points: (lit.point_lights().iter())
                .map(|l| Lamp::new(l.position, l.intensity))
                .collect(),
        }
    }

    /// Whether the lamps of `scene` that are in this light all burn, where they were baked.
    fn burns_in(&self, scene: &Scene) -> bool {
        let there = |lamp: &Option<Lamp>, at: Vec3, now: f32| {
            lamp.is_none_or(|lamp| {
                now >= lamp.intensity * BURNS && lamp.at.distance_squared(at) < SAME * SAME
            })
        };
        let spots = scene.spot_lights().iter().zip(&self.spots);
        let points = scene.point_lights().iter().zip(&self.points);
        (spots.map(|(l, lamp)| there(lamp, l.position, l.intensity)))
            .chain(points.map(|(l, lamp)| there(lamp, l.position, l.intensity)))
            .all(|there| there)
    }
}

/// The second light of a scene that is ready to be shown.
#[derive(Clone, Debug)]
pub struct FilmLight {
    /// Today, then the lights of 1936: each with fewer lamps than the one before.
    looks: Vec<Look>,
    /// Which of them is in the scene.
    shown: usize,
    /// One of the meshes that wear it.
    worn_by: Option<NodeId>,
    /// How bright the room has its walls and its probes.
    walls: Level,
    air: Level,
}

impl FilmLight {
    /// Today's light in `scene`, worn by `worn_by` among others, and the `others`.
    pub(super) fn new(scene: &Scene, worn_by: NodeId, today: Look, others: Vec<Look>) -> Self {
        let air = (scene.irradiance_volume.as_ref()).map_or(1.0, |air| air.intensity);
        Self {
            walls: Level::new(today.intensity),
            air: Level::new(air),
            looks: std::iter::once(today).chain(others).collect(),
            shown: 0,
            worn_by: Some(worn_by),
        }
    }

    /// Shows the light of 1936 in `scene`, or today's. Call it before each frame, after the room has
    /// been drawn: it does something only when the year, a lamp or the room's own light changes. What
    /// is shown has to be taken from the lamps as well, which is why only [`crate::vr`] calls this.
    pub(crate) fn show(&mut self, scene: &mut Scene, film: bool) {
        let worn = (scene.meshes().iter())
            .find(|mesh| Some(mesh.node) == self.worn_by)
            .and_then(|mesh| mesh.lightmap);
        let mut fresh = worn.is_some_and(|map| self.walls.read(map.intensity));
        if let Some(probes) = &scene.irradiance_volume {
            fresh |= self.air.read(probes.intensity);
        }
        let look = if film { self.fitting(scene) } else { 0 };
        let turned = look != self.shown;
        if !turned && !(film && fresh) {
            return;
        }
        if turned {
            let next = self.looks[look].probes.take();
            let map = self.looks[look].mirror.0.take();
            let now = &mut self.looks[self.shown];
            now.probes = std::mem::replace(&mut scene.irradiance_volume, next);
            now.mirror.0 = scene.environment().cloned();
            scene.set_environment(map);
            self.shown = look;
        }
        let share = |level: Level| (level.share / self.looks[look].daylight).min(1.0);
        let (walls, air) = (share(self.walls), share(self.air));
        let to = &self.looks[look];
        let (texture, bright) = (to.texture, self.walls.write(to.intensity, walls, film));
        for at in 0..scene.meshes().len() {
            let mesh = &scene.meshes()[at];
            let ours = |map: Lightmap| self.looks.iter().any(|known| known.texture == map.texture);
            if !mesh.lightmap.is_some_and(ours) {
                continue;
            }
            let node = mesh.node;
            if let Some(map) = scene.mesh_mut(node).and_then(|m| m.lightmap.as_mut()) {
                (map.texture, map.intensity) = (texture, bright);
            }
        }
        if let Some(probes) = &mut scene.irradiance_volume {
            probes.intensity = self.air.write(self.air.full, air, film);
        }
        scene.environment_intensity = to.mirror.1 * if film { walls } else { 1.0 };
    }

    /// The light of 1936 whose lamps all burn in `scene`, the one with the most lamps first. If
    /// there is none, it stays as it is.
    fn fitting(&self, scene: &Scene) -> usize {
        (1..self.looks.len())
            .find(|at| self.looks[*at].burns_in(scene))
            .unwrap_or_else(|| self.shown.max(1))
    }

    /// A scene for each light that is not shown, with all that it needs on the GPU. A renderer that
    /// warms them has nothing to upload when the year changes.
    pub fn hidden(&self) -> impl Iterator<Item = &Scene> {
        (self.looks.iter().enumerate())
            .filter(|(at, _)| *at != self.shown)
            .map(|(_, look)| &look.sample)
    }

    /// The same scenes, that of the light that is shown too, for whoever lets go of their pixels.
    #[cfg(feature = "streaming")]
    pub(crate) fn samples_mut(&mut self) -> impl Iterator<Item = &mut Scene> {
        self.looks.iter_mut().map(|look| &mut look.sample)
    }

    /// Whether the light of 1936 is in the scene.
    pub const fn is_shown(&self) -> bool {
        self.shown > 0
    }

    /// What the spot light number `at`, which is at `place` and burns with `now`, has still to add
    /// to the light on the walls.
    pub fn spot_left(&self, at: usize, place: Vec3, now: f32) -> f32 {
        self.left(&self.looks[self.shown].spots, at, place, now)
    }

    /// Like [`Self::spot_left`] for the point light number `at`.
    pub fn point_left(&self, at: usize, place: Vec3, now: f32) -> f32 {
        self.left(&self.looks[self.shown].points, at, place, now)
    }

    fn left(&self, lamps: &[Option<Lamp>], at: usize, place: Vec3, now: f32) -> f32 {
        match lamps.get(at).copied().flatten() {
            Some(lamp) if lamp.at.distance_squared(place) < SAME * SAME => {
                let share = (self.walls.share / self.looks[self.shown].daylight).min(1.0);
                (now - lamp.intensity * share * MARGIN).max(0.0)
            }
            _ => now,
        }
    }

    /// A light that is shown and has the lamps of `scene` in it, for the tests of what is left.
    #[cfg(test)]
    pub(crate) fn with_lamps_of(scene: &Scene) -> Self {
        let map = Lightmap::new(TextureId::from_raw(0));
        let today = Look::today(scene, map);
        let probes = IrradianceVolume::new(Vec3::ZERO, Vec3::ONE, [2; 3]);
        let mirror = EnvironmentMap::from_rgb_f32(1, 1, vec![[0.0; 3]]);
        let lit = Look::of_lamps((scene, scene), (map.texture, 1.0), probes, mirror, 1.0);
        Self {
            looks: vec![today, lit],
            shown: 1,
            worn_by: None,
            walls: Level::new(1.0),
            air: Level::new(1.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAMP: Vec3 = Vec3::new(1.0, 2.0, 1.0);

    /// Two lamps, one at each side.
    fn lamps(left: f32, right: f32) -> Scene {
        let mut scene = crate::zone::blank_scene(0);
        for (at, intensity) in [(LAMP, left), (-LAMP, right)] {
            scene.add_point_light(PointLight::new(at, 0xffffff, intensity, 10.0));
        }
        scene
    }

    #[test]
    fn a_baked_lamp_adds_only_what_was_not_baked() {
        let mut light = FilmLight::with_lamps_of(&lamps(2.0, 0.0));
        assert_eq!(light.point_left(0, LAMP, 2.0), 0.0);
        assert_eq!(light.point_left(0, LAMP, 1.5), 0.0);
        assert!((light.point_left(0, LAMP, 5.0) - 2.9).abs() < 1e-5);
        assert_eq!(light.point_left(0, LAMP + Vec3::X, 2.0), 2.0);
        assert_eq!(light.point_left(1, -LAMP, 3.0), 3.0);
        assert_eq!(light.spot_left(0, LAMP, 3.0), 3.0);
        // In a room that has turned its light down there is less of it on the walls.
        light.walls.read(0.5);
        assert!((light.point_left(0, LAMP, 2.0) - 0.95).abs() < 1e-5);
        light.shown = 0;
        assert_eq!(light.point_left(0, LAMP, 2.0), 2.0);
    }

    #[test]
    fn a_lamp_that_goes_out_takes_its_light_off_the_walls() {
        let mut light = FilmLight::with_lamps_of(&lamps(2.0, 1.0));
        let mut fewer = FilmLight::with_lamps_of(&lamps(0.0, 1.0)).looks.remove(1);
        fewer.texture = TextureId::from_raw(7);
        light.looks.push(fewer);
        for (left, right, look) in [
            (2.0, 1.0, 1),
            (0.3, 1.0, 2),
            (1.9, 0.9, 1),
            (0.2, 0.9, 2),
            (0.0, 0.0, 2),
        ] {
            let mut scene = lamps(left, right);
            light.show(&mut scene, true);
            assert_eq!(light.shown, look, "{left} {right}");
        }
        // One that a puzzle has moved leaves no light where it was.
        let mut scene = lamps(2.0, 1.0);
        scene.point_lights_mut()[0].position.y += 0.5;
        light.show(&mut scene, true);
        assert_eq!(light.shown, 2);
        assert_eq!(light.point_left(0, LAMP + Vec3::Y * 0.5, 2.0), 2.0);
        light.show(&mut lamps(2.0, 1.0), true);
        assert_eq!(light.shown, 1);
        light.show(&mut lamps(2.0, 1.0), false);
        assert_eq!(light.shown, 0);
    }

    /// A room that has less of its light in 1936, and writes how much whenever the year changes.
    #[test]
    fn a_room_gets_all_of_its_light_back_with_today() {
        const LEFT: f32 = 0.4;
        let mut scene = lamps(2.0, 1.0);
        scene.irradiance_volume = Some(IrradianceVolume::new(Vec3::ZERO, Vec3::ONE, [2; 3]));
        let full = scene.irradiance_volume.as_ref().expect("probes").intensity;
        let mut light = FilmLight::with_lamps_of(&scene);
        light.looks[1].daylight = LEFT;
        light.shown = 0;
        for film in [false, true, true, false, true, false] {
            let air = scene.irradiance_volume.as_mut().expect("probes");
            air.intensity = if film { full * LEFT } else { full };
            for _ in 0..2 {
                light.show(&mut scene, film);
                let air = scene.irradiance_volume.as_ref().expect("probes").intensity;
                assert!((air - full).abs() < 1e-4, "{film}: {air}");
            }
        }
    }

    #[test]
    fn what_is_hidden_can_be_put_on_the_gpu() {
        let mut scene = lamps(2.0, 1.0);
        let atlas = Texture2D::from_rgba8(1, 1, vec![9; 4]);
        let content = atlas.content_id();
        let texture = scene.add_texture(atlas);
        let mirror = EnvironmentMap::from_rgb_f32(1, 1, vec![[1.0; 3]]);
        let probes = IrradianceVolume::new(Vec3::ZERO, Vec3::ONE, [2; 3]);
        let mut light = FilmLight::with_lamps_of(&scene);
        light.looks[1] = Look::of_lamps((&scene, &scene), (texture, 1.0), probes, mirror, 1.0);
        light.shown = 0;
        let hidden: Vec<&Scene> = light.hidden().collect();
        assert_eq!(hidden.len(), 1);
        let map = hidden[0].meshes()[0].lightmap.expect("a lightmap");
        let same = hidden[0]
            .texture(map.texture)
            .expect("the atlas")
            .content_id();
        assert_eq!(same, content);
        assert!(hidden[0].environment().is_some());
    }
}
