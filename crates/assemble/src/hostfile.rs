//! Host paths and files as Go's standard library treats them, so that both
//! versions resolve the same paths and print the same errors (ADR 0135).

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, Read};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, process};

/// The shortest path that means the same, found without looking at the disk:
/// Go's `filepath.Clean`.
pub fn clean(path: &Path) -> PathBuf {
    let path = path.as_os_str().as_bytes();
    let absolute = path.starts_with(b"/");
    let mut parts: Vec<&[u8]> = Vec::new();
    for part in path.split(|&b| b == b'/') {
        match part {
            b"" | b"." => {}
            b".." if parts.last().is_some_and(|&last| last != b"..") => {
                parts.pop();
            }
            b".." if absolute => {}
            _ => parts.push(part),
        }
    }
    let mut out = if absolute { b"/".to_vec() } else { Vec::new() };
    out.extend(parts.join(&b'/'));
    if out.is_empty() {
        out.push(b'.');
    }
    PathBuf::from(OsStr::from_bytes(&out))
}

/// `rest` below `base`, even if it starts with a slash: Go's `filepath.Join`.
pub fn join(base: &Path, rest: &Path) -> PathBuf {
    if base.as_os_str().is_empty() {
        return clean(rest);
    }
    let mut path = base.as_os_str().to_owned();
    path.push("/");
    path.push(rest);
    clean(Path::new(&path))
}

/// Go's `filepath.Abs`.
pub fn absolute(path: &Path) -> io::Result<PathBuf> {
    if path.is_absolute() {
        return Ok(clean(path));
    }
    Ok(join(&env::current_dir()?, path))
}

/// Reads a whole file. The error is the text Go has for it, such as
/// `open x.asm: no such file or directory`.
pub fn read(path: &Path) -> Result<Vec<u8>, String> {
    let mut file = File::open(path).map_err(|err| describe("open", path, &err))?;
    let mut body = Vec::new();
    file.read_to_end(&mut body)
        .map_err(|err| describe("read", path, &err))?;
    Ok(body)
}

/// An error of the system as Go words it: the operation, the path, and the
/// system's text in lower case without its number.
pub fn describe(operation: &str, path: &Path, err: &io::Error) -> String {
    format!("{operation} {}: {}", path.display(), reason(err))
}

/// The system's text in lower case without its number.
pub fn reason(err: &io::Error) -> String {
    let text = err.to_string();
    let text = text.split(" (os error ").next().unwrap_or_default();
    text.to_lowercase()
}

/// Tries new names below `dir`, which start with `prefix`, until `create` makes
/// one that nothing had.
fn create_new<T>(
    dir: &Path,
    prefix: &str,
    create: impl Fn(&Path) -> io::Result<T>,
) -> io::Result<(T, PathBuf)> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    loop {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!("{prefix}{}-{n}", process::id()));
        match create(&path) {
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            result => return Ok((result?, path)),
        }
    }
}

/// Makes a file that only this user can read, as Go's `os.CreateTemp` does.
/// The caller removes it.
pub fn create_temp(dir: &Path, prefix: &str) -> io::Result<(File, PathBuf)> {
    create_new(dir, prefix, |path| {
        let mut options = File::options();
        options.write(true).create_new(true).mode(0o600).open(path)
    })
}

/// A directory for this user alone, which goes when this is dropped.
pub struct TempDir(PathBuf);

impl TempDir {
    /// Makes one in the system's directory for such.
    pub fn new(prefix: &str) -> io::Result<Self> {
        Self::new_in(&env::temp_dir(), prefix)
    }

    pub fn new_in(dir: &Path, prefix: &str) -> io::Result<Self> {
        let create = |path: &Path| fs::DirBuilder::new().mode(0o700).create(path);
        let ((), path) = create_new(dir, prefix, create)?;
        Ok(TempDir(path))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // What is left in the system's directory does no harm.
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temporary_names_are_new() {
        let dir = TempDir::new("go65-test-").unwrap();
        let (_, a) = create_temp(dir.path(), "x-").unwrap();
        let (_, b) = create_temp(dir.path(), "x-").unwrap();
        assert_ne!(a, b);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
        assert!(create_temp(&dir.path().join("none"), "x-").is_err());
        let path = dir.path().to_owned();
        drop(dir);
        assert!(!path.exists());
    }

    #[test]
    fn clean_is_go_s() {
        for (path, want) in [
            ("", "."),
            ("/", "/"),
            ("/..", "/"),
            ("/../a//b/./c/..", "/a/b"),
            ("a/../..", ".."),
            ("../../a/", "../../a"),
            ("a/..", "."),
        ] {
            assert_eq!(clean(Path::new(path)), Path::new(want), "{path}");
        }
    }

    #[test]
    fn join_and_absolute() {
        let join = |a, b| join(Path::new(a), Path::new(b));
        assert_eq!(join("/root", "/lib/../v"), Path::new("/root/v"));
        assert_eq!(join("", "a/b"), Path::new("a/b"));
        assert_eq!(absolute(Path::new("/a/../b")).unwrap(), Path::new("/b"));
        let here = env::current_dir().unwrap();
        assert_eq!(absolute(Path::new("x/.")).unwrap(), here.join("x"));
    }

    #[test]
    fn errors_read_as_go_s() {
        let err = read(Path::new("/no/such.asm")).unwrap_err();
        assert_eq!(err, "open /no/such.asm: no such file or directory");
        assert_eq!(read(Path::new("/")).unwrap_err(), "read /: is a directory");
    }
}
