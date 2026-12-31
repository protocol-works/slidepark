//! The lighting bake: lightmaps for static meshes and an irradiance volume for everything
//! else, computed with the engine's CPU path tracer and cached on disk.
//!
//! # What gets baked
//!
//! [`light_scene`] is called once per zone and per link after its `build` returns. It bakes:
//!
//! - every light in [`BakedLights`] completely (direct light with soft traced shadows, plus
//!   bounces), and then drops those lights: they do not exist at runtime;
//! - the **bounced** light of the lights that are in the `Scene` itself. Their direct light is
//!   left to the renderer, so they keep specular highlights, shadow maps and light shafts;
//! - the scene's ambient and hemisphere light as occluded sky light, and the glow of emissive
//!   surfaces. After the bake the ambient and hemisphere lights are switched off, because the
//!   lightmaps and probes now carry them.
//!
//! The scene's environment map is never baked: it stays a runtime-only, unoccluded light.
//!
//! # Limits of the engine's baker
//!
//! - Light is blocked and bounced only by visible, opaque, shadow-casting `Mesh` nodes.
//!   Instanced, batched, skinned, VAT and LOD meshes neither block nor receive baked light
//!   (they are lit by the irradiance volume). A mesh with `opacity < 0.5`, `transmission > 0.5`
//!   or additive blending lets all light through untinted: glass casts no baked shadow.
//! - Bounces are diffuse only: no caustics, no mirror bounce off metal or water.
//! - The back of a single-sided surface is black. Rooms must be closed, or sky light leaks in
//!   through every gap (which is also how windows work: leave a hole).
//! - Lightmaps are 8 bits per channel, clipped at 8x the brightness that shows a surface in its
//!   own colour. Keep lights from sitting a few centimetres from a wall.
//! - A runtime rectangular area light casts no shadow at all; a baked one casts soft shadows.
//! - Every baked mesh loses hardware instancing (it gets its own unwrapped copy), so a baked
//!   zone draws one batch per mesh. Put repeated small props in [`BakeSpec::probe_lit`] or in an
//!   `InstancedMesh`.

mod cache;
mod film;
#[cfg(test)]
mod fits;
mod mirror;
mod model;
mod record;
mod shown;

use std::path::Path;

use relic::core::{
    AmbientCube, BakeSettings, Lightmap, LightmapBake, LightmapFilter, bake_irradiance_volume,
    bake_lightmaps, generate_lightmap_uvs,
};
use relic::prelude::*;

use crate::clock::Stopwatch;
use crate::files::Files;
use crate::zone::{BakeSpec, BakedLights, BuildResult};

pub use film::SecondLight;
pub(crate) use model::light_model;
pub use shown::FilmLight;

/// How much time the bake may spend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeQuality {
    /// No baking: baked-only lights become runtime lights so the scene is still lit.
    Off,
    /// Seconds per zone: coarse, noisy lightmaps for iterating on layout and lights.
    Draft,
    /// The shipping bake: full density and sample count.
    Final,
    /// The final bake as shipped with the web build: read from `bake/<name>.{png,bin}` in the
    /// asset files, never traced. A scene without one is left unbaked, as with `Off`.
    Shipped,
}

impl BakeQuality {
    /// Parses a `--bake` argument.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "off" | "none" => Some(Self::Off),
            "draft" => Some(Self::Draft),
            "final" => Some(Self::Final),
            "shipped" => Some(Self::Shipped),
            _ => None,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Draft => "draft",
            Self::Final | Self::Shipped => "final",
        }
    }

    /// The engine settings and probe spacing for a spec at this quality.
    fn settings(self, spec: &BakeSpec) -> (BakeSettings, f32) {
        let density = spec.texels_per_unit.clamp(1.0, 64.0);
        match self {
            Self::Final | Self::Shipped => (
                BakeSettings::default()
                    .with_texels_per_unit(density)
                    .with_max_atlas_size(2048)
                    .with_samples(160)
                    .with_bounces(4),
                spec.probe_spacing.max(0.4),
            ),
            _ => (
                BakeSettings::default()
                    .with_texels_per_unit((density * 0.4).max(3.0))
                    .with_max_atlas_size(1024)
                    .with_samples(24)
                    .with_bounces(2),
                spec.probe_spacing.max(0.4) * 1.6,
            ),
        }
    }
}

