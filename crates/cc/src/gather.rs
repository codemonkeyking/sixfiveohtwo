//! What a build reads: the tools, the library, the source and its includes.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use six_assemble::hostfile::{absolute, clean, join};

use crate::{TOOLS, shown};

const LIBRARY: &str = "lib/mcc";

/// The files of a build by their names below the root.
pub struct Files {
    pub source: PathBuf,
    pub bodies: BTreeMap<PathBuf, Vec<u8>>,
}

/// The names in `#include "..."` lines, and in the `.include` lines of assembly. Those that a condition leaves out
/// count too.
fn includes(body: &[u8]) -> Vec<&Path> {
    let name = |line: &'_ [u8]| -> Option<(usize, usize)> {
        let hash = line.iter().position(|b| !b.is_ascii_whitespace())?;
        let code = &line[hash..];
        // The assembly of a program includes with a dot.
        let rest = code.strip_prefix(b"#").or(code.strip_prefix(b"."))?;
        let rest = rest.trim_ascii_start().strip_prefix(b"include")?;
        let rest = rest.trim_ascii_start();
        let rest = rest.strip_prefix(b"\"")?;
        let end = rest.iter().position(|&b| b == b'"')?;
        Some((line.len() - rest.len(), end))
    };
    let lines = body.split(|&b| b == b'\n');
    lines
        .filter_map(|line| {
            let (at, len) = name(line)?;
            Some(Path::new(OsStr::from_bytes(&line[at..at + len])))
        })
        .collect()
}

/// Reads a file of the root, which must be in it after symlinks too.
fn read(root: &Path, name: &Path) -> Result<Option<Vec<u8>>, String> {
    let path = root.join(name);
    let Ok(real) = path.canonicalize() else {
        return Ok(None); // cpp says that it is missing
    };
    if !root.canonicalize().is_ok_and(|root| real.starts_with(root)) {
        return Err(format!("{} is outside the mounted root", shown(name)));
    }
    let body = fs::read(&real).map_err(|err| format!("{}: {err}", shown(name)))?;
    Ok(Some(body))
}

pub fn gather(root: &Path, source: &Path) -> Result<Files, String> {
    let root = &absolute(root).map_err(|err| format!("{}: {err}", root.display()))?;
    let source = absolute(source).map_err(|err| format!("{}: {err}", source.display()))?;
    let outside = |_| format!("{} is outside the mounted root", source.display());
    let source = source.strip_prefix(root).map_err(outside)?.to_owned();
    if !root.join(&source).is_file() {
        return Err(format!("{}: no such file or directory", shown(&source)));
    }
    let mut bodies = BTreeMap::new();
    for tool in TOOLS {
        let name = Path::new("bin").join(tool);
        let body = read(root, &name)?;
        let body = body.ok_or_else(|| format!("no C compiler: /bin/{tool} is missing"))?;
        bodies.insert(name, body);
    }
    for file in fs::read_dir(root.join(LIBRARY)).into_iter().flatten() {
        let name = Path::new(LIBRARY).join(file.map_err(|err| err.to_string())?.file_name());
        if root.join(&name).is_file()
            && let Some(body) = read(root, &name)?
        {
            bodies.insert(name, body);
        }
    }
    let mut left = vec![source.clone()];
    while let Some(name) = left.pop() {
        if bodies.contains_key(&name) || !root.join(&name).is_file() {
            continue;
        }
        let Some(body) = read(root, &name)? else {
            continue;
        };
        let dir = name.parent().unwrap_or(Path::new(""));
        for include in includes(&body) {
            // As a path from the root, which `..` does not leave.
            let from = if include.is_absolute() {
                Path::new("/")
            } else {
                &join(Path::new("/"), dir)
            };
            let path = clean(&join(from, include));
            left.push(path.strip_prefix("/").unwrap_or(&path).to_owned());
        }
        bodies.insert(name, body);
    }
    Ok(Files { source, bodies })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_includes_are_found() {
        let source = b"#include <stdio.h>\n  #  include \"a.h\" /* x */\n#include \"../b c.h\"\n\
            // #include \"no.h\"\nx = \"#include\";\n#include \"open\n#include\"d.h\"";
        let want = ["a.h", "../b c.h", "d.h"].map(Path::new);
        assert_eq!(includes(source), want);
    }
}
