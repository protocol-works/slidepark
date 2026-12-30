//! Textures from the asset files (see [`Files`]) and the materials built from them.
//!
//! Files live under `assets/<zone>/` and are named `<name>_<map>.<ext>` with `ext` one of
//! `jpg`, `jpeg`, `png`, `webp`:
//!
//! | suffix | meaning | colour space |
//! | --- | --- | --- |
//! | `_albedo` | base colour (alpha is opacity) | sRGB |
//! | `_normal` | tangent-space normal, green pointing down the image (DirectX style) | linear |
//! | `_normalgl` | the same with green pointing up (OpenGL style); flipped on load | linear |
//! | `_roughness` | roughness in the green channel (a grey image works) | linear |
//! | `_ao` | ambient occlusion in the red channel | linear |
//! | `_height` | height, brighter is higher; used to derive a normal map when none exists | linear |
//! | `_emissive` | glow colour | sRGB |
//!
//! A file that is asked for and missing is an error that names the full path. Nothing here
//! runs per frame: load everything inside `build`.

#![allow(
    dead_code,
    reason = "a toolkit for the zone and link files; not every helper is used yet"
)]

pub mod detail;
pub mod normal;
pub mod shrink;
#[cfg(all(feature = "streaming", not(target_arch = "wasm32")))]
mod streaming;
pub mod uv;

use std::collections::HashMap;
use std::path::PathBuf;

use relic::image::decode_image;
use relic::prelude::*;

use self::detail::{Grain, Surface};
use crate::files::Files;
use crate::zone::{BuildCtx, BuildResult};

/// Anisotropic filtering ratio given to every loaded texture.
const ANISOTROPY: u8 = 8;
/// File extensions tried, in order. Pre-compressed `.ktx2` (e.g. ASTC for Quest 3) wins when
/// packed alongside source images.
const EXTENSIONS: [&str; 5] = ["ktx2", "jpg", "jpeg", "png", "webp"];

/// How a texture's bytes are interpreted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TexKind {
    /// Colour, stored with the sRGB curve (albedo, emissive).
    Color,
    /// Data, stored linearly (normals, roughness, occlusion, height).
    Data,
}

/// Loads textures once and hands out cheap shared copies.
#[derive(Debug)]
pub struct Assets {
    files: Files,
    /// Loaded textures, with how many times each was halved to fit [`Self::max_texels`].
    textures: HashMap<(String, TexKind), (Texture2D, u32)>,
    derived: HashMap<(String, u32), Texture2D>,
    /// Normal maps with the height in their alpha, by texture set (`<dir>/<name>`).
    relief: HashMap<String, Texture2D>,
    /// Grain textures, drawn once.
    grains: HashMap<Grain, Texture2D>,
    /// Most texels a texture keeps (on a phone or tablet); `None` keeps every texture whole.
    max_texels: Option<u32>,
    /// Optional tighter texel budget for data maps (normal, roughness, AO, height).
    data_max_texels: Option<u32>,
    /// Whether colour with nothing fine in it is halved once more (on a phone or tablet).
    plain_halved: bool,
    /// Anisotropic filtering ratio applied to loaded textures (`1..=16`).
    anisotropy: u8,
}

impl Assets {
    /// A loader reading the `assets/` directory (see [`Files::default`]).
    pub fn new() -> Self {
        Self::with_files(Files::default())
    }

    /// A loader rooted at the directory `root`.
    pub fn with_root(root: impl Into<PathBuf>) -> Self {
        Self::with_files(Files::disk(root))
    }

    /// A loader reading `files`.
    pub fn with_files(files: Files) -> Self {
        Self {
            files,
            textures: HashMap::new(),
            derived: HashMap::new(),
            relief: HashMap::new(),
            grains: HashMap::new(),
            max_texels: None,
            data_max_texels: None,
            plain_halved: false,
            anisotropy: ANISOTROPY,
        }
    }

    /// Halves every texture over `max_texels` texels at load until it fits (see [`shrink`], which
    /// allows maps other than colour less); `None` keeps them whole.
    pub fn with_max_texels(mut self, max_texels: Option<u32>) -> Self {
        self.max_texels = max_texels;
        self
    }