/// What [`light_scene`] did, for the start-up log.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BakeReport {
    /// Whether the result came from `cache/`.
    pub cached: bool,
    /// Lightmap atlas size in texels (`0` when nothing was baked).
    pub atlas: [u32; 2],
    /// Number of irradiance probes.
    pub probes: u32,
    /// Seconds spent.
    pub seconds: f32,
}

/// A finished bake in the form that is cached and applied.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BakedLight {
    pub(crate) width: u32,
    pub(crate) height: u32,
    /// The atlas as sRGB-encoded RGBA8, scaled down by `intensity`.
    pub(crate) rgba: Vec<u8>,
    pub(crate) intensity: f32,
    /// Whether the atlas is padded for [`LightmapFilter::Bicubic`] reads.
    pub(crate) bicubic: bool,
    /// `(index into scene.meshes(), uv_scale, uv_offset)` per lightmapped mesh.
    pub(crate) placements: Vec<(u32, [f32; 2], [f32; 2])>,
    pub(crate) volume_min: [f32; 3],
    pub(crate) volume_max: [f32; 3],
    pub(crate) volume_counts: [u32; 3],
    pub(crate) probes: Vec<[[f32; 3]; 6]>,
}

/// Where bakes are kept and found.
#[derive(Clone, Copy, Debug)]
pub struct LightStore<'a> {
    /// The disk cache bakes are stored in and loaded from, keyed by their inputs.
    pub cache_dir: &'a Path,
    /// The asset files shipped bakes are read from ([`BakeQuality::Shipped`]).
    pub files: &'a Files,
    /// Also writes every final bake to `<export>/bake/<name>.{png,bin}`, for the web build.
    pub export: Option<&'a Path>,
    /// Whether rooms get a second light for their 1936.
    pub second: &'a SecondLight,
}

impl<'a> LightStore<'a> {
    /// Bakes cached in `cache_dir`, shipped bakes read from `files`, nothing exported.
    pub fn new(cache_dir: &'a Path, files: &'a Files) -> Self {
        Self {
            cache_dir,
            files,
            export: None,
            second: &SecondLight::Off,
        }
    }
}

/// Pre-decodes `bake/<name>.{bin,png}` on a background thread for [`BakeQuality::Shipped`].
#[cfg(all(feature = "streaming", not(target_arch = "wasm32")))]
pub(crate) fn predecode_shipped(files: &Files, name: &str) -> Option<BakedLight> {
    cache::shipped(files, name)
}

/// Lights `scene` for play: bakes (or loads from the cache, or from the shipped files) its
/// lightmaps and irradiance volume and prepares its lights for runtime. See the module docs
/// for what ends up where.
///
/// `name` keys the cache file together with a hash of everything the bake depends on, so an
/// unchanged zone loads in milliseconds and any edit to geometry, materials, lights or settings
/// re-bakes.
pub fn light_scene(
    name: &str,
    scene: &mut Scene,
    baked: &BakedLights,
    spec: &BakeSpec,
    quality: BakeQuality,
    store: &LightStore<'_>,
) -> BuildResult<BakeReport> {
    let lit = light_scene_with_predecoded(name, scene, baked, spec, quality, store, None);
    lit.map(|(report, _)| report)
}

