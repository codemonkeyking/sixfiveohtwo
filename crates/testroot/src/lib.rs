//! Directories that tests mount as a root, and the shell that a booting root
//! needs, because it is a /bin program (ADR 0110). Also what else the tests of
//! several crates share.

mod random;

use std::fs;
use std::path::{Path, PathBuf};

use go65_assemble::hostfile::TempDir;

pub use random::{FNV_BASIS, Random, digest};

pub fn repository() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    here.ancestors().nth(2).unwrap_or(here).to_owned()
}

/// The source of examples/bin/sh.asm with its include of include/os.asm written
/// out, so it assembles in any root.
pub fn shell() -> String {
    let read = |name: &str| fs::read_to_string(repository().join(name)).unwrap();
    let include = ".include \"../../include/os.asm\"";
    read("examples/bin/sh.asm").replacen(include, &read("include/os.asm"), 1)
}

/// A temporary directory, which goes when this is dropped.
pub struct Root(TempDir);

impl Root {
    /// Makes the files, and a directory for each name that ends in a slash.
    pub fn new<B: AsRef<[u8]>>(files: &[(&str, B)]) -> Self {
        let root = Root(TempDir::new("go65-root-").unwrap());
        for (name, body) in files {
            root.write(name, body);
        }
        root
    }

    pub fn empty() -> Self {
        Self::new::<&str>(&[])
    }

    /// The files and the shell.
    pub fn with_shell<B: AsRef<[u8]>>(files: &[(&str, B)]) -> Self {
        let root = Self::new(files);
        if !root.join("bin/sh.asm").exists() {
            root.write("bin/sh.asm", shell());
        }
        root
    }

    pub fn path(&self) -> &Path {
        self.0.path()
    }

    pub fn join(&self, name: &str) -> PathBuf {
        self.path().join(name)
    }

    pub fn write(&self, name: &str, body: impl AsRef<[u8]>) {
        let path = self.join(name);
        if name.ends_with('/') {
            fs::create_dir_all(path).unwrap();
            return;
        }
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    /// Copies a file of the repository.
    pub fn copy(&self, from: &str, to: &str) {
        self.write(to, fs::read(repository().join(from)).unwrap());
    }

    pub fn read(&self, name: &str) -> String {
        let body = fs::read(self.join(name)).unwrap();
        String::from_utf8_lossy(&body).into_owned()
    }

    pub fn exists(&self, name: &str) -> bool {
        self.join(name).exists()
    }
}
