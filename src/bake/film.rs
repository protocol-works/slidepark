//! A second light for the rooms that have a 1936: today's, and the lamps of that year which never
//! move on top of it. Lamps in the scene cost a headset more than everything else it draws; in the
//! lightmap and the probes they cost nothing. The flat game does without and keeps them all alive.

use std::path::{Path, PathBuf};

use relic::core::{BakeSettings, bake_irradiance_volume, bake_lightmaps};
use relic::prelude::*;

use super::mirror::Mirror;
use super::shown::{FilmLight, Look};
use super::{BakeQuality, BakedLight, LightStore, cache, record};
use crate::clock::Stopwatch;
use crate::zone::{BakeSpec, BakedLights, BuildResult};

/// Whether the rooms get the light of 1936 as a second bake.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SecondLight {
    /// No: the lamps of that year stay in the scene.
    #[default]
    Off,
    /// Yes, baked or taken from where the first one is.
    On,
    /// Yes, and also written to `<folder>/<room>-1936.{png,bin}`, to be shipped, with a `.txt` that
    /// says what it was made of. Of a light that is shipped already only that is written.
    Export(PathBuf),
}

/// The brightest texel kept. Lamps hang close to a wall now and then; what is brighter than this is
/// white in the picture, and a larger scale would leave the dark corners too few steps.
const BRIGHTEST: f32 = 4.0;
/// How much brighter the lamps are baked than they burn: what shines is without its highlights in
/// a baked light, and the picture as a whole would be darker.
const FOR_THE_SHINE: f32 = 1.08;
/// Where the shadow map of a spot light begins, in front of the lamp.
const SHADOW_FROM: f32 = 0.15;
/// How much of the light's shadow bias counts, on a wall about halfway turned to it.
const SLANT: f32 = 1.5;

/// Bakes or loads the second light of the scene called `name`, which has its first one already:
/// `day`, laid out by `settings`. Each of the `film_lamps` of `spec` sets lamps of 1936 that never move, puts out all
/// others and says how much of today's light is left then. `None` when it is not wanted or was not
/// shipped.
pub(super) fn second(
    name: &str,
    scene: &mut Scene,
    day: &BakedLight,
    spec: &BakeSpec,
    settings: &BakeSettings,
    quality: BakeQuality,
    store: &LightStore<'_>,
) -> BuildResult<Option<FilmLight>> {
    let worn = (scene.meshes().iter()).find_map(|m| Some((m.node, m.lightmap?)));
    let Some((worn_by, map)) = worn.filter(|_| store.second != &SecondLight::Off) else {
        return Ok(None);
    };
    let mut looks = Vec::new();
    for (at, lamps) in spec.film_lamps.iter().enumerate() {
        let name = match at {
            0 => format!("{name}-1936"),
            _ => format!("{name}-1936-{}", at + 1),
        };
        let mut lit = scene.clone();
        let daylight = only(&mut lit, *lamps);
        if let SecondLight::Export(folder) = store.second {
            record::write(folder, &name, &record::of_lamps(&lit, daylight, day))?;
        }
        let baked = bake_or_load(
            &name,
            scene,
            &lit,
            (day, daylight),
            settings,
            quality,
            store,
        )?;
        let Some((light, mirror)) = baked else {
            break;
        };
        let laid_out = |light: &BakedLight| (light.width, light.height, light.probes.len());
        if laid_out(&light) != laid_out(day) {
            eprintln!("warning: the light '{name}' is not one of this room");
            break;
        }
        let Some(texture) = super::atlas(scene, &light) else {
            break;
        };
        let baked = (texture, light.intensity);
        let probes = super::volume(&light);
        let probes = match spec.film_beyond {
            Some(place) => {
                let today = (&super::volume(day), daylight);
                with_beyond(&probes, today, &lit, place, &Mirror::new(mirror.clone()))
            }
            None => probes,
        };
        looks.push(Look::of_lamps(
            (scene, &lit),
            baked,
            probes,
            mirror,
            daylight,
        ));
    }
    let today = Look::today(scene, map);
    Ok((!looks.is_empty()).then(|| FilmLight::new(scene, worn_by, today, looks)))
}