    /// Optional tighter texel budget for non-color data maps (`_normal`, `_roughness`, `_ao`,
    /// `_height`); falls back to `max_texels` when `None`.
    pub fn with_data_max_texels(mut self, data_max_texels: Option<u32>) -> Self {
        self.data_max_texels = data_max_texels;
        self
    }

    /// Whether colour that looks the same at half the size is halved once more
    /// ([`shrink::halved_if_plain`]).
    pub fn with_plain_halved(mut self, plain_halved: bool) -> Self {
        self.plain_halved = plain_halved;
        self
    }

    /// Anisotropic filtering ratio applied to every loaded texture (clamped to `1..=16`).
    pub fn with_anisotropy(mut self, anisotropy: u8) -> Self {
        self.anisotropy = anisotropy.clamp(1, 16);
        self
    }

    /// Where the files come from.
    pub fn files(&self) -> &Files {
        &self.files
    }

    /// Loads `rel` (a path under `assets/`, with its extension) as a tiling, mip-mapped,
    /// anisotropically filtered texture. Cached by path and kind.
    pub fn texture(&mut self, rel: &str, kind: TexKind) -> BuildResult<Texture2D> {
        self.texture_halved(rel, kind).map(|(texture, _)| texture)
    }

    /// [`Self::texture`] for whoever reads its pixels or changes it into another texture. In the
    /// browser a texture that is on the GPU has let go of them ([`Self::release`]), and then this
    /// decodes the file again; that copy is not kept, and must not be drawn itself.
    pub fn pixels(&mut self, rel: &str, kind: TexKind) -> BuildResult<Texture2D> {
        let texture = self.texture(rel, kind)?;
        if texture.has_pixels() {
            return Ok(texture);
        }
        self.decode_halved(rel, kind).map(|(texture, _)| texture)
    }

    /// Lets go of the pixels of every texture that `keep` keeps a copy of elsewhere, releasing the
    /// handle it is given, and forgets the textures it does not keep: sources of others, and
    /// pictures no scene has taken. What a later scene still needs of those is decoded again.
    pub fn release(&mut self, mut keep: impl FnMut(&mut Texture2D) -> bool) {
        let mut kept = |texture: &mut Texture2D| !texture.has_pixels() || keep(texture);
        self.textures.retain(|_, (texture, _)| kept(texture));
        self.derived.retain(|_, texture| kept(texture));
        self.relief.retain(|_, texture| kept(texture));
        self.grains.retain(|_, texture| kept(texture));
    }

    /// [`Self::texture`], with how many times it was halved to fit the texel budget.
    fn texture_halved(&mut self, rel: &str, kind: TexKind) -> BuildResult<(Texture2D, u32)> {
        if let Some(loaded) = self.textures.get(&(rel.to_owned(), kind)) {
            return Ok(loaded.clone());
        }
        let loaded = self.decode_halved(rel, kind)?;
        self.textures.insert((rel.to_owned(), kind), loaded.clone());
        Ok(loaded)
    }