/// [`light_scene`] with a bake that has been read already, and with the second light of a scene that
/// has one.
pub(crate) fn light_scene_with_predecoded(
    name: &str,
    scene: &mut Scene,
    baked: &BakedLights,
    spec: &BakeSpec,
    quality: BakeQuality,
    store: &LightStore<'_>,
    predecoded: Option<BakedLight>,
) -> BuildResult<(BakeReport, Option<FilmLight>)> {
    let started = Stopwatch::start();
    if quality == BakeQuality::Off || !spec.enabled {
        baked.add_to(scene);
        let report = BakeReport {
            cached: false,
            atlas: [0, 0],
            probes: 0,
            seconds: 0.0,
        };
        return Ok((report, None));
    }

    let (mut settings, spacing) = quality.settings(spec);
    settings = settings.with_receivers(receivers(scene, spec));
    let (volume_min, volume_max) = spec.volume.unwrap_or_else(|| default_volume(scene));
    let counts = probe_counts(volume_min, volume_max, spacing);

    let (light, cached) = if quality == BakeQuality::Shipped {
        // The unwrap is deterministic, so the shipped atlas matches the UVs generated here.
        generate_lightmap_uvs(scene, &settings);
        let Some(light) = predecoded.or_else(|| cache::shipped(store.files, name)) else {
            eprintln!("warning: no shipped bake for '{name}': it is lit without one");
            baked.add_to(scene);
            let report = BakeReport {
                cached: false,
                atlas: [0, 0],
                probes: 0,
                seconds: started.seconds() as f32,
            };
            return Ok((report, None));
        };
        (light, true)
    } else {
        let key = cache::bake_key(scene, baked, &settings, volume_min, volume_max, counts);
        let path = store
            .cache_dir
            .join(format!("{name}-{}-{key:016x}", quality.label()));
        // The unwrap is deterministic, so a cached atlas matches the UVs generated here.
        generate_lightmap_uvs(scene, &settings);
        match cache::load(&path) {
            Some(light) => (light, true),
            None => {
                eprintln!(
                    "zone {name}: baking {} lightmap (cached after first run)...",
                    quality.label()
                );
                let light = trace(
                    name, scene, baked, &settings, volume_min, volume_max, counts,
                );
                cache::store(store.cache_dir, name, quality.label(), &path, &light)?;
                (light, false)
            }
        }
    };
    if let Some(export) = store.export
        && quality == BakeQuality::Final
    {
        cache::write(&export.join("bake").join(name), &light)?;
    }
    apply(scene, &light);

    // The lightmaps and probes now carry the sky light.
    scene.ambient_light.intensity = 0.0;
    scene.hemisphere_light = None;
    if let Some(fog) = &mut scene.fog {
        fog.probe_light = spec.fog_takes_probe_light;
    }
    let second = match spec.film_lamps {
        [] => None,
        _ => film::second(name, scene, &light, spec, &settings, quality, store)?,
    };
    let report = BakeReport {
        cached,
        atlas: [light.width, light.height],
        probes: light.probes.len() as u32,
        seconds: started.seconds() as f32,
    };
    Ok((report, second))
}

/// The meshes that get a lightmap.
fn receivers(scene: &Scene, spec: &BakeSpec) -> Vec<NodeId> {
    let gets_one = |m: &&MeshEntry| {
        !spec.probe_lit.contains(&m.node)
            && !m.material.is_transparent()
            && !m.material.is_transmissive()
    };
    (scene.meshes().iter().filter(gets_one))
        .map(|m| m.node)
        .collect()
}

/// The box of the scene's meshes, pulled in a little so probes stay off the walls.
fn default_volume(scene: &Scene) -> (Vec3, Vec3) {
    let mut bounds: Option<(Vec3, Vec3)> = None;
    for mesh in scene.meshes() {
        if let Some(aabb) = scene.node_world_aabb(mesh.node) {
            bounds = Some(match bounds {
                Some((min, max)) => (min.min(aabb.min), max.max(aabb.max)),
                None => (aabb.min, aabb.max),
            });
        }
    }
    let (min, max) = bounds.unwrap_or((Vec3::splat(-1.0), Vec3::splat(1.0)));
    let inset = ((max - min) * 0.08).min(Vec3::splat(0.4));
    (min + inset, max - inset)
}

fn probe_counts(min: Vec3, max: Vec3, spacing: f32) -> [u32; 3] {
    let extent = (max - min).abs();
    let count = |length: f32, most: u32| ((length / spacing).ceil() as u32 + 1).clamp(2, most);
    [count(extent.x, 28), count(extent.y, 8), count(extent.z, 28)]
}

