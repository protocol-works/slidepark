//! The on-disk bake cache: a key hashed from everything a bake depends on, and the two files
//! a bake is stored as (`<name>-<quality>-<key>.png` for the atlas, `.bin` for the rest).

use std::collections::HashMap;
use std::fmt::Debug;
use std::path::Path;

use relic::core::BakeSettings;
use relic::prelude::*;

use super::BakedLight;
use crate::files::Files;
use crate::zone::{BakedLights, BuildResult};

/// Bump when the bake pipeline changes in a way that makes old cache files wrong.
const PIPELINE_VERSION: u32 = 4;
const MAGIC: &[u8; 8] = b"SLDPBAKE";

/// 64-bit FNV-1a.
struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    fn bytes(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    fn u32(&mut self, value: u32) {
        self.bytes(&value.to_le_bytes());
    }

    fn floats(&mut self, values: &[f32]) {
        for value in values {
            self.u32(value.to_bits());
        }
    }

    /// Hashes a value through its `Debug` text, which prints every field ([`text`]).
    fn debug(&mut self, value: &impl Debug) {
        self.bytes(text(value).as_bytes());
    }
}

/// The cache key of a bake: a hash of the scene's meshes, materials, the textures the baker
/// reads, every light, the sky terms and the settings.
pub(super) fn bake_key(
    scene: &Scene,
    baked: &BakedLights,
    settings: &BakeSettings,
    volume_min: Vec3,
    volume_max: Vec3,
    counts: [u32; 3],
) -> u64 {
    let mut hash = Fnv::new();
    hash.u32(PIPELINE_VERSION);
    hash.debug(settings);
    hash.floats(&volume_min.to_array());
    hash.floats(&volume_max.to_array());
    hash.debug(&counts);

    let mut texture_hashes: HashMap<u32, u64> = HashMap::new();
    let mut texture = |hash: &mut Fnv, id: Option<TextureId>| {
        let Some(id) = id else {
            hash.u32(0);
            return;
        };
        let digest = *texture_hashes.entry(id.raw()).or_insert_with(|| {
            let mut inner = Fnv::new();
            if let Some(tex) = scene.texture(id) {
                inner.u32(tex.width());
                inner.u32(tex.height());
                inner.bytes(tex.rgba());
            }
            inner.0
        });
        hash.bytes(&digest.to_le_bytes());
    };

    for mesh in scene.meshes() {
        hash.floats(&scene.world_matrix(mesh.node).to_cols_array());
        hash.u32(u32::from(scene.graph().world_visible(mesh.node)));
        match &mesh.geometry {
            Geometry::Custom(data) => {
                for vertex in &data.vertices {
                    hash.floats(&vertex.pos);
                    hash.floats(&vertex.normal);
                    hash.floats(&vertex.uv);
                }
                for index in &data.indices {
                    hash.bytes(&index.to_le_bytes());
                }
                for uv in &data.lightmap_uvs {
                    hash.floats(uv);
                }
            }
            parametric => hash.debug(parametric),
        }
        hash.debug(&baked_material(&mesh.material));
        texture(&mut hash, mesh.material.albedo_map);
        texture(&mut hash, mesh.material.emissive_map);
        hash.u32(u32::from(mesh.cast_shadow) | u32::from(mesh.shader.is_some()) << 1);
    }

    hash.debug(&scene.ambient_light);
    hash.debug(&scene.hemisphere_light);
    hash.debug(&scene.directional_light);
    hash.debug(&scene.extra_directional_lights());
    hash.debug(&scene.point_lights());
    hash.debug(&scene.spot_lights());
    hash.debug(&scene.rect_area_lights());
    hash.debug(baked);
    hash.0
}

/// The key of a bake that adds the lamps of the one keyed `lamps` to a share of the light `day`.
pub(super) fn on_top(lamps: u64, day: &BakedLight, share: f32) -> u64 {
    let mut hash = Fnv(lamps);
    // Another number when the lamps are traced in another way.
    hash.u32(7);
    hash.floats(&[share]);
    hash.bytes(&encode(day));
    hash.bytes(&day.rgba);
    hash.0
}

/// The text of `value` that goes into the key. The engine has gained fields since the first bakes
/// were made: the baker reads none of them, so their names stay out and those bakes keep their keys.
fn text(value: &impl Debug) -> String {
    const GAINED: [&str; 5] = [
        ", weathering: None",
        ", layer: None",
        ", marschner_hair: None",
        ", eye: None",
        ", world_origin: WorldOrigin(DVec3(0.0, 0.0, 0.0))",
    ];
    let text = format!("{value:?}");
    (GAINED.iter()).fold(text, |text, gained| text.replace(gained, ""))
}

/// The part of `material` the baker reads, for the key. The baker samples only the albedo map,
/// whose texels are hashed by content beside it, so every texture slot is cleared: their ids
/// shift whenever a zone registers one more texture. The normal, roughness and occlusion maps,
/// the detail map, parallax, weathering, a layer, hair and eyes shade the surface at runtime and
/// leave the bake alone.
pub(super) fn baked_material(material: &StandardMaterial) -> StandardMaterial {
    StandardMaterial {
        albedo_map: None,
        normal_map: None,
        roughness_map: None,
        emissive_map: None,
        ao_map: None,
        detail_map: None,
        parallax: None,
        weathering: None,
        layer: None,
        marschner_hair: None,
        eye: None,
        ..*material
    }
}

fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn put_f32s(out: &mut Vec<u8>, values: &[f32]) {
    for value in values {
        out.extend_from_slice(&value.to_le_bytes());
    }
}

/// Writes `light` as `<path>.png` and `<path>.bin`, removing older bakes of the same scene and
/// quality.
pub(super) fn store(
    cache_dir: &Path,
    name: &str,
    quality: &str,
    path: &Path,
    light: &BakedLight,
) -> BuildResult<()> {
    std::fs::create_dir_all(cache_dir)
        .map_err(|e| format!("cannot create {}: {e}", cache_dir.display()))?;
    let prefix = format!("{name}-{quality}-");
    if let Ok(entries) = std::fs::read_dir(cache_dir) {
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with(&prefix) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
    write(path, light)
}

/// Writes `light` as `<path>.png` (the atlas, when there is one) and `<path>.bin`.
pub(super) fn write(path: &Path, light: &BakedLight) -> BuildResult<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    if light.width > 0 && light.height > 0 {
        crate::render::write_png(
            &path.with_extension("png"),
            light.width,
            light.height,
            &light.rgba,
        )?;
    }
    let bin = path.with_extension("bin");
    std::fs::write(&bin, encode(light))
        .map_err(|e| format!("cannot write {}: {e}", bin.display()))?;
    Ok(())
}

/// The `.bin` form of `light`: everything but the atlas.
fn encode(light: &BakedLight) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    put_u32(&mut out, PIPELINE_VERSION);
    put_u32(&mut out, light.width);
    put_u32(&mut out, light.height);
    put_f32s(&mut out, &[light.intensity]);
    put_u32(&mut out, u32::from(light.bicubic));
    put_u32(&mut out, light.placements.len() as u32);
    for (index, scale, offset) in &light.placements {
        put_u32(&mut out, *index);
        put_f32s(&mut out, scale);
        put_f32s(&mut out, offset);
    }
    put_f32s(&mut out, &light.volume_min);
    put_f32s(&mut out, &light.volume_max);
    for count in light.volume_counts {
        put_u32(&mut out, count);
    }
    put_u32(&mut out, light.probes.len() as u32);
    for probe in &light.probes {
        for face in probe {
            put_f32s(&mut out, face);
        }
    }
    out
}

/// A cursor over the `.bin` file.
struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*head)
    }

    fn u32(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }

    fn f32(&mut self) -> Option<f32> {
        self.take().map(f32::from_le_bytes)
    }

    fn f32s<const N: usize>(&mut self) -> Option<[f32; N]> {
        let mut out = [0.0; N];
        for value in &mut out {
            *value = self.f32()?;
        }
        Some(out)
    }
}

/// Reads the bake stored at `<path>.png` / `<path>.bin`, or `None` when it is missing or
/// unreadable (the caller then bakes again).
pub(super) fn load(path: &Path) -> Option<BakedLight> {
    let bin = std::fs::read(path.with_extension("bin")).ok()?;
    let png = std::fs::read(path.with_extension("png")).ok();
    decode(&bin, png.as_deref())
}

/// The bake `bake/<name>.{bin,png}` of the asset files, or `None` when none was shipped.
pub(super) fn shipped(files: &Files, name: &str) -> Option<BakedLight> {
    let read = |ext: &str| files.read(&format!("bake/{name}.{ext}")).ok();
    decode(&read("bin")?, read("png").as_deref())
}

/// A bake from its `.bin` bytes and, when it has an atlas, the atlas image (PNG or WebP).
/// `None` when the bytes are not a bake of this pipeline or the atlas does not match.
pub(super) fn decode(bin: &[u8], atlas: Option<&[u8]>) -> Option<BakedLight> {
    let mut reader = Reader(bin);
    if &reader.take::<8>()? != MAGIC || reader.u32()? != PIPELINE_VERSION {
        return None;
    }
    let (width, height) = (reader.u32()?, reader.u32()?);
    let intensity = reader.f32()?;
    let bicubic = reader.u32()? != 0;
    let mut placements = Vec::new();
    for _ in 0..reader.u32()? {
        placements.push((reader.u32()?, reader.f32s::<2>()?, reader.f32s::<2>()?));
    }
    let (volume_min, volume_max) = (reader.f32s::<3>()?, reader.f32s::<3>()?);
    let volume_counts = [reader.u32()?, reader.u32()?, reader.u32()?];
    let mut probes = Vec::new();
    for _ in 0..reader.u32()? {
        let mut probe = [[0.0; 3]; 6];
        for face in &mut probe {
            *face = reader.f32s::<3>()?;
        }
        probes.push(probe);
    }

    let rgba = if width > 0 && height > 0 {
        let atlas = relic::image::decode_image(atlas?).ok()?;
        if atlas.width() != width || atlas.height() != height {
            return None;
        }
        atlas.rgba().to_vec()
    } else {
        Vec::new()
    };
    Some(BakedLight {
        width,
        height,
        rgba,
        intensity,
        bicubic,
        placements,
        volume_min,
        volume_max,
        volume_counts,
        probes,
    })
}
