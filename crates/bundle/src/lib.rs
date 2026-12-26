//! Prepares what the macOS app of `six` holds: the examples with every program
//! built, the include files, the licenses, the icon and Info.plist (ADR 0150).
//! It is a program for developers; `scripts/dmg.sh` makes the app of it.

mod icons;
mod licenses;
mod plist;
mod programs;

use std::fs;
use std::path::{Path, PathBuf};

use six_assemble::hostfile::describe;

pub use icons::{ICONS, iconset};
pub use licenses::{Crate, crates, texts};
pub use plist::plist;
pub use programs::{Contents, tracked};

/// Reads a file. The error names it.
fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|err| describe("open", path, &err))
}

/// Writes a file and makes the directories above it.
pub fn write(path: &Path, body: impl AsRef<[u8]>) -> Result<(), String> {
    let dir = path.parent().unwrap_or(path);
    fs::create_dir_all(dir).map_err(|err| describe("mkdir", dir, &err))?;
    fs::write(path, body).map_err(|err| describe("write", path, &err))
}

/// The top of the repository that this was built from.
pub fn repository() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    here.ancestors().nth(2).unwrap_or(here).to_owned()
}