fn has_runtime_lights(scene: &Scene) -> bool {
    scene.directional_light.intensity > 0.0
        || scene
            .extra_directional_lights()
            .iter()
            .any(|l| l.intensity > 0.0)
        || scene.point_lights().iter().any(|l| l.intensity > 0.0)
        || scene.spot_lights().iter().any(|l| l.intensity > 0.0)
        || scene.rect_area_lights().iter().any(|l| l.intensity > 0.0)
}

/// Path-traces the bake: everything, minus the direct light of the runtime lights.
fn trace(
    name: &str,
    scene: &Scene,
    baked: &BakedLights,
    settings: &BakeSettings,
    volume_min: Vec3,
    volume_max: Vec3,
    counts: [u32; 3],
) -> BakedLight {
    let stage = Stopwatch::start();
    let mut full = scene.clone();
    full.set_environment(None);
    baked.add_to(&mut full);
    let lightmaps = bake_lightmaps(&full, settings);
    eprintln!(
        "  {name}: lightmap {}x{} traced ({:.1}s), tracing {}x{}x{} probes...",
        lightmaps.width(),
        lightmaps.height(),
        stage.seconds(),
        counts[0],
        counts[1],
        counts[2],
    );
    let probe_stage = Stopwatch::start();
    let volume = bake_irradiance_volume(&full, volume_min, volume_max, counts, settings);

    let mut texels: Vec<[f32; 3]> = lightmaps.texels().to_vec();
    let counts = volume.counts();
    let mut probes = probe_faces(&volume);

    if has_runtime_lights(scene) {
        eprintln!(
            "  {name}: probes traced ({:.1}s), subtracting direct runtime lights...",
            probe_stage.seconds()
        );
        // The same scene lit only by the direct light the renderer will add at runtime.
        let mut direct = scene.clone();
        direct.set_environment(None);
        direct.ambient_light.intensity = 0.0;
        direct.hemisphere_light = None;
        let nodes: Vec<NodeId> = direct.meshes().iter().map(|m| m.node).collect();
        for node in nodes {
            if let Some(material) = direct.material_mut(node) {
                material.emissive = 0.0;
            }
        }
        let direct_settings = settings.clone().with_bounces(0);
        let direct_maps = bake_lightmaps(&direct, &direct_settings);
        if same_layout(&lightmaps, &direct_maps) {
            for (texel, runtime) in texels.iter_mut().zip(direct_maps.texels()) {
                for (value, sub) in texel.iter_mut().zip(runtime) {
                    *value = (*value - sub).max(0.0);
                }
            }
        } else {
            eprintln!("bake: direct pass laid out differently; runtime lights are baked twice");
        }
        let direct_volume =
            bake_irradiance_volume(&direct, volume_min, volume_max, counts, &direct_settings);
        for (probe, runtime) in probes.iter_mut().zip(probe_faces(&direct_volume)) {
            for (face, sub_face) in probe.iter_mut().zip(runtime) {
                for (value, sub) in face.iter_mut().zip(sub_face) {
                    *value = (*value - sub).max(0.0);
                }
            }
        }
    }

    // Map each placement's node to its index in `scene.meshes()`, which is stable across runs.
    let placements = lightmaps
        .placements()
        .iter()
        .filter_map(|p| {
            let index = scene.meshes().iter().position(|m| m.node == p.node)?;
            Some((index as u32, p.uv_scale, p.uv_offset))
        })
        .collect();

    let (rgba, intensity) = encode(&texels, settings.max_intensity.max(1.0));
    BakedLight {
        width: lightmaps.width(),
        height: lightmaps.height(),
        rgba,
        intensity,
        bicubic: lightmaps.filter() == LightmapFilter::Bicubic,
        placements,
        volume_min: volume_min.to_array(),
        volume_max: volume_max.to_array(),
        volume_counts: counts,
        probes,
    }
}

