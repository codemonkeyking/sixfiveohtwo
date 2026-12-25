//! From source text to plain lines: comments, includes and macros.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use crate::{Error, Options, fail, hostfile, scan};

/// Removes a ; comment and folds each character literal 'c' (one printable
/// ASCII character) outside a "string" into its $hex code, so a quoted ;, " ,
/// space or comma cannot disturb the later splitting.
fn strip_comment(line: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(line.len());
    let mut quoted = false;
    let mut rest = line;
    while let [first, after @ ..] = rest {
        rest = after;
        match (first, after) {
            (b'"', _) => quoted = !quoted,
            (b';', _) if !quoted => break,
            (b'\'', [c @ 0x20..=0x7e, b'\'', after @ ..]) if !quoted => {
                out.extend(format!("${c:02X}").bytes());
                rest = after;
                continue;
            }
            _ => {}
        }
        out.push(*first);
    }
    out
}

/// The path in an include line.
fn include_path(line: &[u8]) -> Option<&[u8]> {
    let rest = scan::skip(scan::prefix(scan::skip(line), ".include")?.trim_ascii_end());
    // At least one space stands between the word and the quote.
    let quoted = rest.strip_prefix(b"\"")?.strip_suffix(b"\"")?;
    let spaced = scan::prefix(scan::skip(line), ".include")?;
    let usable = spaced.first()?.is_ascii_whitespace() && !quoted.is_empty();
    (usable && !quoted.contains(&b'"')).then_some(quoted)
}

/// Puts the text of included files in place of their lines. `stack` holds the
/// files that are being read.
pub fn expand_includes(
    source: &[u8],
    dir: Option<&Path>,
    options: &Options,
    stack: &mut Vec<PathBuf>,
) -> Result<Vec<u8>, Error> {
    let mut out = Vec::with_capacity(source.len());
    for line in source.split(|&b| b == b'\n') {
        let stripped = strip_comment(line);
        let Some(name) = include_path(scan::trim(&stripped)) else {
            out.extend(line);
            out.push(b'\n');
            continue;
        };
        let path = Path::new(OsStr::from_bytes(name));
        let resolved = match (options.root, dir) {
            // Cleaned first, "/.." stays at "/" and so inside the root.
            (Some(root), _) if path.is_absolute() => hostfile::join(root, &hostfile::clean(path)),
            _ if path.is_absolute() => path.to_owned(),
            (_, Some(dir)) => hostfile::join(dir, path),
            (_, None) => return Err(fail("include requires a file path: ", name)),
        };
        let cannot = || fail("cannot include: ", name);
        let file = hostfile::absolute(&resolved).map_err(|_| cannot())?;
        if options.allow.is_some_and(|allow| !allow(&file)) {
            return Err(fail("include outside the allowed directories: ", name));
        }
        if stack.contains(&file) {
            return Err(fail("include cycle: ", name));
        }
        let body = hostfile::read(&file).map_err(|_| cannot())?;
        let dir = file.parent().map(Path::to_owned);
        stack.push(file);
        let inner = expand_includes(&body, dir.as_deref(), options, stack)?;
        stack.pop();
        out.extend(inner); // it ends with a line end
    }
    Ok(out)
}

/// The lines without comments, white space around them, and empty lines.
pub fn normalize(source: &[u8]) -> Vec<Vec<u8>> {
    source
        .split(|&b| b == b'\n')
        .map(|line| scan::trim(&strip_comment(line)).to_vec())
        .filter(|line| !line.is_empty())
        .collect()
}

/// The parts of a list with commas, without white space around them.
pub fn split_args(text: &[u8]) -> Vec<&[u8]> {
    if text.is_empty() {
        return Vec::new();
    }
    text.split(|&b| b == b',').map(scan::trim).collect()
}

struct Macro {
    params: Vec<Vec<u8>>,
    body: Vec<Vec<u8>>,
}

impl Macro {
    /// A body line with whole words that are parameters replaced.
    fn substitute(&self, line: &[u8], values: &[&[u8]]) -> Vec<u8> {
        let mut out = Vec::with_capacity(line.len());
        for run in line.chunk_by(|&a, &b| scan::is_word(a) == scan::is_word(b)) {
            let at = self.params.iter().position(|param| param == run);
            out.extend(at.map_or(run, |at| values[at]));
        }
        out
    }
}

/// The name and parameters of a `.macro` line.
fn macro_header(line: &[u8]) -> Option<(&[u8], &[u8])> {
    scan::word(scan::spaced(scan::prefix(line, ".macro")?)?)
}

fn is_macro_end(line: &[u8]) -> bool {
    let rest = scan::prefix(scan::skip(line), ".endmacro");
    rest.is_some_and(|rest| !rest.first().is_some_and(|&b| scan::is_word(b)))
}

pub fn expand_macros(lines: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>, Error> {
    let mut macros: HashMap<Vec<u8>, Macro> = HashMap::new();
    let mut out = Vec::with_capacity(lines.len());
    let mut lines = lines.into_iter();
    while let Some(line) = lines.next() {
        if let Some((name, params)) = macro_header(&line) {
            let params = split_args(scan::trim(params));
            let params = params.into_iter().map(<[u8]>::to_vec).collect();
            let mut body = Vec::new();
            loop {
                match lines.next() {
                    Some(line) if is_macro_end(&line) => break,
                    Some(line) => body.push(line),
                    None => return Err(Error("missing .endmacro".into())),
                }
            }
            macros.insert(name.to_vec(), Macro { params, body });
            continue;
        }
        let call = scan::word(&line).and_then(|(name, rest)| {
            let called = macros.get(name)?;
            Some((name, called, scan::argument(rest)?))
        });
        let Some((name, called, args)) = call else {
            out.push(line);
            continue;
        };
        let values = split_args(args);
        if values.len() < called.params.len() {
            return Err(Error(format!(
                "macro {} needs {} arguments, got {}",
                String::from_utf8_lossy(name),
                called.params.len(),
                values.len()
            )));
        }
        let body = called.body.iter();
        out.extend(body.map(|line| called.substitute(line, &values)));
    }
    Ok(out)
}
