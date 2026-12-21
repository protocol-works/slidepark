//! The game's files as the app carries them. They are the web build's: `scripts/web-assets.py`
//! packs them with a manifest, and the final bakes come with them.

use slidepark::app::boot::parse_manifest;
use slidepark::files::{Bytes, Files};
use slidepark::zone::BuildResult;

/// Takes every file the manifest lists into memory, reading each with `read`.
pub fn load(read: impl Fn(&str) -> BuildResult<Bytes>) -> BuildResult<Files> {
    let manifest = read("manifest.txt")?;
    let files = Files::memory(Default::default());
    for entry in parse_manifest(std::str::from_utf8(&manifest)?)? {
        files.insert(entry.path, read(&entry.url)?);
    }
    Ok(files)
}