/// `texels` as sRGB-encoded RGBA8, and the scale by which they were made darker: that of the
/// brightest one, but at most `most`.
fn encode(texels: &[[f32; 3]], most: f32) -> (Vec<u8>, f32) {
    let brightest = texels
        .iter()
        .flatten()
        .copied()
        .filter(|v| v.is_finite())
        .fold(0.0, f32::max);
    let intensity = brightest.clamp(1.0, most);
    let mut rgba = Vec::with_capacity(texels.len() * 4);
    for texel in texels {
        for value in texel {
            let encoded =
                relic::core::color::linear_channel_to_srgb((value / intensity).clamp(0.0, 1.0));
            rgba.push((encoded * 255.0).round().clamp(0.0, 255.0) as u8);
        }
        rgba.push(255);
    }
    (rgba, intensity)
}

fn same_layout(a: &LightmapBake, b: &LightmapBake) -> bool {
    a.width() == b.width() && a.height() == b.height() && a.placements() == b.placements()
}

fn probe_faces(volume: &IrradianceVolume) -> Vec<[[f32; 3]; 6]> {
    let [nx, ny, nz] = volume.counts();
    let mut out = Vec::with_capacity((nx * ny * nz) as usize);
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                out.push(volume.probe([x, y, z]).map_or([[0.0; 3]; 6], |p| p.faces));
            }
        }
    }
    out
}

/// Gives the scene its lightmaps and irradiance volume.
fn apply(scene: &mut Scene, light: &BakedLight) {
    if let Some(texture) = atlas(scene, light) {
        wear(scene, light, texture);
    }
    scene.irradiance_volume = Some(volume(light));
}

/// Hangs `texture`, the atlas of `light`, on the meshes that were baked.
fn wear(scene: &mut Scene, light: &BakedLight, texture: TextureId) {
    let nodes: Vec<NodeId> = scene.meshes().iter().map(|m| m.node).collect();
    for (index, scale, offset) in &light.placements {
        let Some(node) = nodes.get(*index as usize) else {
            continue;
        };
        if let Some(mesh) = scene.mesh_mut(*node) {
            mesh.lightmap = Some(
                Lightmap::new(texture)
                    .with_uv_transform(*scale, *offset)
                    .with_intensity(light.intensity)
                    .with_filter(if light.bicubic {
                        LightmapFilter::Bicubic
                    } else {
                        LightmapFilter::Texture
                    }),
            );
        }
    }
}

/// Adds the lightmap atlas of `light`, if it has one, to the textures of `scene`.
fn atlas(scene: &mut Scene, light: &BakedLight) -> Option<TextureId> {
    if light.width == 0 || light.height == 0 {
        return None;
    }
    let texture = Texture2D::try_from_rgba8(light.width, light.height, light.rgba.clone())?;
    let texture = texture.with_wrap(TextureWrap::ClampToEdge);
    Some(scene.add_texture(texture.with_generate_mipmaps(false)))
}

