//! Paths: comparisons and link checks at workstation boundaries. Everything that takes a path from outside goes
//! through here, so nothing reads or writes past the workstation or through a link.

use std::path::{Component, Path, PathBuf};
use std::{fs, io};

/// True for a plain file or folder, or nothing at all; false for links, Windows junctions included.
pub fn plain(path: &Path) -> bool {
    let metadata = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) => return e.kind() == io::ErrorKind::NotFound,
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    metadata.is_dir() || metadata.is_file()
}

/// Whether `relative` stays inside `root` with no link on the way, the root itself included.
pub fn safe(root: &Path, relative: &Path) -> bool {
    let mut path = root.to_path_buf();
    plain(root)
        && relative.components().all(|part| {
            let Component::Normal(name) = part else { return false };
            path.push(name);
            plain(&path)
        })
}

/// A path as `os` compares it: case is ignored on Windows and macOS, `\` and `/` are alike on Windows only, and a
/// trailing separator never counts.
pub fn compare_form(os: &str, path: &str) -> String {
    match os {
        "windows" => path.replace('/', "\\").trim_end_matches('\\').to_lowercase(),
        "macos" => path.trim_end_matches('/').to_lowercase(),
        _ => path.trim_end_matches('/').to_string(),
    }
}

/// What two paths to the same place on this system share, to look one up among many.
pub fn path_key(path: &str) -> String {
    compare_form(std::env::consts::OS, path)
}

/// Whether two paths name the same place on this system.
pub fn same_path(a: &str, b: &str) -> bool {
    path_key(a) == path_key(b)
}

/// The absolute folder at `relative` in a workstation, refusing paths that leave it, go through a link or aren't folders.
pub fn folder_of(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let full = root.join(relative);
    if !safe(root, Path::new(relative)) || !full.is_dir() {
        return Err(format!("{relative} isn't a folder in this workstation."));
    }
    Ok(full)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Temp;

    #[test]
    fn a_folder_stays_inside_the_workstation() {
        let temp = Temp::new();
        temp.dir("tools/rename");
        temp.file("tools/readme.md", "");
        assert!(folder_of(&temp.0, "tools/rename/").is_ok());
        for path in ["tools/readme.md", "tools/missing/", "../", "tools/../../x", "C:/Windows/", "/etc"] {
            assert!(folder_of(&temp.0, path).is_err(), "{path}");
        }
    }

    #[test]
    fn a_folder_is_never_reached_through_a_link() {
        let temp = Temp::new();
        temp.dir("elsewhere/inner");
        temp.dir("ws");
        temp.link("elsewhere", "ws/tools");
        assert!(!safe(&temp.0.join("ws"), Path::new("tools")));
        assert!(folder_of(&temp.0.join("ws"), "tools/inner").is_err());
    }
}