    /// Decodes `rel` (halved to `max_texels` if set) without inserting it into [`Self::textures`],
    /// so intermediate source images (`_height`, `_normalgl`) are dropped as soon as their derived
    /// maps are built. Reuses an existing cached copy if one that still has its pixels is present.
    fn decode_halved(&self, rel: &str, kind: TexKind) -> BuildResult<(Texture2D, u32)> {
        if let Some(loaded) = self.textures.get(&(rel.to_owned(), kind))
            && loaded.0.has_pixels()
        {
            return Ok(loaded.clone());
        }
        // Prefer a pre-compressed sibling `.ktx2` (e.g. ASTC for Quest 3) when packed alongside
        // an explicitly named `.png`/`.jpg` asset.
        let ktx2_path = rel
            .rsplit_once('.')
            .filter(|(_, ext)| !ext.eq_ignore_ascii_case("ktx2"))
            .map(|(stem, _)| format!("{stem}.ktx2"))
            .filter(|candidate| self.files.exists(candidate));
        let path = ktx2_path.as_deref().unwrap_or(rel);
        let bytes = self.files.read(path).map_err(|e| format!("texture {e}"))?;
        let mut texture = decode_image(&bytes)
            .map_err(|e| {
                format!(
                    "texture {} could not be decoded: {e}",
                    self.files.describe(path)
                )
            })?
            .with_wrap(TextureWrap::Repeat)
            .with_filter(TextureFilter::Linear)
            .with_anisotropy(self.anisotropy);
        if texture.compressed().is_some() {
            // GPU block-compressed KTX2 carries its own sRGB/linear format and mip chain.
            return Ok((texture, 0));
        }
        texture = texture.with_srgb(kind == TexKind::Color);
        let (texture, halvings) = match self.max_texels(kind) {
            Some(budget) => shrink::to_budget(texture, budget),
            None => (texture, 0),
        };
        Ok(match kind {
            TexKind::Color if self.plain_halved => (shrink::halved_if_plain(texture), halvings),
            _ => (texture, halvings),
        })
    }

    /// Most texels a texture of `kind` keeps; `None` keeps all of them.
    pub fn max_texels(&self, kind: TexKind) -> Option<u32> {
        match kind {
            TexKind::Color => self.max_texels,
            TexKind::Data => self
                .data_max_texels
                .or_else(|| self.max_texels.map(|b| shrink::share(b, TexKind::Data))),
        }
    }

    /// The path under `assets/` of `<dir>/<name><suffix>.<ext>` for the first extension that
    /// exists, or `None`.
    pub fn find(&self, dir: &str, name: &str, suffix: &str) -> Option<String> {
        EXTENSIONS.iter().find_map(|ext| {
            let rel = format!("{dir}/{name}{suffix}.{ext}");
            self.files.exists(&rel).then_some(rel)
        })
    }

    /// A normal map derived from the height map at `rel`. Cached by path and strength.
    pub fn normal_from_height(&mut self, rel: &str, strength: f32) -> BuildResult<Texture2D> {
        let key = (rel.to_owned(), strength.to_bits());
        if let Some(texture) = self.derived.get(&key) {
            return Ok(texture.clone());
        }
        let (height, halvings) = self.decode_halved(rel, TexKind::Data)?;
        // A halved height map rises twice as far per texel: the same relief needs half the
        // strength.
        let strength = strength / (1_u32 << halvings.min(16)) as f32;
        let derived = normal::normal_from_height(&height, strength);
        self.derived.insert(key, derived.clone());
        Ok(derived)
    }

    /// The normal map of a texture set: `_normal`, else `_normalgl` flipped, else derived from
    /// `_height` with `height_strength`, else `None`.
    fn normal_for(
        &mut self,
        dir: &str,
        name: &str,
        height_strength: f32,
    ) -> BuildResult<Option<Texture2D>> {
        if let Some(rel) = self.find(dir, name, "_normal") {
            return self.texture(&rel, TexKind::Data).map(Some);
        }
        if let Some(rel) = self.find(dir, name, "_normalgl") {
            let key = (rel.clone(), u32::MAX);
            if let Some(texture) = self.derived.get(&key) {
                return Ok(Some(texture.clone()));
            }
            let (raw, _) = self.decode_halved(&rel, TexKind::Data)?;
            let flipped = normal::flip_green(&raw);
            self.derived.insert(key, flipped.clone());
            return Ok(Some(flipped));
        }
        if let Some(rel) = self.find(dir, name, "_height") {
            return self.normal_from_height(&rel, height_strength).map(Some);
        }
        Ok(None)
    }

