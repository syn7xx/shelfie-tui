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

#[cfg(test)]
mod tests {
    use super::*;

    fn touch(dir: &Path, name: &str) {
        std::fs::write(dir.join(name), b"x").unwrap();
    }

    #[test]
    fn test_is_image_is_case_insensitive_and_extension_based() {
        assert!(is_image(Path::new("a.png")));
        assert!(is_image(Path::new("a.JPG")));
        assert!(is_image(Path::new("a.jpeg")));
        assert!(is_image(Path::new("a.WebP")));
        assert!(!is_image(Path::new("a.gif")));
        assert!(!is_image(Path::new("noext")));
    }

    #[test]
    fn test_list_dir_sorts_directories_first_then_files() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        std::fs::create_dir(root.join("Zeta")).unwrap();
        std::fs::create_dir(root.join("alpha")).unwrap();
        touch(root, "b.png");
        touch(root, "A.jpg");
        touch(root, "notes.txt");

        let entries = list_dir(root, false).unwrap();
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["..", "alpha", "Zeta", "A.jpg", "b.png"]);
    }

    #[test]
    fn test_list_dir_hides_dotfiles_unless_requested() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        touch(root, ".hidden.png");
        touch(root, "shown.png");

        let hidden = list_dir(root, false).unwrap();
        assert!(!hidden.iter().any(|e| e.name == ".hidden.png"));

        let all = list_dir(root, true).unwrap();
        assert!(all.iter().any(|e| e.name == ".hidden.png"));
    }

    #[test]
    fn test_list_dir_marks_parent_and_omits_it_at_root() {
        let tmp = tempfile::tempdir().unwrap();
        let sub = tmp.path().join("sub");
        std::fs::create_dir(&sub).unwrap();

        let entries = list_dir(&sub, false).unwrap();
        assert_eq!(entries[0].kind, EntryKind::Parent);
        assert_eq!(entries[0].path, tmp.path());

        let root_entries = list_dir(Path::new("/"), false).unwrap();
        assert!(!root_entries.iter().any(|e| e.kind == EntryKind::Parent));
    }

    #[test]
    fn test_list_dir_errors_on_missing_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let missing = tmp.path().join("nope");
        assert!(list_dir(&missing, false).is_err());
    }

    #[test]
    fn test_resolve_start_dir_prefers_readable_configured_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let configured = tmp.path().to_str().unwrap();
        let home = tempfile::tempdir().unwrap();

        let start = resolve_start_dir(configured, Some(home.path().to_path_buf()));
        assert_eq!(start, tmp.path());
    }

    #[test]
    fn test_resolve_start_dir_falls_back_to_home_then_root() {
        let home = tempfile::tempdir().unwrap();
        let start = resolve_start_dir("", Some(home.path().to_path_buf()));
        assert_eq!(start, home.path());

        let start = resolve_start_dir("/definitely/not/here", Some(home.path().to_path_buf()));
        assert_eq!(start, home.path());

        let start = resolve_start_dir("", None);
        assert_eq!(start, PathBuf::from("/"));
    }
}
