//! Directories that tests mount as a root, and the shell that a booting root
//! needs, because it is a /bin program (ADR 0110). Also what else the tests of
//! several crates share.

mod random;

use std::fs;
use std::path::{Path, PathBuf};

use six_assemble::hostfile::TempDir;

pub use random::{FNV_BASIS, Random, digest};

pub fn repository() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    here.ancestors().nth(2).unwrap_or(here).to_owned()
}

/// The programs of examples/bin that are the commands of the shell (ADR 0151).
pub const COMMANDS: [&str; 11] = [
    "ls", "cat", "more", "rm", "mv", "mkdir", "clear", "cp", "head", "wc", "grep",
];

/// A source of the repository with its includes written out, so it assembles in
/// any root.
fn whole(path: &Path) -> String {
    let source = fs::read_to_string(path).unwrap();
    let mut out = String::new();
    for line in source.lines() {
        let include = line.strip_prefix(".include \"");
        match include.and_then(|rest| rest.strip_suffix('"')) {
            Some(name) => out += &whole(&path.parent().unwrap().join(name)),
            None => out += line,
        }
        out.push('\n');
    }
    out
}

/// The source of a program of examples/bin, for any root.
pub fn program(name: &str) -> String {
    whole(&repository().join(format!("examples/bin/{name}.asm")))
}

/// The source of the shell, for any root.
pub fn shell() -> String {
    program("sh")
}

/// Writes the shell and its commands into bin/, but for those that are there.
pub fn install_shell(root: &Root) {
    for name in ["sh"].iter().chain(&COMMANDS) {
        let path = format!("bin/{name}.asm");
        if !root.exists(&path) {
            root.write(&path, program(name));
        }
    }
}

/// Copies the C compiler and its library.
pub fn install_compiler(root: &Root) {
    let library = repository().join("examples/lib/mcc");
    let library = fs::read_dir(library).unwrap().map(|file| {
        let name = file.unwrap().file_name().into_string().unwrap();
        format!("lib/mcc/{name}")
    });
    let tools = ["cpp", "mcc", "mcg65", "asm"].map(|tool| format!("bin/{tool}"));
    for name in library.chain(tools) {
        root.copy(&format!("examples/{name}"), &name);
    }
}

/// A temporary directory, which goes when this is dropped.
pub struct Root(TempDir);

impl Root {
    /// Makes the files, and a directory for each name that ends in a slash.
    pub fn new<B: AsRef<[u8]>>(files: &[(&str, B)]) -> Self {
        let root = Root(TempDir::new("six-root-").unwrap());
        for (name, body) in files {
            root.write(name, body);
        }
        root
    }

    pub fn empty() -> Self {
        Self::new::<&str>(&[])
    }

    /// The files, the shell and its commands.
    pub fn with_shell<B: AsRef<[u8]>>(files: &[(&str, B)]) -> Self {
        let root = Self::new(files);
        install_shell(&root);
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
