//! Keeps images of compiled programs (ADR 0078). Go's version has the same
//! names and files, so both can share a cache.

use std::ffi::OsStr;
use std::fs;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use go65_assemble::hostfile;
use sha2::{Digest, Sha256};

use crate::{Error, Toolchain};

/// The two files of an entry.
struct Entry {
    image: PathBuf,
    /// The state of the source, then the files the build read.
    inputs: PathBuf,
}

impl Entry {
    /// The entry of the source at an absolute path.
    fn of(source: &Path, cache: &Path) -> Entry {
        let sum = Sha256::digest(source.as_os_str().as_bytes());
        let name: String = sum.iter().map(|b| format!("{b:02x}")).collect();
        Entry {
            image: cache.join(name.clone() + ".img"),
            inputs: cache.join(name + ".dep"),
        }
    }

    fn remove(&self) {
        // An entry that is not there is as good as removed.
        let _ = fs::remove_file(&self.image);
        let _ = fs::remove_file(&self.inputs);
    }
}

fn modified(path: &Path) -> io::Result<SystemTime> {
    fs::metadata(path)?.modified()
}

/// Names one state of the source file: its modification time and size. The
/// entry is fresh only for exactly that state, so a source restored to an older
/// time (git checkout, cp -p) is not mistaken for the cached one.
fn state(source: &Path) -> Option<String> {
    let info = fs::metadata(source).ok()?;
    let time = info.modified().ok()?;
    let nanos = match time.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_nanos() as i128,
        Err(before) => -(before.duration().as_nanos() as i128),
    };
    Some(format!("inputs {nanos} {}", info.len()))
}

/// Writes through a temporary file and a rename, so no partial entry is ever
/// read.
fn write(cache: &Path, path: &Path, body: &[u8]) -> io::Result<()> {
    let (mut file, temp) = hostfile::create_temp(cache, "tmp-")?;
    let done = file.write_all(body).and_then(|()| fs::rename(&temp, path));
    if done.is_err() {
        let _ = fs::remove_file(&temp);
    }
    done
}

impl Toolchain {
    /// `compile` with a cache. The image is kept in `cache`, outside the mounted
    /// root, under a name taken from the source's absolute path, with the list
    /// of the files the build read. A later call loads it unless the source, a
    /// file it read, or a toolchain file is newer than the image. A failed
    /// compile saves nothing and drops the old entry; a cache that cannot be
    /// written is ignored.
    pub fn compile_cached(&self, source: &Path, cache: &Path) -> Result<Vec<u8>, Error> {
        let Ok(source) = hostfile::absolute(source) else {
            return self.compile(source);
        };
        let entry = Entry::of(&source, cache);
        if let Some(image) = self.cached(&source, &entry) {
            return Ok(image);
        }
        // Taken before the compile, so an edit during it is seen.
        let state = state(&source);
        match self.build(&source) {
            Ok((image, read)) => {
                let saved = save(cache, &entry, &image, &read, &state.unwrap_or_default());
                if saved.is_err() {
                    let _ = fs::remove_file(&entry.image);
                }
                Ok(image)
            }
            Err(err) => {
                entry.remove();
                Err(err)
            }
        }
    }

    /// The saved image, when there is one and it is fresh.
    fn cached(&self, source: &Path, entry: &Entry) -> Option<Vec<u8>> {
        let made = modified(&entry.image).ok()?;
        let list = fs::read(&entry.inputs).ok()?;
        let mut lines = list.split(|&b| b == b'\n').filter(|line| !line.is_empty());
        if lines.next()? != state(source)?.as_bytes() {
            return None;
        }
        let read: Vec<&Path> = lines
            .map(|line| Path::new(OsStr::from_bytes(line)))
            .collect();
        let read = || read.iter().copied().chain([source]);
        let tools = ["cc65", "ca65", "ld65"].map(|name| self.bin(name));
        let target = ["go65.lib", "go65.cfg", "include/go65.h"].map(|name| self.target(name));
        let toolchain = tools.iter().chain(&target).map(PathBuf::as_path);
        let fresh = |path: &Path| modified(path).is_ok_and(|time| time <= made);
        // A symlink may lead elsewhere now, or the root may be another one than
        // in the run that saved the entry: compile again, which reports it.
        let current = read().chain(toolchain).all(fresh) && read().all(|path| self.allowed(path));
        current.then(|| fs::read(&entry.image).ok())?
    }
}

fn save(
    cache: &Path,
    entry: &Entry,
    image: &[u8],
    read: &[PathBuf],
    state: &str,
) -> io::Result<()> {
    fs::create_dir_all(cache)?;
    let mut list = state.as_bytes().to_vec();
    list.push(b'\n');
    for path in read {
        list.extend(path.as_os_str().as_bytes());
        list.push(b'\n');
    }
    write(cache, &entry.inputs, &list)?;
    write(cache, &entry.image, image)
}
