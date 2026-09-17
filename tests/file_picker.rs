mod tests {
    use std::path::{Path, PathBuf};

    use shelfie_tui::tui::file_picker::*;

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