/// `volume` with one more layer of probes in front, which have a share of the light of `today` there
/// and what the lamps in `lit` give at `place`, with nothing in between, but not what comes from
/// `mirror`. What is outside a volume has the light of its edge.
fn with_beyond(
    volume: &IrradianceVolume,
    (today, share): (&IrradianceVolume, f32),
    lit: &Scene,
    place: Vec3,
    mirror: &Mirror,
) -> IrradianceVolume {
    let mut lamps = crate::zone::blank_scene(0);
    for lamp in lit.spot_lights() {
        lamps.add_spot_light(lamp.with_cast_shadow(false));
    }
    for lamp in lit.point_lights() {
        lamps.add_point_light(lamp.with_cast_shadow(false));
    }
    only(&mut lamps, |_| 1.0);
    let settings = BakeSettings::default().with_bounces(0);
    let there = bake_irradiance_volume(&lamps, place, place, [1; 3], &settings);
    let there = there.probe([0; 3]).copied().unwrap_or_default();
    let (mut min, [nx, ny, nz]) = (volume.min(), volume.counts());
    min.z -= (volume.max().z - min.z) / (nz.max(2) - 1) as f32;
    let mut more = IrradianceVolume::new(min, volume.max(), [nx, ny, nz + 1]);
    for z in 0..=nz {
        for (x, y) in (0..ny).flat_map(|y| (0..nx).map(move |x| (x, y))) {
            let from = if z == 0 { today } else { volume };
            let mut probe = (from.probe([x, y, z.saturating_sub(1)]).copied()).unwrap_or_default();
            if z == 0 {
                let lamps = there.faces.iter().flatten();
                for (value, more) in probe.faces.iter_mut().flatten().zip(lamps) {
                    *value = *value * share + more * FOR_THE_SHINE;
                }
                mirror.take_from_probe(&mut probe.faces);
            }
            more.set_probe([x, y, z], probe);
        }
    }
    more
}

/// The light called `name` of the lamps in `lit`, and what the room `built` reflects in it.
fn bake_or_load(
    name: &str,
    built: &Scene,
    lit: &Scene,
    (day, daylight): (&BakedLight, f32),
    settings: &BakeSettings,
    quality: BakeQuality,
    store: &LightStore<'_>,
) -> BuildResult<Option<(BakedLight, EnvironmentMap)>> {
    let (light, mirror) = if quality == BakeQuality::Shipped {
        let mirror = || EnvironmentMap::parse_hdr(&store.files.read(&mirror_file(name)).ok()?).ok();
        let Some(light) = cache::shipped(store.files, name).zip(mirror()) else {
            eprintln!("warning: no shipped light for '{name}': its lamps stay in the scene");
            return Ok(None);
        };
        light
    } else {
        let bounds = [day.volume_min, day.volume_max].map(Vec3::from);
        let none = BakedLights::default();
        let key = cache::bake_key(
            lit,
            &none,
            settings,
            bounds[0],
            bounds[1],
            day.volume_counts,
        );
        let label = quality.label();
        let file = format!("{name}-{label}-{:016x}", cache::on_top(key, day, daylight));
        let path = store.cache_dir.join(file);
        let light = match cache::load(&path) {
            Some(known) => known,
            None => {
                let began = Stopwatch::start();
                let light = on_top((day, daylight), lit, settings, 0.0);
                eprintln!("  {name}: lamps traced ({:.1}s)", began.seconds());
                cache::store(store.cache_dir, name, label, &path, &light)?;
                light
            }
        };
        with_mirror(light, built, lit, settings)
    };
    if let SecondLight::Export(folder) = store.second
        && quality != BakeQuality::Shipped
    {
        let path = folder.join(name);
        cache::write(&path, &light)?;
        write_mirror(&path, &mirror)?;
    }
    Ok(Some((light, mirror)))
}

/// Where the reflections of the light called `name` are in the asset files.
fn mirror_file(name: &str) -> String {
    format!("bake/{name}.hdr")
}

/// Writes the reflections `map` to `<path>.hdr`.
fn write_mirror(path: &Path, map: &EnvironmentMap) -> BuildResult<()> {
    let path = path.with_extension("hdr");
    std::fs::write(&path, map.to_hdr_bytes())
        .map_err(|e| format!("cannot write {}: {e}", path.display()).into())
}

/// Leaves nothing in `scene` that gives light but the lamps. Returns the share of today's light.
pub(super) fn only(scene: &mut Scene, lamps: fn(&mut Scene) -> f32) -> f32 {
    let daylight = lamps(scene).clamp(0.01, 1.0);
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
    daylight
}

