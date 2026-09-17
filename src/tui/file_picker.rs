use std::path::{Path, PathBuf};

/// Extensions treated as selectable cover images — the formats the `image`
/// decoder is built with (`jpeg`, `png`, `webp`).
pub const IMAGE_EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

/// What a browser row points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// The synthetic `..` row going one level up.
    Parent,
    /// A subdirectory that can be entered.
    Dir,
    /// A selectable image file.
    File,
}

/// A single row of the cover file browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub kind: EntryKind,
}

impl Entry {
    /// Whether activating this entry navigates instead of selecting a file.
    pub fn is_dir(&self) -> bool {
        matches!(self.kind, EntryKind::Parent | EntryKind::Dir)
    }
}

/// Whether a path looks like a supported cover image, by extension.
pub fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| IMAGE_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Hidden entries start with a dot.
fn is_hidden(name: &str) -> bool {
    name.starts_with('.')
}

/// List a directory as browser rows: `..` first (unless at the filesystem
/// root), then subdirectories, then supported image files. Directories and
/// files are sorted case-insensitively by name. Hidden entries are skipped
/// unless `show_hidden`; symlinks are not followed (only real directories are
/// enterable).
pub fn list_dir(dir: &Path, show_hidden: bool) -> std::io::Result<Vec<Entry>> {
    let mut dirs = Vec::new();
    let mut files = Vec::new();

    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if !show_hidden && is_hidden(&name) {
            continue;
        }
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            dirs.push(Entry {
                path,
                name,
                kind: EntryKind::Dir,
            });
        } else if file_type.is_file() && is_image(&path) {
            files.push(Entry {
                path,
                name,
                kind: EntryKind::File,
            });
        }
    }

    dirs.sort_by_key(|e| e.name.to_lowercase());
    files.sort_by_key(|e| e.name.to_lowercase());

    let mut entries = Vec::with_capacity(dirs.len() + files.len() + 1);
    if let Some(parent) = dir.parent() {
        entries.push(Entry {
            path: parent.to_path_buf(),
            name: "..".into(),
            kind: EntryKind::Parent,
        });
    }
    entries.extend(dirs);
    entries.extend(files);
    Ok(entries)
}

/// The directory the browser starts in: the configured one when it is a
/// readable directory, otherwise the user's home, otherwise the filesystem
/// root.
pub fn resolve_start_dir(configured: &str, home: Option<PathBuf>) -> PathBuf {
    let configured = configured.trim();
    if !configured.is_empty() {
        let resolved = PathBuf::from(crate::backup::resolve_path(configured));
        if is_readable_dir(&resolved) {
            return resolved;
        }
    }
    if let Some(home) = home {
        if is_readable_dir(&home) {
            return home;
        }
    }
    PathBuf::from("/")
}

/// The current user's home directory, when `$HOME` is set.
pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

fn is_readable_dir(path: &Path) -> bool {
    path.is_dir() && std::fs::read_dir(path).is_ok()
}
