//! Keeps a source and what it includes inside the mounted root (ADR 0083).

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use crate::{Error, Toolchain};

/// Reports whether a line is one that cc65 prints as it works.
fn is_progress(line: &[u8]) -> bool {
    let Ok(line) = str::from_utf8(line) else {
        return false;
    };
    let number = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    if let Some((errors, warnings)) = line.split_once(" errors, ") {
        return number(errors) && warnings.strip_suffix(" warnings").is_some_and(number);
    }
    let Some(what) = line.strip_prefix("Running optimizer for ") else {
        return false;
    };
    let function = what
        .strip_prefix("function '")
        .and_then(|name| name.strip_suffix('\''));
    what == "global code segment"
        || function.is_some_and(|name| !name.is_empty() && name.bytes().all(word))
}

/// Splits what `cc65 -v` printed into the files it opened for `#include`, as it
/// named them, and whether every line is one that cc65 prints. An include name
/// that holds a newline leaves another line, so it cannot hide part of itself
/// from the check. `asm` is cc65's output file.
pub(crate) fn report<'a>(stdout: &'a [u8], asm: &Path) -> (Vec<&'a Path>, bool) {
    let asm = asm.as_os_str().as_bytes();
    let about_output = [
        "Opened output file '",
        "Wrote output to '",
        "Closed output file '",
    ]
    .map(|start| [start.as_bytes(), asm, b"'"].concat());
    let mut opened = Vec::new();
    let mut complete = true;
    for line in stdout.split(|&b| b == b'\n') {
        let name = line.strip_prefix(b"Opened include file '");
        if let Some(name) = name.and_then(|name| name.strip_suffix(b"'")) {
            opened.push(Path::new(OsStr::from_bytes(name)));
        } else if !line.is_empty() && !about_output.iter().any(|known| known == line) {
            complete &= is_progress(line);
        }
    }
    (opened, complete)
}

impl Toolchain {
    /// Reports whether a host file, after symlinks, lies in the root or among
    /// the toolchain's headers. Without a root every file does. The path must
    /// not be cleaned first: `..` after a symlink means what it means to the
    /// host.
    pub(crate) fn allowed(&self, path: &Path) -> bool {
        let Some(root) = &self.root else {
            return true;
        };
        let Ok(real) = path.canonicalize() else {
            return false;
        };
        let headers = [self.target("include"), self.dir.join("share/cc65/include")];
        let mut dirs = headers.iter().chain([root]);
        dirs.any(|dir| dir.canonicalize().is_ok_and(|dir| real.starts_with(dir)))
    }

    /// The path of every file that cc65 opened, with relative names from `dir`.
    /// It fails on the first one that is not allowed, before anything cc65 read
    /// after it can be reported.
    pub(crate) fn includes(&self, opened: &[&Path], dir: &Path) -> Result<Vec<PathBuf>, Error> {
        let include = |name: &&Path| {
            let path = dir.join(name); // it does not clean ".."
            if self.allowed(&path) {
                Ok(path)
            } else {
                let name = name.to_string_lossy();
                Err(Error::OutsideRoot(format!("#include {name:?}")))
            }
        };
        opened.iter().map(include).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_that_cc65_does_not_print_is_noticed() {
        let asm = Path::new("/t/prog.s");
        let good = b"Opened include file 'a.h'\n0 errors, 12 warnings\nRunning optimizer for function 'f_1'\nRunning optimizer for global code segment\nOpened output file '/t/prog.s'\nWrote output to '/t/prog.s'\nClosed output file '/t/prog.s'\n";
        assert_eq!(report(good, asm), (vec![Path::new("a.h")], true));
        for bad in [
            &b"Opened include file 'x'\n/../../out.h'\n"[..],
            b"x errors, 1 warnings\n",
            b"1 errors, warnings\n",
            b"Running optimizer for function ''\n",
            b"Running optimizer for function 'a b'\n",
            b"Opened output file '/t/other.s'\n",
            b"\xff\n",
        ] {
            assert!(!report(bad, asm).1, "{:?}", String::from_utf8_lossy(bad));
        }
    }
}
