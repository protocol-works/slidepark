//! Background texture pre-decoding and resident-directory pruning helpers on [`super::Assets`].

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
    }

    /// Retains only cached textures belonging to `keep_dirs` (plus `"shared"` and `"vr"`).
    pub(crate) fn retain_dirs(&mut self, keep_dirs: &[&str]) {
        let keep = |path: &str| {
            path.starts_with("shared/")
                || path.starts_with("vr/")
                || keep_dirs
                    .iter()
                    .any(|d| path.strip_prefix(d).is_some_and(|rest| rest.starts_with('/')))
        };
        self.textures.retain(|(path, _), _| keep(path));
        self.derived.retain(|(path, _), _| keep(path));
        self.relief.retain(|path, _| keep(path));
    }
}
