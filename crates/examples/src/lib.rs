//! What the tests of the C programs in examples/ share: the programs, built by
//! cc65 on the host and by cpp, mcc and asm in the machine, and a stage to run
//! them on. They test 6502 code, so they run optimized and count for no
//! coverage.

mod disc;
mod ear;
mod show;
mod songs;
mod workshop;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

use go65_cc::Toolchain;
pub use go65_testroot::{Root, repository};

pub use disc::{Disc, IMAGE_FILE, SCENE_FILE, WHISTLE};
pub use ear::{Ears, Recording};
pub use show::{EVENING, Show, after};
pub use songs::{CAROLS, Carol};
pub use workshop::Workshop;

pub const HZ: u64 = 1_023_000;
/// The cycles of 1/60 s.
pub const JIFFY: u64 = 17050;

/// The cc65 that `make clib` leaves in tools/cc65.
pub fn toolchain() -> Toolchain {
    let toolchain = Toolchain {
        dir: repository().join("tools/cc65"),
        root: None,
    };
    toolchain.check().expect("run make clib");
    toolchain
}

type Built = Arc<OnceLock<Arc<Vec<u8>>>>;

/// The images of the sources in the repository, each built once.
static IMAGES: LazyLock<Mutex<HashMap<(Compiler, PathBuf), Built>>> = LazyLock::new(Mutex::default);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Compiler {
    /// On the host.
    Cc65,
    /// In the machine, as cc does it.
    Mcc,
}

pub const COMPILERS: [Compiler; 2] = [Compiler::Cc65, Compiler::Mcc];

impl Compiler {
    /// The load image of a source of the repository.
    pub fn build(self, name: &str) -> Arc<Vec<u8>> {
        let source = repository().join(name);
        let key = (self, source.clone());
        let built = IMAGES.lock().unwrap().entry(key).or_default().clone();
        let image = built.get_or_init(|| Arc::new(self.compile(&source)));
        image.clone()
    }

    pub fn compile(self, source: &Path) -> Vec<u8> {
        match self {
            Compiler::Cc65 => toolchain().compile(source).unwrap(),
            Compiler::Mcc => Workshop::new(source).build("").image(),
        }
    }
}

/// A source of examples/bin.
pub fn bin(name: &str) -> String {
    format!("examples/bin/{name}")
}
