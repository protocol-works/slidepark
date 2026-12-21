//! Where the game's files come from: the `assets/` folder on disk, or (in the browser) the
//! bytes the page downloaded before the game started.
//!
//! Paths are always relative to the asset root and use `/`, like `cinema/brick_albedo.jpg`.
//! Every read goes through [`Files`], so the native build and the web build load the same
//! scenes from the same names. On disk, [`Files::record`] notes which files are read and by
//! which scene, which is how `--export-web` knows what the web build must download.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::zone::BuildResult;

/// A file's contents, shared without copying.
pub type Bytes = Arc<[u8]>;

/// One file read while recording: its path and the group (scene) that read it first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    /// The group that was loading when the file was first read.
    pub group: String,
    /// The file's path under the asset root.
    pub path: String,
}

/// The files read so far, in first-read order, and the group now loading.
#[derive(Debug, Default)]
pub struct Log {
    group: String,
    reads: Vec<Read>,
}

/// A read-only set of files addressed by relative path. Cheap to clone: clones share the
/// same files and the same read log.
#[derive(Clone, Debug)]
pub enum Files {
    /// Files under a directory on disk.
    Disk {
        /// The directory paths are resolved against.
        root: PathBuf,
        /// Records reads when present (see [`Files::record`]).
        log: Option<Arc<Mutex<Log>>>,
    },
    /// Files held in memory, by path. More can arrive while scenes are built
    /// ([`Files::insert`]), and raw bytes can be dropped once a scene is built
    /// ([`Files::evict`]) while keeping the key so [`Files::exists`] stays accurate.
    Memory(Arc<Mutex<HashMap<String, Option<Bytes>>>>),
}

impl Default for Files {
    /// The `assets/` directory: the one in the working directory if it exists, otherwise the
    /// one next to `Cargo.toml`.
    fn default() -> Self {
        let local = PathBuf::from("assets");
        let root = if local.is_dir() {
            local
        } else {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
        };
        Self::disk(root)
    }
}

impl Files {
    /// The files under `root`.
    pub fn disk(root: impl Into<PathBuf>) -> Self {
        Self::Disk {
            root: root.into(),
            log: None,
        }
    }

    /// Files held in memory.
    pub fn memory(files: HashMap<String, Bytes>) -> Self {
        let map = files.into_iter().map(|(k, v)| (k, Some(v))).collect();
        Self::Memory(Arc::new(Mutex::new(map)))
    }

    /// Adds a file to a memory set (ignored on disk).
    pub fn insert(&self, rel: String, bytes: Bytes) {
        if let Self::Memory(files) = self
            && let Ok(mut files) = files.lock()
        {
            files.insert(rel, Some(bytes));
        }
    }

    /// Drops the raw bytes of every in-memory file matching `predicate` (ignored on disk),
    /// returning how many files were evicted. Their paths stay known to [`Self::exists`] so
    /// already-decoded texture caches still hit.
    pub fn evict(&self, predicate: impl Fn(&str) -> bool) -> usize {
        let Self::Memory(files) = self else {
            return 0;
        };
        let Ok(mut files) = files.lock() else {
            return 0;
        };
        let mut evicted = 0;
        for (path, slot) in files.iter_mut() {
            if slot.is_some() && predicate(path) {
                *slot = None;
                evicted += 1;
            }
        }
        evicted
    }

    /// The same files, noting every path read from now on (disk only).
    pub fn record(self) -> Self {
        match self {
            Self::Disk { root, .. } => Self::Disk {
                root,
                log: Some(Arc::new(Mutex::new(Log::default()))),
            },
            memory => memory,
        }
    }

    /// Names the group (scene) that is loading, for the files it reads first.
    pub fn set_group(&self, group: &str) {
        if let Self::Disk { log: Some(log), .. } = self
            && let Ok(mut log) = log.lock()
        {
            group.clone_into(&mut log.group);
        }
    }

    /// Every path read since [`Self::record`], in the order first read.
    pub fn reads(&self) -> Vec<Read> {
        match self {
            Self::Disk { log: Some(log), .. } => {
                log.lock().map(|log| log.reads.clone()).unwrap_or_default()
            }
            _ => Vec::new(),
        }
    }

    /// The path as it is shown in messages: the full path on disk.
    pub fn describe(&self, rel: &str) -> String {
        match self {
            Self::Disk { root, .. } => root.join(rel).display().to_string(),
            Self::Memory(_) => rel.to_owned(),
        }
    }

