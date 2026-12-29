//! Testing: fresh temp folders for building fake workstations, removed when dropped.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A fresh temp folder that is removed when dropped.
#[derive(Debug)]
pub struct Temp(pub PathBuf);

impl Temp {
    pub fn new() -> Self {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("workstation-test-{}-{n}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Temp(dir)
    }

    /// Creates `<temp>/<rel>` and its parents, and returns it.
    pub fn dir(&self, rel: &str) -> PathBuf {
        let path = self.0.join(rel);
        fs::create_dir_all(&path).unwrap();
        path
    }

    /// Writes `<temp>/<rel>`, creating its folder, and returns its path.
    pub fn file(&self, rel: &str, text: &str) -> PathBuf {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }
}

impl Temp {
    /// Holds `<temp>/<rel>` as a virus scanner does: until it's dropped nobody else can read it, only replace it.
    #[cfg(windows)]
    pub fn hold(&self, rel: &str) -> fs::File {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_DELETE: u32 = 4;
        fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_DELETE).open(self.0.join(rel)).unwrap()
    }

    /// Links `<temp>/<link>` to the folder `<temp>/<target>`: a junction on Windows, which needs no special rights.
    pub fn link(&self, target: &str, link: &str) {
        let (target, link) = (self.0.join(target), self.0.join(link));
        #[cfg(unix)]
        std::os::unix::fs::symlink(target, link).unwrap();
        #[cfg(windows)]
        {
            let native = |path: PathBuf| path.to_string_lossy().replace('/', "\\");
            let made = std::process::Command::new("cmd")
                .args(["/C", "mklink", "/J", &native(link), &native(target)])
                .output()
                .unwrap();
            assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        }
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
