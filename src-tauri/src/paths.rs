//! Path comparisons and link checks at workstation boundaries.

use std::{fs, io, path::{Component, Path}};

/// Reject links including Windows junctions.
pub fn plain(path: &Path) -> bool {
    let metadata = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) => return e.kind() == io::ErrorKind::NotFound,
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 { return false; }
    }
    metadata.is_dir() || metadata.is_file()
}

/// Validate each existing component, including the selected root.
pub fn safe(root: &Path, relative: &Path) -> bool {
    let mut path = root.to_path_buf();
    plain(root) && relative.components().all(|part| {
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
