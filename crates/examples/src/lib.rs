//! What the tests of the C programs in examples/ share: the programs, built by
//! cpp, mcc and asm in the machine, and a stage to run them on. They test 6502
//! code, so they run optimized and count for no coverage.

mod disc;
mod ear;
mod ir;
mod library;
mod rom;
mod show;
mod songs;
mod tools;
mod workshop;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

pub use six_testroot::{Root, repository};

pub use disc::{Disc, IMAGE_FILE, SCENE_FILE, WHISTLE};
pub use ear::{Ears, Recording};
pub use ir::{print_form, record_names};
pub use library::library;
pub use rom::build_rom;
pub use show::{EVENING, Show, after};
pub use songs::{CAROLS, Carol};
pub use tools::{TOOLS, build, build_all, committed};
pub use workshop::Workshop;

pub const HZ: u64 = 1_023_000;
/// The cycles of 1/60 s.
pub const JIFFY: u64 = 17050;

type Built = Arc<OnceLock<Arc<Vec<u8>>>>;

/// The images of the sources in the repository, each built once.
static IMAGES: LazyLock<Mutex<HashMap<PathBuf, Built>>> = LazyLock::new(Mutex::default);

/// The load image of a source of the repository.
pub fn image(name: &str) -> Arc<Vec<u8>> {
    let source = repository().join(name);
    let mut images = IMAGES.lock().unwrap();
    let built = images.entry(source.clone()).or_default().clone();
    drop(images);
    let image = built.get_or_init(|| Arc::new(compile(&source)));
    image.clone()
}

/// Builds a source in the machine, as cc does it.
pub fn compile(source: &Path) -> Vec<u8> {
    Workshop::new(source).build("").image()
}

/// A source of examples/bin.
pub fn bin(name: &str) -> String {
    format!("examples/bin/{name}")
}
