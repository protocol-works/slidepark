//! Background texture pre-decoding and resident-directory pruning helpers on [`super::Assets`].

use std::collections::HashSet;

use relic::prelude::Texture2D;

use super::{Assets, EXTENSIONS, TexKind};

impl Assets {
    /// Pre-decodes eligible textures under `<dir>/` into [`Self::textures`] on a background thread.
    pub(crate) fn predecode_dir(&mut self, dir: &str) {
        for rel in self.files.paths_with_prefix(&format!("{dir}/")) {
            let lower = rel.to_ascii_lowercase();
            let Some((stem, ext)) = lower.rsplit_once('.') else {
                continue;
            };
            if !EXTENSIONS.contains(&ext)
                || stem.ends_with("_height")
                || stem.ends_with("_normalgl")
            {
                continue;
            }
            let kind = if stem.ends_with("_normal")
                || stem.ends_with("_roughness")
                || stem.ends_with("_ao")
                || stem.ends_with("_mask")
            {
                TexKind::Data
            } else {
                TexKind::Color
            };
            let _ = self.texture(&rel, kind);
        }
    }

    /// Merges pre-decoded textures from a background [`Assets`] cache into `self`.
    pub(crate) fn absorb(&mut self, other: Self) {
        for (k, v) in other.textures {
            self.textures.entry(k).or_insert(v);
        }
        for (k, v) in other.derived {
            self.derived.entry(k).or_insert(v);
        }
        for (k, v) in other.relief {
            self.relief.entry(k).or_insert(v);
        }
        for (k, v) in other.grains {
            self.grains.entry(k).or_insert(v);
        }
    }

    /// Retains only cached textures belonging to `keep_dirs` (plus `"shared"` and `"vr"`).
    pub(crate) fn retain_dirs(&mut self, keep_dirs: &[&str]) {
        drop(self.take_outside(keep_dirs));
    }

    /// Removes every cached texture outside `keep_dirs` (and `"shared"` and `"vr"`) and returns
    /// them in a cache of their own, so the caller can free them on another thread.
    pub(crate) fn take_outside(&mut self, keep_dirs: &[&str]) -> Self {
        let keep = |path: &str| {
            path.starts_with("shared/")
                || path.starts_with("vr/")
                || keep_dirs.iter().any(|d| {
                    path.strip_prefix(d)
                        .is_some_and(|rest| rest.starts_with('/'))
                })
        };
        let mut out = self.empty_like();
        out.textures = self
            .textures
            .extract_if(|(path, _), _| !keep(path))
            .collect();
        out.derived = self
            .derived
            .extract_if(|(path, _), _| !keep(path))
            .collect();
        out.relief = self.relief.extract_if(|path, _| !keep(path)).collect();
        out
    }

    /// The [`Texture2D::content_id`] of every texture that is kept here.
    pub(crate) fn content(&self) -> HashSet<u64> {
        (self.textures.values().map(|(texture, _)| texture))
            .chain(self.derived.values())
            .chain(self.relief.values())
            .chain(self.grains.values())
            .map(Texture2D::content_id)
            .collect()
    }

    /// A cache sharing (not copying: textures are reference counted) every texture under
    /// `dirs`, `"shared"` and `"vr"`, and every grain, with the same limits as `self`.
    pub(crate) fn share_dirs(&self, dirs: &[&str]) -> Self {
        let wanted = |path: &str| {
            path.starts_with("shared/")
                || path.starts_with("vr/")
                || dirs.iter().any(|d| {
                    path.strip_prefix(d)
                        .is_some_and(|rest| rest.starts_with('/'))
                })
        };
        let mut out = self.empty_like();
        out.textures = (self.textures.iter())
            .filter(|((path, _), _)| wanted(path))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        out.derived = (self.derived.iter())
            .filter(|((path, _), _)| wanted(path))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        out.relief = (self.relief.iter())
            .filter(|(path, _)| wanted(path))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        out.grains = self.grains.clone();
        out
    }

    /// An empty cache reading the same files with the same limits.
    fn empty_like(&self) -> Self {
        Self::with_files(self.files.clone())
            .with_max_texels(self.max_texels)
            .with_data_max_texels(self.data_max_texels)
            .with_plain_halved(self.plain_halved)
            .with_anisotropy(self.anisotropy)
    }
}
