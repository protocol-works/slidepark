//! Making the textures of a finished scene small and held once: pictures the game draws itself keep to
//! the same size as those from files, and a picture that an earlier scene already has is that one.

use std::collections::{HashMap, HashSet};

use relic::prelude::*;

use crate::assets::shrink::to_budget;

/// Everything two textures have in common that look the same wherever they are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Look {
    size: (u32, u32),
    levels: u32,
    srgb: bool,
    mipmaps: bool,
    anisotropy: u8,
    wrap: TextureWrap,
    filter: TextureFilter,
    pixels: u64,
}

impl Look {
    fn of(texture: &Texture2D) -> Self {
        let levels = texture.mip_level_count();
        Self {
            size: (texture.width(), texture.height()),
            levels,
            srgb: texture.srgb(),
            mipmaps: texture.generate_mipmaps(),
            anisotropy: texture.anisotropy(),
            wrap: texture.wrap(),
            filter: texture.filter(),
            pixels: (0..levels)
                .filter_map(|level| texture.mip_level(level))
                .fold(0, digest),
        }
    }
}

/// Goes on from `digest` over `pixels`, every one of them: they are not there to be compared once the
/// texture is on the GPU alone.
fn digest(digest: u64, pixels: &[u8]) -> u64 {
    let (pairs, rest) = pixels.as_chunks::<8>();
    let step = |hash: u64, word: u64| {
        let mixed = (hash.rotate_left(5) ^ word).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        mixed ^ (mixed >> 32)
    };
    let hash = pairs
        .iter()
        .fold(digest, |hash, pair| step(hash, u64::from_le_bytes(*pair)));
    rest.iter()
        .fold(hash, |hash, byte| step(hash, u64::from(*byte)))
}

/// The textures of every scene built so far.
#[derive(Debug, Default)]
pub(super) struct SharedTextures {
    held: HashMap<Look, Texture2D>,
    /// What was put in the place of a texture, by its [`Texture2D::content_id`].
    instead: HashMap<u64, Texture2D>,
    /// The content ids that stay as they are.
    settled: HashSet<u64>,
}

impl SharedTextures {
    /// Halves the textures of `scene` until they have no more than `colour` texels, or `data` if they
    /// are none to look at, and exchanges those an earlier scene has for its own. What is without mips
    /// is light that was baked, and stays as it is.
    ///
    /// A scene that is `filmed` needs the pixels of all it has: it takes none that has let go of them.
    pub fn share(
        &mut self,
        scene: &mut Scene,
        (colour, data): (Option<u32>, Option<u32>),
        filmed: bool,
    ) {
        for index in 0..scene.textures().len() {
            let id = TextureId::from_raw(index as u32);
            let Some(texture) = scene.texture(id) else {
                continue;
            };
            let own = texture.content_id();
            if !texture.has_pixels()
                || texture.compressed().is_some()
                || self.settled.contains(&own)
            {
                continue;
            }
            let fits = |other: &&Texture2D| other.has_pixels() || !filmed;
            if let Some(other) = self.instead.get(&own).filter(fits) {
                let other = other.clone();
                scene.replace_texture(id, other);
                continue;
            }
            let budget = if texture.srgb() { colour } else { data };
            let small = match budget {
                Some(budget) if texture.generate_mipmaps() && texture.mip_level_count() == 1 => {
                    to_budget(texture.clone(), budget).0
                }
                _ => texture.clone(),
            };
            let look = Look::of(&small);
            let held = match self.held.get(&look).filter(fits) {
                Some(earlier) => earlier.clone(),
                None => {
                    self.held.insert(look, small.clone());
                    self.settled.insert(small.content_id());
                    small
                }
            };
            if held.content_id() != own {
                self.instead.insert(own, held.clone());
                scene.replace_texture(id, held);
            }
        }
    }

    /// Lets go of the pixels of every texture that `keep` keeps a copy of elsewhere, and forgets the
    /// others.
    pub fn release(&mut self, mut keep: impl FnMut(&mut Texture2D) -> bool) {
        let mut kept = |texture: &mut Texture2D| !texture.has_pixels() || keep(texture);
        self.held.retain(|_, texture| kept(texture));
        self.instead.retain(|_, texture| kept(texture));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: (Option<u32>, Option<u32>) = (None, None);

    fn picture(side: u32, tone: u8) -> Texture2D {
        Texture2D::from_rgba8(side, side, vec![tone; (side * side * 4) as usize])
    }

    fn scene(textures: impl IntoIterator<Item = Texture2D>) -> Scene {
        let mut scene = Scene::new();
        for texture in textures {
            scene.add_texture(texture);
        }
        scene
    }

    fn ids(scene: &Scene) -> Vec<u64> {
        scene.textures().iter().map(Texture2D::content_id).collect()
    }

    #[test]
    fn what_is_drawn_twice_is_held_once() {
        let mut shared = SharedTextures::default();
        let mut first = scene([picture(8, 1), picture(8, 2), picture(8, 1)]);
        let before = ids(&first);
        shared.share(&mut first, NONE, false);
        assert_eq!(ids(&first), [before[0], before[1], before[0]]);
        let linear = picture(8, 1).with_srgb(false);
        let mut second = scene([picture(8, 2), linear.clone()]);
        shared.share(&mut second, NONE, false);
        assert_eq!(ids(&second), [before[1], linear.content_id()]);
    }

    #[test]
    fn a_drawn_picture_keeps_to_the_size_and_baked_light_does_not() {
        let mut shared = SharedTextures::default();
        let light = picture(16, 3).with_generate_mipmaps(false);
        let sheet = picture(16, 4);
        let mut scenes = [(); 2].map(|()| scene([sheet.clone(), light.clone()]));
        for scene in &mut scenes {
            shared.share(scene, (Some(64), Some(16)), false);
            let sizes: Vec<u32> = scene.textures().iter().map(Texture2D::width).collect();
            assert_eq!(sizes, [8, 16]);
        }
        assert_eq!(ids(&scenes[0]), ids(&scenes[1]), "it is made small once");
    }

    #[test]
    fn a_filmed_scene_takes_nothing_without_pixels() {
        let mut shared = SharedTextures::default();
        shared.share(&mut scene([picture(8, 1)]), NONE, false);
        shared.release(|texture| texture.release_pixels());
        let mut filmed = scene([picture(8, 1)]);
        let own = ids(&filmed);
        shared.share(&mut filmed, NONE, true);
        assert_eq!(ids(&filmed), own);
        assert!(filmed.textures()[0].has_pixels());
        let mut other = scene([picture(8, 1)]);
        shared.share(&mut other, NONE, false);
        assert_eq!(ids(&other), own, "and what comes after it takes its");
    }
}
