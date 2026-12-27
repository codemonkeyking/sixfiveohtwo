//! Copies the examples of an app into the user's root, and brings them up to
//! date without touching what the user changed (ADR 0150).

use std::collections::{HashMap, HashSet};
use std::fs::{self, File, Permissions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::SystemTime;

use sha2::{Digest, Sha256};
use six_assemble::hostfile::{create_temp, describe};

/// Why the root could not be brought up to date.
#[derive(Debug)]
pub enum Refusal {
    /// The system does not let the program use the root.
    Access(String),
    Other(String),
}

/// Words an error of the system.
fn failed(operation: &str, path: &Path) -> impl FnOnce(io::Error) -> Refusal {
    move |err| {
        let text = describe(operation, path, &err);
        match err.kind() {
            ErrorKind::PermissionDenied => Refusal::Access(text),
            _ => Refusal::Other(text),
        }
    }
}

pub fn digest(body: &[u8]) -> String {
    let sum = Sha256::digest(body);
    sum.iter().map(|b| format!("{b:02x}")).collect()
}

/// A digest and a path on each line.
fn entries(list: &str) -> impl Iterator<Item = (&str, &str)> {
    list.lines().filter_map(|line| line.split_once(' '))
}

pub struct Install<'a> {
    /// The app's files.
    pub files: &'a Path,
    /// Names each of them after its digest.
    pub list: &'a Path,
    pub root: &'a Path,
    /// What was installed: the digest of the list, then lines like its own.
    pub record: &'a Path,
}

/// Whose a file in the root is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    /// It is as the app left it, or not there yet.
    App,
    /// The user changed, made or deleted it.
    User,
}

/// The sources that a file can be made from (ADR 0100): `name.img`, `.name.i`,
/// `.name.asm` and `.name.d` belong to `name.c`, or `name.asm`.
fn sources(path: &str) -> Vec<String> {
    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
    let hidden = |end: &str| name.strip_prefix('.')?.strip_suffix(end);
    let stem = name.strip_suffix(".img");
    let stem = stem.or_else(|| [".i", ".asm", ".d"].into_iter().find_map(hidden));
    let slash = if dir.is_empty() { "" } else { "/" };
    let source = |end| stem.map(|stem| format!("{dir}{slash}{stem}{end}"));
    [".c", ".asm"].into_iter().filter_map(source).collect()
}

impl Install<'_> {
    pub fn run(&self) -> Result<(), Refusal> {
        let list = fs::read_to_string(self.list).map_err(failed("open", self.list))?;
        let version = digest(list.as_bytes());
        let record = if self.has_root()? {
            fs::read_to_string(self.record).unwrap_or_default()
        } else {
            String::new()
        };
        if record.lines().next() == Some(&version) {
            return Ok(());
        }
        let known: HashMap<&str, &str> = entries(&record).map(|(sum, path)| (path, sum)).collect();

        let state = |(sum, path)| (path, self.state(path, sum, known.get(path).copied()));
        let states: HashMap<&str, State> = entries(&list).map(state).collect();
        // What was made from a source of the user's must not hide the source.
        let kept = |path: &str| {
            let of_user = |path: &str| states.get(path) == Some(&State::User);
            of_user(path) || sources(path).iter().any(|source| of_user(source))
        };
        let kept: HashSet<&str> = states.keys().copied().filter(|path| kept(path)).collect();

        // One time for all, so nothing is older than what it was made from.
        let now = SystemTime::now();
        let mut installed = version + "\n";
        for (sum, path) in entries(&list) {
            let sum = if kept.contains(path) {
                known.get(path).copied().unwrap_or(sum)
            } else {
                self.copy(path, now)?;
                sum
            };
            installed += &format!("{sum} {path}\n");
        }
        write(self.record, installed.as_bytes(), now)
    }

    /// Makes the root if it is not there, and reports whether it was.
    fn has_root(&self) -> Result<bool, Refusal> {
        match fs::read_dir(self.root) {
            Ok(_) => Ok(true),
            Err(err) if err.kind() == ErrorKind::NotFound => {
                fs::create_dir_all(self.root).map_err(failed("mkdir", self.root))?;
                Ok(false)
            }
            Err(err) => Err(failed("open", self.root)(err)),
        }
    }

    fn state(&self, path: &str, new: &str, known: Option<&str>) -> State {
        let file = self.root.join(path);
        // A link may lead out of the root.
        let inside = Path::new(path)
            .ancestors()
            .filter(|p| !p.as_os_str().is_empty());
        if inside.map(|p| self.root.join(p)).any(|p| p.is_symlink()) {
            return State::User;
        }
        let unchanged = match fs::read(&file) {
            Ok(body) => {
                let sum = digest(&body);
                sum == new || known == Some(&sum)
            }
            Err(err) => err.kind() == ErrorKind::NotFound && known.is_none(),
        };
        if unchanged { State::App } else { State::User }
    }

    fn copy(&self, path: &str, now: SystemTime) -> Result<(), Refusal> {
        let from = self.files.join(path);
        let body = fs::read(&from).map_err(failed("open", &from))?;
        write(&self.root.join(path), &body, now)
    }
}

/// Writes through a temporary file and a rename, so no part of a file is ever
/// left in its place.
fn write(path: &Path, body: &[u8], time: SystemTime) -> Result<(), Refusal> {
    let dir = path.parent().unwrap_or(path);
    fs::create_dir_all(dir).map_err(failed("mkdir", dir))?;
    let (file, temp) = create_temp(dir, ".six-new-").map_err(failed("create", path))?;
    let done = fill(file, body, time).and_then(|()| fs::rename(&temp, path));
    if done.is_err() {
        let _ = fs::remove_file(&temp);
    }
    done.map_err(failed("write", path))
}

fn fill(mut file: File, body: &[u8], time: SystemTime) -> io::Result<()> {
    file.write_all(body)?;
    file.set_permissions(Permissions::from_mode(0o644))?;
    file.set_modified(time)
}