    /// Builds a textured PBR material from the set `assets/<dir>/<name>_*`.
    ///
    /// `_albedo` is required; `_normal` / `_normalgl` / `_height`, `_roughness`, `_ao` and
    /// `_emissive` are used when present. `tile_m` is how many metres one repeat of the texture
    /// covers, for meshes whose UVs are in metres (see [`uv`]); pass `1.0` for a mesh with
    /// ordinary `0..1` UVs to show the texture once per face.
    ///
    /// The material is non-metallic with roughness `1.0` times the roughness map (`0.8` without
    /// one). Adjust the returned material freely: `.with_metallic(1.0)`, `.with_roughness(..)`,
    /// `.with_normal_scale(..)`, `.with_color_hex(..)` to tint. The engine has no metallic map:
    /// a material is metal or it is not.
    pub fn material(
        &mut self,
        scene: &mut Scene,
        dir: &str,
        name: &str,
        tile_m: f32,
    ) -> BuildResult<StandardMaterial> {
        self.material_with(scene, dir, name, tile_m, Surface::NONE)
    }

    /// [`Self::material`] with surface detail (see [`detail`]): `surface`'s grain over it and,
    /// when it asks for relief, the set's `_height` map in the normal map's alpha for parallax.
    /// A relief without a `_height` map is an error that names the path it looked for.
    pub fn material_with(
        &mut self,
        scene: &mut Scene,
        dir: &str,
        name: &str,
        tile_m: f32,
        surface: Surface,
    ) -> BuildResult<StandardMaterial> {
        let Some(albedo_rel) = self.find(dir, name, "_albedo") else {
            let wanted = self.files.describe(&format!("{dir}/{name}_albedo"));
            return Err(format!(
                "material '{name}': no albedo texture at {wanted}.{{jpg,jpeg,png,webp}}"
            )
            .into());
        };
        let albedo = self.texture(&albedo_rel, TexKind::Color)?;
        let tile = if tile_m.is_finite() && tile_m > 0.0 {
            1.0 / tile_m
        } else {
            1.0
        };
        let mut material = StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 0.8)
            .with_albedo_map(register(scene, &albedo))
            .with_uv_scale(tile, tile);
        let mut surface = surface;
        let set = format!("{dir}/{name}");
        if surface.wants_height()
            && let Some(packed) = self.relief.get(&set)
        {
            material = material.with_normal_map(register(scene, packed));
        } else if let Some(normal) = self.normal_for(dir, name, 2.5)? {
            let normal = if surface.wants_height() {
                if normal.compressed().is_some() {
                    // Block-compressed KTX2 normal maps have no CPU RGBA8 buffer to pack height
                    // into, and mobile VR disables parallax relief.
                    surface = surface.with_relief(0.0);
                    normal
                } else {
                    self.with_height(dir, name, normal)?
                }
            } else {
                normal
            };
            material = material.with_normal_map(register(scene, &normal));
        }
        if let Some(rel) = self.find(dir, name, "_roughness") {
            let map = self.texture(&rel, TexKind::Data)?;
            material = material
                .with_roughness(1.0)
                .with_roughness_map(register(scene, &map));
        }
        if let Some(rel) = self.find(dir, name, "_ao") {
            let map = self.texture(&rel, TexKind::Data)?;
            material = material
                .with_ao_map(register(scene, &map))
                .with_ao_intensity(1.0);
        }
        if let Some(rel) = self.find(dir, name, "_emissive") {
            let map = self.texture(&rel, TexKind::Color)?;
            material = material
                .with_emissive_map(register(scene, &map))
                .with_emissive(1.0);
        }
        let grain = surface.grain.map(|(grain, ..)| self.grain(scene, grain));
        Ok(surface.fit(material, grain))
    }

    /// The shared `grain` texture, registered with `scene`.
    pub fn grain(&mut self, scene: &mut Scene, grain: Grain) -> TextureId {
        let aniso = self.anisotropy;
        let texture = self
            .grains
            .entry(grain)
            .or_insert_with(|| grain.texture().with_anisotropy(aniso));
        register(scene, texture)
    }

    /// `normal` with the set's `_height` map, stretched and resampled to fit, in its alpha.
    fn with_height(&mut self, dir: &str, name: &str, normal: Texture2D) -> BuildResult<Texture2D> {
        let Some(rel) = self.find(dir, name, "_height") else {
            let wanted = self.files.describe(&format!("{dir}/{name}_height"));
            return Err(format!(
                "material '{name}': relief needs a height map at {wanted}.{{jpg,jpeg,png,webp}}"
            )
            .into());
        };
        let (height, _) = self.decode_halved(&rel, TexKind::Data)?;
        let height = detail::height_for_alpha(&height, normal.width(), normal.height());
        let packed = normal.with_height_in_alpha(&height).ok_or_else(|| {
            format!("material '{name}': height {rel} does not fit its normal map")
        })?;
        self.relief.insert(format!("{dir}/{name}"), packed.clone());
        Ok(packed)
    }
}