/// The probes of `light`.
fn volume(light: &BakedLight) -> IrradianceVolume {
    let mut volume = IrradianceVolume::new(
        Vec3::from(light.volume_min),
        Vec3::from(light.volume_max),
        light.volume_counts,
    );
    let [nx, ny, nz] = volume.counts();
    let mut probes = light.probes.iter();
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                if let Some(faces) = probes.next() {
                    volume.set_probe([x, y, z], AmbientCube::new(*faces));
                }
            }
        }
    }
    volume
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room() -> (Scene, BakedLights) {
        let mut scene = crate::zone::blank_scene(0x000000);
        scene.ambient_light = AmbientLight::new(0xffffff, 0.2);
        scene.add(Mesh::new(
            PlaneGeometry::new(4.0, 4.0),
            StandardMaterial::from_hex(0x808080),
        ));
        scene.add(
            Mesh::new(BoxGeometry::cube(1.0), StandardMaterial::from_hex(0xa04040))
                .with_xyz(0.0, 0.5, 0.0),
        );
        let mut baked = BakedLights::default();
        baked.points.push(PointLight::new(
            Vec3::new(1.0, 2.0, 1.0),
            0xffffff,
            1.0,
            10.0,
        ));
        (scene, baked)
    }

    /// [`light_scene`] with the cache in `dir` and shipped bakes read from `assets/`.
    fn lit(
        name: &str,
        scene: &mut Scene,
        baked: &BakedLights,
        spec: &BakeSpec,
        quality: BakeQuality,
        dir: &Path,
    ) -> BuildResult<BakeReport> {
        let files = Files::default();
        light_scene(
            name,
            scene,
            baked,
            spec,
            quality,
            &LightStore::new(dir, &files),
        )
    }

    #[test]
    fn an_exported_final_bake_is_shipped_as_it_was_baked() {
        let dir = scratch("shipped");
        let export = dir.join("site");
        let spec = BakeSpec::default().with_texels_per_unit(6.0);
        let (mut baked_scene, baked) = room();
        let files = Files::default();
        let store = LightStore {
            export: Some(&export),
            ..LightStore::new(&dir, &files)
        };
        light_scene(
            "t",
            &mut baked_scene,
            &baked,
            &spec,
            BakeQuality::Final,
            &store,
        )
        .expect("bake");

        let shipped_files = Files::disk(&export);
        let (mut shipped, baked) = room();
        let report = light_scene(
            "t",
            &mut shipped,
            &baked,
            &spec,
            BakeQuality::Shipped,
            &LightStore::new(&dir.join("unused"), &shipped_files),
        )
        .expect("shipped");
        assert!(report.cached && report.atlas[0] > 0);
        let lightmaps = |s: &Scene| s.meshes().iter().map(|m| m.lightmap).collect::<Vec<_>>();
        assert_eq!(lightmaps(&baked_scene), lightmaps(&shipped));
        let atlas = |s: &Scene| s.textures().last().map(|t| t.rgba().to_vec());
        assert_eq!(atlas(&baked_scene), atlas(&shipped));
        assert!(shipped.point_lights().is_empty());

        // A scene with no shipped bake is still lit, by its baked-only lights at runtime.
        let (mut missing, baked) = room();
        let report = light_scene(
            "other",
            &mut missing,
            &baked,
            &spec,
            BakeQuality::Shipped,
            &LightStore::new(&dir, &shipped_files),
        )
        .expect("unbaked");
        assert_eq!(report.atlas, [0, 0]);
        assert_eq!(missing.point_lights().len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    fn scratch(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("slidepark-bake-{tag}-{}", std::process::id()))
    }

    #[test]
    fn off_keeps_baked_lights_as_runtime_lights() {
        let (mut scene, baked) = room();
        let report = lit(
            "t",
            &mut scene,
            &baked,
            &BakeSpec::default(),
            BakeQuality::Off,
            &scratch("off"),
        )
        .expect("light");
        assert_eq!(report.atlas, [0, 0]);
        assert_eq!(scene.point_lights().len(), 1);
        assert!(scene.meshes().iter().all(|m| m.lightmap.is_none()));
    }

    #[test]
    fn a_second_run_loads_the_same_bake_from_the_cache() {
        let dir = scratch("cache");
        let spec = BakeSpec::default().with_texels_per_unit(10.0);
        let (mut first, baked) = room();
        let cold = lit("t", &mut first, &baked, &spec, BakeQuality::Draft, &dir).expect("bake");
        assert!(!cold.cached && cold.atlas[0] > 0 && cold.probes > 0);
        assert!(first.meshes().iter().all(|m| m.lightmap.is_some()));
        // Baked-only lights are gone and the ambient term is carried by the bake.
        assert!(first.point_lights().is_empty());
        assert!(first.ambient_light.intensity == 0.0 && first.irradiance_volume.is_some());

        let (mut second, baked) = room();
        let warm = lit("t", &mut second, &baked, &spec, BakeQuality::Draft, &dir).expect("load");
        assert!(warm.cached);
        assert_eq!(warm.atlas, cold.atlas);
        let lightmaps = |s: &Scene| s.meshes().iter().map(|m| m.lightmap).collect::<Vec<_>>();
        assert_eq!(lightmaps(&first), lightmaps(&second));
        let atlas = |s: &Scene| s.textures().last().map(|t| t.rgba().to_vec());
        assert_eq!(atlas(&first), atlas(&second));

        // Changing a light changes the key.
        let (mut third, mut moved) = room();
        moved.points[0].position.x = -1.0;
        let other = lit("t", &mut third, &moved, &spec, BakeQuality::Draft, &dir).expect("bake");
        assert!(!other.cached);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn surface_shading_and_texture_order_leave_the_key_alone() {
        let key = |scene: &Scene, baked: &BakedLights| {
            let settings = BakeSettings::default();
            cache::bake_key(scene, baked, &settings, Vec3::ZERO, Vec3::ONE, [2, 2, 2])
        };
        let (mut scene, baked) = room();
        let albedo = scene.add_texture(Texture2D::solid_rgba8([90, 120, 160, 255], true));
        if let Some(m) = scene.material_mut(scene.meshes()[0].node) {
            m.albedo_map = Some(albedo);
        }
        let before = key(&scene, &baked);

        // Another texture registered first shifts the albedo's id, not its texels; a detail
        // map, parallax, weathering and a normal map change only the shading.
        let (mut detailed, baked) = room();
        let grain = detailed.add_texture(Texture2D::solid_rgba8([128, 128, 128, 255], false));
        let albedo = detailed.add_texture(Texture2D::solid_rgba8([90, 120, 160, 255], true));
        if let Some(m) = detailed.material_mut(detailed.meshes()[0].node) {
            *m = m
                .with_albedo_map(albedo)
                .with_normal_map(grain)
                .with_detail_map(DetailMap::new(grain))
                .with_parallax(Parallax::new(0.02))
                .with_weathering(relic::core::SurfaceWeathering::dust(0.5));
        }
        assert_eq!(key(&detailed, &baked), before);

        // What the baker reads still changes it.
        if let Some(m) = detailed.material_mut(detailed.meshes()[0].node) {
            m.color = [0.2, 0.9, 0.2];
        }
        assert_ne!(key(&detailed, &baked), before);
    }

    /// A key that changes with the engine throws away the light of every room. When this fails after
    /// an update and the baker reads nothing new, the new fields belong in `cache::text`.
    #[test]
    fn an_update_of_the_engine_leaves_the_key_alone() {
        let (mut scene, baked) = room();
        scene.add_point_light(baked.points[0]);
        scene.add_spot_light(SpotLight::new(Vec3::ONE, Vec3::NEG_Y, 0xffffff, 2.0, 5.0, 0.4));
        let settings = BakeSettings::default();
        let key = cache::bake_key(&scene, &baked, &settings, Vec3::ZERO, Vec3::ONE, [2, 2, 2]);
        assert_eq!(key, 0x0cc1_dbe3_d0ae_40db, "{key:#018x}");
    }

    #[test]
    fn runtime_lights_keep_their_direct_light_out_of_the_lightmap() {
        let dir = scratch("direct");
        let spec = BakeSpec::default().with_texels_per_unit(8.0);
        // The same lamp, once baked-only and once as a runtime light.
        let (mut baked_scene, baked) = room();
        baked_scene.ambient_light.intensity = 0.0;
        lit(
            "a",
            &mut baked_scene,
            &baked,
            &spec,
            BakeQuality::Draft,
            &dir,
        )
        .expect("bake");
        let (mut runtime_scene, baked) = room();
        runtime_scene.ambient_light.intensity = 0.0;
        runtime_scene.add_point_light(baked.points[0]);
        lit(
            "b",
            &mut runtime_scene,
            &BakedLights::default(),
            &spec,
            BakeQuality::Draft,
            &dir,
        )
        .expect("bake");
        assert_eq!(runtime_scene.point_lights().len(), 1);
        let sum = |s: &Scene| -> f64 {
            let texture = s.textures().last().expect("atlas");
            let scale = f64::from(s.meshes()[0].lightmap.expect("lightmap").intensity);
            texture
                .rgba()
                .as_chunks::<4>()
                .0
                .iter()
                .map(|p| f64::from(p[1]) * scale)
                .sum()
        };
        // Bounce light only is far dimmer than direct plus bounce.
        assert!(sum(&runtime_scene) < sum(&baked_scene) * 0.5);
        assert!(sum(&runtime_scene) > 0.0);
        let _ = std::fs::remove_dir_all(dir);
    }
}
