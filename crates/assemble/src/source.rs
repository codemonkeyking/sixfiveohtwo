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

/// Where a line comes from: the index of its file, and its number from 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub file: usize,
    pub line: usize,
    /// The number of the mark that it is behind, from 1, or 0.
    pub mark: usize,
    /// How many notes stand before it.
    pub notes: usize,
}

/// A line without its comment and the white space around it.
pub type Line = (Vec<u8>, Place);

/// Reads a source and what it includes.
#[derive(Default)]
pub struct Reader {
    /// The files so far. The first is the source itself.
    pub files: Vec<PathBuf>,
    /// The lines that are not empty.
    pub lines: Vec<Line>,
    /// What `mcc -g` says about variables and types: the text of each `;@`
    /// comment that is no mark (ADR 0191).
    pub notes: Vec<String>,
    /// The marks so far.
    marks: usize,
    /// Those that are being read.
    stack: Vec<PathBuf>,
}

/// The line and the file of a `;@12 name.c` comment, with which `mcc -g` says
/// what the lines after it were made from (ADR 0190). `;@0` ends that.
fn mark(line: &[u8]) -> Option<(usize, &[u8])> {
    let rest = line.strip_prefix(b";@")?;
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    let (number, name) = rest.split_at(digits);
    let number = str::from_utf8(number).ok()?.parse().ok()?;
    Some((number, scan::trim(name)))
}

/// The text of a `;@` comment that starts with a letter.
fn note(line: &[u8]) -> Option<String> {
    let rest = line.strip_prefix(b";@")?;
    let text = rest.first()?.is_ascii_alphabetic().then_some(rest)?;
    Some(String::from_utf8_lossy(scan::trim(text)).into_owned())
}

impl Reader {
    fn file(&mut self, path: PathBuf) -> usize {
        let known = self.files.iter().position(|file| *file == path);
        known.unwrap_or_else(|| {
            self.files.push(path);
            self.files.len() - 1
        })
    }

    /// Takes the lines of a source, with the lines of included files in place
    /// of those that name them. Marks count in the first one only.
    pub fn read(
        &mut self,
        source: &[u8],
        path: PathBuf,
        dir: Option<&Path>,
        options: &Options,
    ) -> Result<(), Error> {
        let file = self.file(path);
        let mut marked = None;
        for (n, line) in source.split(|&b| b == b'\n').enumerate() {
            if self.stack.is_empty()
                && let Some((line, name)) = mark(line)
            {
                self.marks += 1;
                marked = (line > 0).then(|| {
                    let name = Path::new(OsStr::from_bytes(name));
                    let file = dir.map_or(name.to_owned(), |dir| hostfile::join(dir, name));
                    let file = self.file(file);
                    let mark = self.marks;
                    Place {
                        file,
                        line,
                        mark,
                        ..Place::default()
                    }
                });
                continue;
            }
            if self.stack.is_empty()
                && let Some(note) = note(line)
            {
                self.notes.push(note);
                continue;
            }
            let stripped = strip_comment(line);
            let text = scan::trim(&stripped);
            if let Some(name) = include_path(text) {
                self.include(name, dir, options)?;
            } else if !text.is_empty() {
                let own = Place {
                    file,
                    line: n + 1,
                    ..Place::default()
                };
                let notes = self.notes.len();
                let place = marked.unwrap_or(own);
                self.lines.push((text.to_vec(), Place { notes, ..place }));
            }
        }
        Ok(())
    }

    fn include(&mut self, name: &[u8], dir: Option<&Path>, options: &Options) -> Result<(), Error> {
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
        if self.stack.contains(&file) {
            return Err(fail("include cycle: ", name));
        }
        let body = hostfile::read(&file).map_err(|_| cannot())?;
        let dir = file.parent().map(Path::to_owned);
        self.stack.push(file.clone());
        self.read(&body, file, dir.as_deref(), options)?;
        self.stack.pop();
        Ok(())
    }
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

/// Puts the body of a macro where it is called. Its lines belong to that place.
pub fn expand_macros(lines: Vec<Line>) -> Result<Vec<Line>, Error> {
    let mut macros: HashMap<Vec<u8>, Macro> = HashMap::new();
    let mut out = Vec::with_capacity(lines.len());
    let mut lines = lines.into_iter();
    while let Some((line, place)) = lines.next() {
        if let Some((name, params)) = macro_header(&line) {
            let params = split_args(scan::trim(params));
            let params = params.into_iter().map(<[u8]>::to_vec).collect();
            let mut body = Vec::new();
            loop {
                match lines.next() {
                    Some((line, _)) if is_macro_end(&line) => break,
                    Some((line, _)) => body.push(line),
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
            out.push((line, place));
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
        out.extend(body.map(|line| (called.substitute(line, &values), place)));
    }
    Ok(out)
}