    /// Lists relative file paths whose prefix matches `prefix` and whose raw bytes are present.
    pub fn paths_with_prefix(&self, prefix: &str) -> Vec<String> {
        let mut out = Vec::new();
        match self {
            Self::Disk { root, .. } => {
                let dir_rel = prefix.trim_end_matches('/');
                if let Ok(entries) = std::fs::read_dir(root.join(dir_rel)) {
                    for entry in entries.flatten() {
                        if entry.path().is_file() {
                            let rel = format!("{dir_rel}/{}", entry.file_name().to_string_lossy());
                            if rel.starts_with(prefix) {
                                out.push(rel);
                            }
                        }
                    }
                }
            }
            Self::Memory(files) => {
                if let Ok(files) = files.lock() {
                    for (path, slot) in files.iter() {
                        if slot.is_some() && path.starts_with(prefix) {
                            out.push(path.clone());
                        }
                    }
                }
            }
        }
        out.sort_unstable();
        out
    }

    /// Whether `rel` exists.
    pub fn exists(&self, rel: &str) -> bool {
        match self {
            Self::Disk { root, .. } => root.join(rel).is_file(),
            Self::Memory(files) => files.lock().is_ok_and(|f| f.contains_key(rel)),
        }
    }

    /// The bytes of `rel`, or an error that names it.
    pub fn read(&self, rel: &str) -> BuildResult<Bytes> {
        match self {
            Self::Disk { root, log } => {
                let path = root.join(rel);
                let bytes = std::fs::read(&path)
                    .map_err(|e| format!("{} could not be read: {e}", path.display()))?;
                if let Some(log) = log
                    && let Ok(mut log) = log.lock()
                    && !log.reads.iter().any(|r| r.path == rel)
                {
                    let group = log.group.clone();
                    log.reads.push(Read {
                        group,
                        path: rel.to_owned(),
                    });
                }
                Ok(Bytes::from(bytes))
            }
            Self::Memory(files) => files
                .lock()
                .ok()
                .and_then(|f| f.get(rel).and_then(Option::clone))
                .ok_or_else(|| format!("{rel} was not downloaded").into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_files_answer_by_path() {
        let files = Files::memory(HashMap::from([(
            "a/b.png".to_owned(),
            Bytes::from([1, 2, 3]),
        )]));
        assert!(files.exists("a/b.png") && !files.exists("a/c.png"));
        assert_eq!(files.read("a/b.png").expect("read").as_ref(), &[1, 2, 3]);
        files.insert("a/c.png".to_owned(), Bytes::from([4]));
        assert!(files.exists("a/c.png"));
        assert_eq!(files.read("a/c.png").expect("read").as_ref(), &[4]);
        let err = files.read("a/d.png").expect_err("missing");
        assert!(err.to_string().contains("a/d.png"), "{err}");
    }

    #[test]
    fn evict_drops_raw_bytes_while_keeping_paths_known() {
        let files = Files::memory(HashMap::from([
            ("observatory/a.jpg".to_owned(), Bytes::from([1, 2, 3])),
            ("audio/wind.flac".to_owned(), Bytes::from([4, 5])),
        ]));
        assert_eq!(files.evict(|p| p.starts_with("observatory/")), 1);
        assert_eq!(files.evict(|p| p.starts_with("observatory/")), 0);
        assert!(files.exists("observatory/a.jpg"));
        assert!(files.read("observatory/a.jpg").is_err());
        assert_eq!(
            files.read("audio/wind.flac").expect("kept").as_ref(),
            &[4, 5]
        );
    }

    #[test]
    fn a_recording_lists_each_file_once_with_the_group_that_read_it_first() {
        let root = std::env::temp_dir().join(format!("slidepark-files-{}", std::process::id()));
        std::fs::create_dir_all(root.join("z")).expect("dir");
        std::fs::write(root.join("z/one.bin"), [1]).expect("write");
        std::fs::write(root.join("z/two.bin"), [2]).expect("write");
        let files = Files::disk(&root).record();
        files.set_group("first");
        files.read("z/one.bin").expect("read");
        files.set_group("second");
        let shared = files.clone();
        shared.read("z/one.bin").expect("read");
        shared.read("z/two.bin").expect("read");
        assert_eq!(
            files.reads(),
            vec![
                Read {
                    group: "first".into(),
                    path: "z/one.bin".into()
                },
                Read {
                    group: "second".into(),
                    path: "z/two.bin".into()
                },
            ]
        );
        let _ = std::fs::remove_dir_all(root);
    }
}