impl Default for Assets {
    fn default() -> Self {
        Self::new()
    }
}

/// Registers `texture` with `scene`, reusing the entry if the scene already holds it.
pub fn register(scene: &mut Scene, texture: &Texture2D) -> TextureId {
    let existing = scene
        .textures()
        .iter()
        .position(|t| t.content_id() == texture.content_id());
    match existing {
        Some(index) => TextureId::from_raw(index as u32),
        None => scene.add_texture(texture.clone()),
    }
}

impl BuildCtx<'_> {
    /// [`Assets::material`] for this zone's own asset directory.
    pub fn material(
        &mut self,
        scene: &mut Scene,
        name: &str,
        tile_m: f32,
    ) -> BuildResult<StandardMaterial> {
        self.assets.material(scene, self.dir, name, tile_m)
    }

    /// [`Assets::material_with`] for this zone's own asset directory.
    pub fn material_with(
        &mut self,
        scene: &mut Scene,
        name: &str,
        tile_m: f32,
        surface: Surface,
    ) -> BuildResult<StandardMaterial> {
        self.assets
            .material_with(scene, self.dir, name, tile_m, surface)
    }

    /// [`Assets::material`] for the directory shared by every zone, `assets/shared/`.
    pub fn shared_material(
        &mut self,
        scene: &mut Scene,
        name: &str,
        tile_m: f32,
    ) -> BuildResult<StandardMaterial> {
        self.assets.material(scene, "shared", name, tile_m)
    }

    /// Loads one texture from this zone's asset directory and registers it with `scene`.
    pub fn texture(
        &mut self,
        scene: &mut Scene,
        file: &str,
        kind: TexKind,
    ) -> BuildResult<TextureId> {
        let texture = self.assets.texture(&format!("{}/{file}", self.dir), kind)?;
        Ok(register(scene, &texture))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch asset tree holding `set/tile_albedo.png` and `set/tile_height.png`.
    fn scratch(tag: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("slidepark-assets-{tag}-{}", std::process::id()));
        let dir = root.join("set");
        std::fs::create_dir_all(&dir).expect("create scratch dir");
        for name in ["tile_albedo.png", "tile_height.png"] {
            let file = std::fs::File::create(dir.join(name)).expect("create png");
            let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), 4, 4);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let data: Vec<u8> = (0..16).flat_map(|i| [i * 16, 80, 40, 255]).collect();
            encoder
                .write_header()
                .and_then(|mut w| w.write_image_data(&data))
                .expect("write png");
        }
        root
    }

    #[test]
    fn a_missing_file_names_its_path() {
        let mut assets = Assets::with_root("/nonexistent-slidepark-root");
        let err = assets
            .texture("zone/brick_albedo.png", TexKind::Color)
            .expect_err("must fail");
        assert!(
            err.to_string()
                .contains("/nonexistent-slidepark-root/zone/brick_albedo.png")
        );
        let mut scene = Scene::new();
        let err = assets
            .material(&mut scene, "zone", "brick", 1.0)
            .expect_err("must fail");
        assert!(err.to_string().contains("zone/brick_albedo"), "{err}");
    }

    #[test]
    fn material_uses_the_maps_it_finds_and_shares_textures() {
        let root = scratch("material");
        let mut assets = Assets::with_root(&root);
        let mut scene = Scene::new();
        let a = assets
            .material(&mut scene, "set", "tile", 2.0)
            .expect("material");
        let b = assets
            .material(&mut scene, "set", "tile", 2.0)
            .expect("material");
        assert!(a.albedo_map.is_some() && a.normal_map.is_some() && a.roughness_map.is_none());
        assert_eq!(a.uv_scale, [0.5, 0.5]);
        // Albedo and the derived normal map, registered once each.
        assert_eq!(a.albedo_map, b.albedo_map);
        assert_eq!(scene.textures().len(), 2);
        let albedo = scene
            .texture(a.albedo_map.expect("albedo"))
            .expect("registered");
        assert!(albedo.srgb() && albedo.anisotropy() == ANISOTROPY);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_relief_puts_the_height_in_the_normal_maps_alpha() {
        let root = scratch("relief");
        let mut assets = Assets::with_root(&root);
        let mut scene = Scene::new();
        let surface = Surface::grain(Grain::Stone, 0.5, 0.5, 0.5).with_relief(0.01);
        let m = assets
            .material_with(&mut scene, "set", "tile", 2.0, surface)
            .expect("material");
        let normal = scene
            .texture(m.normal_map.expect("normal"))
            .expect("registered");
        let alphas: Vec<u8> = normal
            .rgba()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| p[3])
            .collect();
        // The scratch height ramps along each row: stretched, it spans the whole range.
        assert_eq!(alphas.iter().copied().max(), Some(255));
        assert_eq!(alphas.iter().copied().min(), Some(0));
        assert!(!normal.srgb());
        assert!(m.parallax.is_some() && m.detail_map.is_some());
        let grain = scene
            .texture(m.detail_map.expect("detail").texture)
            .expect("registered");
        assert!(!grain.srgb());

        // The plain material keeps an opaque normal map and no surface detail.
        let plain = assets
            .material(&mut scene, "set", "tile", 2.0)
            .expect("material");
        assert!(plain.parallax.is_none() && plain.detail_map.is_none());
        let plain_normal = scene
            .texture(plain.normal_map.expect("normal"))
            .expect("registered");
        assert!(
            plain_normal
                .rgba()
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[3] == 255)
        );

        // Intermediate height maps are dropped after deriving the normal/relief maps.
        assert!(
            !assets
                .textures
                .contains_key(&("set/tile_height.png".to_owned(), TexKind::Data))
        );
        // A relief with no height map names what it looked for.
        let err = assets
            .material_with(&mut scene, "set", "none", 1.0, surface)
            .expect_err("no albedo either");
        assert!(err.to_string().contains("none_albedo"), "{err}");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn ktx2_astc_texture_is_preferred_and_keeps_compressed_payload() {
        // Minimal valid 4x4 ASTC 4x4 UNORM (vkFormat 157) KTX2 with 1 void-extent block (16 B).
        let mut ktx2 = Vec::with_capacity(80 + 24 + 16);
        ktx2.extend_from_slice(&[
            0xAB, b'K', b'T', b'X', b' ', b'2', b'0', 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
        ]);
        for word in [157_u32, 1, 4, 4, 0, 0, 1, 1, 0] {
            ktx2.extend_from_slice(&word.to_le_bytes());
        }
        ktx2.extend_from_slice(&[0_u8; 32]); // dfd/kvd/sgd offsets & lengths
        for qword in [104_u64, 16, 16] {
            ktx2.extend_from_slice(&qword.to_le_bytes());
        }
        // ASTC void-extent constant color block (16 bytes).
        ktx2.extend_from_slice(&[
            0xFC, 0xFD, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x80, 0x00, 0x80, 0x00, 0xFF,
            0xFF, 0xFF,
        ]);

        let files = Files::memory(Default::default());
        files.insert(
            "set/norm_normal.ktx2".to_owned(),
            crate::files::Bytes::from(ktx2),
        );
        let mut assets = Assets::with_files(files).with_max_texels(Some(16));
        let tex = assets
            .texture("set/norm_normal.png", TexKind::Data)
            .expect("decodes sibling ktx2");
        assert_eq!((tex.width(), tex.height()), (4, 4));
        assert!(!tex.srgb());
        let compressed = tex.compressed().expect("keeps ASTC compressed levels");
        assert_eq!(
            compressed.format(),
            relic::core::CompressedFormat::astc(4, 4).expect("astc 4x4")
        );
        assert_eq!(compressed.level_count(), 1);
    }
}
