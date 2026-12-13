//! Where the loading screen's files come from: a site's manifest and its files, read from a
//! folder on disk (`--site`) or downloaded by the web page.
//!
//! The manifest (`assets/manifest.txt` in a built site) has one line per file:
//! `group<TAB>path<TAB>url<TAB>bytes`. `group` is the scene that reads the file first (or
//! `sound`), in the order the game is built; `path` is the name the game asks for; `url` is
//! where the file is, relative to the manifest (it may be a compressed form of the original);
//! `bytes` is its size there.

use std::path::PathBuf;

use crate::files::{Bytes, Files};

/// The group of the sound files, which are decoded after every scene is built.
pub const SOUND_GROUP: &str = "sound";

/// One line of the manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The scene that reads the file first, or [`SOUND_GROUP`].
    pub group: String,
    /// The path the game asks for.
    pub path: String,
    /// Where the file is, relative to the manifest.
    pub url: String,
    /// Its size there.
    pub bytes: u64,
}

/// Parses a manifest. Blank lines and lines starting with `#` are skipped.
pub fn parse_manifest(text: &str) -> Result<Vec<Entry>, String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|(number, line)| {
            let fields: Vec<&str> = line.split('\t').collect();
            let [group, path, url, bytes] = fields[..] else {
                return Err(format!("manifest line {}: expected 4 fields", number + 1));
            };
            let bytes = bytes
                .trim()
                .parse()
                .map_err(|e| format!("manifest line {}: {e}", number + 1))?;
            Ok(Entry {
                group: group.to_owned(),
                path: path.to_owned(),
                url: url.to_owned(),
                bytes,
            })
        })
        .collect()
}

/// How far the download has come.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Bytes downloaded.
    pub loaded: u64,
    /// Bytes in all, known up front from the manifest.
    pub total: u64,
    /// The file arriving now, or empty.
    pub item: String,
}

/// A download in progress.
pub trait Source {
    /// Moves the files that arrived since the last call into `files` and reports how far the
    /// download has come, or why it failed.
    fn poll(&mut self, files: &Files) -> Result<Progress, String>;

    /// Whether every file of `group` has arrived.
    fn group_done(&self, group: &str) -> bool;
}

/// A built site read from a folder on disk, a slice at a time, as if it were downloaded: the
/// native way to try the web build's assets and its loading screen.
pub struct FolderSource {
    root: PathBuf,
    entries: Vec<Entry>,
    /// Index of the next entry to read.
    next: usize,
    loaded: u64,
    /// Bytes read per poll.
    per_poll: u64,
}

impl FolderSource {
    /// Reads `<site>/assets/manifest.txt`. `per_poll` bytes are read per frame.
    pub fn open(site: impl Into<PathBuf>, per_poll: u64) -> Result<Self, String> {
        let root = site.into().join("assets");
        let manifest = root.join("manifest.txt");
        let text = std::fs::read_to_string(&manifest)
            .map_err(|e| format!("{} could not be read: {e}", manifest.display()))?;
        Ok(Self {
            root,
            entries: parse_manifest(&text)?,
            next: 0,
            loaded: 0,
            per_poll: per_poll.max(1),
        })
    }
}

impl Source for FolderSource {
    fn poll(&mut self, files: &Files) -> Result<Progress, String> {
        let mut budget = self.per_poll;
        while budget > 0
            && let Some(entry) = self.entries.get(self.next)
        {
            let path = self.root.join(&entry.url);
            let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            budget = budget.saturating_sub(bytes.len() as u64);
            self.loaded += bytes.len() as u64;
            files.insert(entry.path.clone(), Bytes::from(bytes));
            self.next += 1;
        }
        Ok(Progress {
            loaded: self.loaded,
            total: self.entries.iter().map(|e| e.bytes).sum(),
            item: self
                .entries
                .get(self.next)
                .map(|e| e.path.clone())
                .unwrap_or_default(),
        })
    }

    fn group_done(&self, group: &str) -> bool {
        self.entries[self.next.min(self.entries.len())..]
            .iter()
            .all(|e| e.group != group)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manifest_lists_group_path_url_and_size() {
        let text = "# group\tpath\turl\tbytes\nobservatory\tobservatory/a.png\tobservatory/a.webp\t12\n\nsound\taudio/b.flac\taudio/b.flac\t7\n";
        let entries = parse_manifest(text).expect("parses");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].url, "observatory/a.webp");
        assert_eq!(entries[1].group, SOUND_GROUP);
        assert_eq!(entries[1].bytes, 7);
        assert!(parse_manifest("a\tb\tc").is_err());
    }

    #[test]
    fn a_folder_arrives_a_slice_at_a_time_and_groups_finish_in_order() {
        let site = std::env::temp_dir().join(format!("slidepark-site-{}", std::process::id()));
        let assets = site.join("assets");
        std::fs::create_dir_all(assets.join("z")).expect("dir");
        std::fs::write(assets.join("z/one.bin"), [1; 10]).expect("write");
        std::fs::write(assets.join("z/two.bin"), [2; 10]).expect("write");
        std::fs::write(
            assets.join("manifest.txt"),
            "first\tz/one\tz/one.bin\t10\nsecond\tz/two\tz/two.bin\t10\n",
        )
        .expect("write");
        let mut source = FolderSource::open(&site, 5).expect("opens");
        let files = Files::memory(Default::default());
        assert!(!source.group_done("first"));
        let progress = source.poll(&files).expect("reads");
        assert_eq!((progress.loaded, progress.total), (10, 20));
        assert_eq!(progress.item, "z/two");
        assert!(source.group_done("first") && !source.group_done("second"));
        assert_eq!(files.read("z/one").expect("arrived").len(), 10);
        source.poll(&files).expect("reads");
        assert!(source.group_done("second"));
        let _ = std::fs::remove_dir_all(site);
    }
}