/// The scenes whose lights together are those of the lamps in `lit`: one for each spot light that
/// throws a shadow, and one for the rest, which shines through everything here as in the game. The
/// shadows are those of its shadow map, but for lamps that reach no further than `near`.
fn parts(lit: &Scene, near: f32) -> Vec<Scene> {
    let throws = |lamp: &SpotLight| lamp.cast_shadow && lamp.intensity > 0.0;
    let mut parts = Vec::new();
    for (at, lamp) in lit.spot_lights().iter().enumerate() {
        if throws(lamp) {
            let mut scene = lit.clone();
            for (other, lamp) in scene.spot_lights_mut().iter_mut().enumerate() {
                lamp.intensity *= f32::from(u8::from(other == at));
            }
            for lamp in scene.point_lights_mut() {
                lamp.intensity = 0.0;
            }
            if lamp.range > near {
                as_in_the_shadow_map(&mut scene, lamp);
            }
            parts.push(scene);
        }
    }
    let mut rest = lit.clone();
    for lamp in rest.spot_lights_mut() {
        lamp.intensity *= f32::from(u8::from(!throws(lamp)));
    }
    for node in casters(&rest) {
        if let Some(mesh) = rest.mesh_mut(node) {
            mesh.cast_shadow = false;
        }
    }
    parts.push(rest);
    parts
}

pub(super) fn casters(scene: &Scene) -> Vec<NodeId> {
    (scene.meshes().iter())
        .filter(|m| m.cast_shadow && scene.graph().world_visible(m.node))
        .map(|m| m.node)
        .collect()
}

/// Lets through what the shadow map of `lamp` lets through. Its bias is a step in the depth of the
/// map, which far from the lamp is metres: a floor throws no shadow on the wall below it there, and
/// the rooms were lit that way. So everything that throws a shadow is moved away from the lamp by
/// that step, along the light, where a ray meets it only if the map would show it.
fn as_in_the_shadow_map(scene: &mut Scene, lamp: &SpotLight) {
    let axis = lamp.direction.normalize_or(Vec3::NEG_Y);
    let far = lamp.range.max(1.0);
    let step = lamp.shadow_bias * SLANT * (far - SHADOW_FROM) / (far * SHADOW_FROM);
    for node in casters(scene) {
        let world = scene.world_matrix(node);
        let Some(mesh) = scene.mesh_mut(node) else {
            continue;
        };
        mesh.cast_shadow = false;
        if mesh.material.is_transparent() || mesh.material.is_transmissive() {
            continue;
        }
        let both_sides = mesh.is_double_sided();
        let mirrored = world.determinant() < 0.0;
        let mut moved = mesh.geometry.to_mesh_data();
        // From the lamp to each corner.
        let rays: Vec<Vec3> = (moved.vertices.iter())
            .map(|v| world.transform_point3(Vec3::from(v.pos)) - lamp.position)
            .collect();
        let left = |ray: Vec3| 1.0 - ray.dot(axis) * step;
        for (vertex, ray) in moved.vertices.iter_mut().zip(&rays) {
            vertex.pos = (lamp.position + *ray / left(*ray).max(1e-3)).to_array();
        }
        let indices = (moved.indices.as_chunks::<3>().0.iter())
            .filter(|corners| {
                let [a, b, c] = corners.map(|at| rays[usize::from(at)]);
                // The map is drawn without the faces turned away from the lamp.
                let turned = (b - a).cross(c - a).dot(a) < 0.0;
                let within = |ray: &Vec3| ray.dot(axis) > SHADOW_FROM && left(*ray) > 1e-3;
                (both_sides || turned != mirrored) && [a, b, c].iter().all(within)
            })
            .flatten()
            .copied()
            .collect();
        let look = StandardMaterial::from_hex(0x000000).with_double_sided(true);
        let moved = MeshData::new(moved.vertices, indices);
        scene.add(Mesh::new(Geometry::custom(moved), look));
    }
}

/// The given share of the light `day` with that of the lamps in `lit` added to it, as the game would draw it: without
/// what they throw back from the walls. What `near` means is said at [`parts`].
pub(super) fn on_top(
    (day, daylight): (&BakedLight, f32),
    lit: &Scene,
    settings: &BakeSettings,
    near: f32,
) -> BakedLight {
    let mut light = day.clone();
    let settings = settings.clone().with_bounces(0);
    let mut texels = decode(day);
    for value in texels.iter_mut().flatten() {
        *value *= daylight;
    }
    for value in light.probes.iter_mut().flatten().flatten() {
        *value *= daylight;
    }
    let bounds = [day.volume_min, day.volume_max].map(Vec3::from);
    for lit in parts(lit, near) {
        let maps = bake_lightmaps(&lit, &settings);
        if [maps.width(), maps.height()] != [day.width, day.height] {
            eprintln!("bake: the lamps of 1936 are laid out differently and are left out");
            continue;
        }
        for (value, more) in (texels.iter_mut().flatten()).zip(maps.texels().iter().flatten()) {
            *value += more * FOR_THE_SHINE;
        }
        let counts = day.volume_counts;
        let volume = bake_irradiance_volume(&lit, bounds[0], bounds[1], counts, &settings);
        for (probe, lamps) in light.probes.iter_mut().zip(super::probe_faces(&volume)) {
            for (value, more) in (probe.iter_mut().flatten()).zip(lamps.iter().flatten()) {
                *value += more * FOR_THE_SHINE;
            }
        }
    }
    (light.rgba, light.intensity) = super::encode(&texels, BRIGHTEST);
    light
}

/// The `light` of the lamps in `lit`, laid out by `settings`, without what comes from the picture
/// that the room `built` reflects in it; and that picture.
fn with_mirror(
    light: BakedLight,
    built: &Scene,
    lit: &Scene,
    settings: &BakeSettings,
) -> (BakedLight, EnvironmentMap) {
    let mirror = Mirror::of(built, lit, &light);
    (without(light, &mirror, lit, settings), mirror.map)
}

/// The `light` of `lit`, laid out by `settings`, less the even light of `mirror`.
pub(super) fn without(
    mut light: BakedLight,
    mirror: &Mirror,
    lit: &Scene,
    settings: &BakeSettings,
) -> BakedLight {
    let settings = settings.clone().with_bounces(0);
    let mut texels = decode(&light);
    mirror.take_from(lit, &settings, &mut texels, &mut light.probes);
    (light.rgba, light.intensity) = super::encode(&texels, BRIGHTEST);
    light
}

/// The texels of `light`.
pub(super) fn decode(light: &BakedLight) -> Vec<[f32; 3]> {
    let linear = |code: u8| relic::core::color::srgb_channel_to_linear(f32::from(code) / 255.0);
    (light.rgba.as_chunks::<4>().0.iter())
        .map(|t| [t[0], t[1], t[2]].map(|code| linear(code) * light.intensity))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::Files;

    #[test]
    fn what_is_beyond_the_volume_has_the_light_of_its_own_lamps() {
        let mut lit = crate::zone::blank_scene(0);
        let above = Vec3::new(0.0, 6.0, -40.0);
        lit.add_point_light(PointLight::new(above, 0xffffff, 60.0, 30.0));
        let mut volume = IrradianceVolume::new(Vec3::ZERO, Vec3::splat(3.0), [4; 3]);
        for z in 0..4 {
            volume.set_probe([1, 1, z], AmbientCube::uniform([0.1 * (z + 1) as f32; 3]));
        }
        let grey = |light: f32| Mirror::new(EnvironmentMap::from_rgb_f32(1, 1, vec![[light; 3]]));
        let beyond = |mirror| with_beyond(&volume, (&volume, 0.5), &lit, Vec3::Z * -40.0, &mirror);
        let more = beyond(grey(0.0));
        // Nothing changes inside.
        for at in [
            Vec3::ONE,
            Vec3::new(1.0, 1.0, 2.5),
            Vec3::new(1.0, 1.0, 0.0),
        ] {
            let [old, new] = [&volume, &more].map(|v| v.sample(at, Vec3::Y)[0]);
            assert!((old - new).abs() < 1e-5, "{old} is {new} at {at}");
        }
        let out = |normal: Vec3| more.sample(Vec3::new(1.0, 1.0, -40.0), normal)[0];
        assert!(out(Vec3::Y) > 0.5 && (out(Vec3::NEG_Y) - 0.05).abs() < 1e-5);
        // What is reflected there is not in it twice.
        let less = beyond(grey(0.2)).sample(Vec3::new(1.0, 1.0, -40.0), Vec3::Y)[0];
        let even = grey(0.2).on(Vec3::Y).x;
        assert!(
            even > 0.0 && (out(Vec3::Y) - less - even).abs() < 1e-3,
            "{less}"
        );
    }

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
        spec.film_lamps = &[|scene| {
            if let Some(lamp) = scene.point_lights_mut().first_mut() {
                lamp.intensity = 3.0;
            }
            0.5
        }];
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
        light.show(&mut scene, true, (Vec3::ZERO, 0.1));
        let (floor, probe) = light_in(&scene);
        assert!(
            floor > light_in(&today).0 * 1.2,
            "{floor}, {:?}",
            light_in(&today)
        );
        // Half of today's, and the lamp but for its share in what shines.
        assert!(probe > light_in(&today).1 * 0.5);
        // The room turns today's light down to what is baked of it, and further down.
        let turn = |scene: &mut Scene, to: f32| {
            let full = today.meshes()[0].lightmap.expect("lightmap").intensity;
            for at in 0..scene.meshes().len() {
                let node = scene.meshes()[at].node;
                if let Some(map) = scene.mesh_mut(node).and_then(|m| m.lightmap.as_mut()) {
                    map.intensity = full * to;
                }
            }
            if let Some(probes) = &mut scene.irradiance_volume {
                probes.intensity = to;
            }
        };
        for (to, left) in [(0.5, 1.0), (0.25, 0.5)] {
            turn(&mut scene, to);
            for _ in 0..2 {
                light.show(&mut scene, true, (Vec3::ZERO, 0.1));
                assert!(
                    (light_in(&scene).0 - floor * left).abs() < floor * 1e-4,
                    "{to}"
                );
                let air = scene.irradiance_volume.as_ref().expect("probes").intensity;
                assert!((air - left).abs() < 1e-4, "{air}");
            }
        }
        turn(&mut scene, 1.0);
        light.show(&mut scene, false, (Vec3::ZERO, 0.1));
        assert_eq!(light_in(&scene), light_in(&today));

        // What is exported is what a shipped game shows, without tracing anything.
        let store = LightStore {
            export: Some(&dir),
            ..store
        };
        let (mut baked, light) = lit(BakeQuality::Final, &store);
        light
            .expect("baked")
            .show(&mut baked, true, (Vec3::ZERO, 0.1));
        let shipped = Files::disk(&dir);
        let store = LightStore {
            second: &SecondLight::On,
            ..LightStore::new(&dir, &shipped)
        };
        let (mut scene, light) = lit(BakeQuality::Shipped, &store);
        light
            .expect("shipped")
            .show(&mut scene, true, (Vec3::ZERO, 0.1));
        assert_eq!(light_in(&scene), light_in(&baked));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The lights in `quest/light` are made by the code here, which no record of theirs can tell. If
    /// this fails on purpose, bake them again (`quest/README.md`) and put the new numbers here.
    #[test]
    fn a_light_is_made_as_the_shipped_ones_were() {
        let dir = std::env::temp_dir().join(format!("slidepark-made-{}", std::process::id()));
        let files = Files::default();
        let store = LightStore {
            second: &SecondLight::On,
            ..LightStore::new(&dir, &files)
        };
        let (mut scene, light) = lit(BakeQuality::Draft, &store);
        let mut light = light.expect("a second light");
        let shine = light.mirror(1).expect("a mirror").mean();
        light.show(&mut scene, true, (Vec3::ZERO, 0.1));
        let (floor, probe) = light_in(&scene);
        let _ = std::fs::remove_dir_all(dir);
        for (now, then) in [floor, probe, shine].into_iter().zip(MADE) {
            assert!(
                (now - then).abs() < then * 0.01,
                "{floor} {probe} {shine} and not {MADE:?}"
            );
        }
    }

    /// The light on the floor and in the air of [`room`], and what comes with its reflections.
    const MADE: [f32; 3] = [80.75, 0.04997, 0.08017];

    /// A board one or twelve metres above the floor, 28 m below a lamp with the usual bias.
    #[test]
    fn a_shadow_falls_only_as_far_as_the_shadow_map_shows_it() {
        let under = |height: f32| {
            let mut scene = crate::zone::blank_scene(0);
            let look = StandardMaterial::from_hex(0x808080);
            let floor = scene.add(Mesh::new(PlaneGeometry::new(2.0, 2.0), look));
            let board = Mesh::new(BoxGeometry::new(3.0, 0.1, 3.0), look);
            scene.add(board.with_position(Vec3::Y * height));
            let mut lamp = SpotLight::new(Vec3::Y * 28.0, Vec3::NEG_Y, 0xffffff, 900.0, 60.0, 0.3);
            lamp.cast_shadow = true;
            scene.add_spot_light(lamp);
            let parts = parts(&scene, 0.0);
            assert_eq!(parts.len(), 2);
            let settings = BakeSettings::default()
                .with_samples(4)
                .with_bounces(0)
                .with_receivers([floor]);
            (parts.iter())
                .map(|part| {
                    let texels = bake_lightmaps(part, &settings);
                    texels.texels().iter().map(|t| t[1]).fold(0.0, f32::max)
                })
                .collect::<Vec<_>>()
        };
        let (near, far) = (under(1.0), under(12.0));
        assert!(near[0] > 0.1, "{near:?}");
        assert_eq!(far[0], 0.0);
        // Nothing is left for the lamps without a shadow.
        assert_eq!([near[1], far[1]], [0.0; 2]);
    }
}
