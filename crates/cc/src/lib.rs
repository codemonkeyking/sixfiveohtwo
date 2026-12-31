//! Compiles C sources of a mounted root into load images with the tools in its
//! /bin, which run in a machine of their own (ADR 0159). The shell gets an
//! image, so a C program keeps its pipes and redirects, and nothing is written
//! beside the source.

mod gather;
mod session;

use std::ffi::OsStr;
use std::fs;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use six_assemble::hostfile::{TempDir, create_temp};

use gather::{Files, gather};
pub use session::Session;

/// What a C program is built with. `mcc` starts `mcg65`, its second half.
pub const TOOLS: [&str; 4] = ["cpp", "mcc", "mcg65", "asm"];

/// The commands of a build: `cpp`, `mcc` and `asm`.
const STAGES: usize = 3;

/// A mounted root, whose tools compile.
#[derive(Clone, Debug, Default)]
pub struct Compiler {
    pub root: PathBuf,
    /// The system's include files, which the shell's source may need.
    pub include: Option<PathBuf>,
    /// Where images are kept.
    pub cache: Option<PathBuf>,
}

impl Compiler {
    /// The load image of the C source at a host path in the root. The error is
    /// the first line that the tools print.
    pub fn compile(&self, source: &Path) -> Result<Vec<u8>, String> {
        let files = gather(&self.root, source)?;
        let sum = sum(&files);
        let entry = self.cache.as_ref().map(|dir| (dir, entry(dir, source)));
        if let Some((_, path)) = &entry
            && let Ok(kept) = fs::read(path)
            && let Some(image) = kept.strip_prefix(&sum[..])
        {
            return Ok(image.to_vec());
        }
        let image = self.build(&files)?;
        if let Some((dir, path)) = &entry {
            // Without a cache the next run compiles again.
            let _ = keep(dir, path, &[&sum[..], &image].concat());
        }
        Ok(image)
    }

    /// The assembly that a C source becomes.
    pub fn assembly(&self, source: &Path) -> Result<Vec<u8>, String> {
        self.first_stages(source, b"mcc .six.i")
    }

    /// The same, with the lines of the source in comments (ADR 0190).
    pub fn assembly_with_lines(&self, source: &Path) -> Result<Vec<u8>, String> {
        self.first_stages(source, b"mcc -g .six.i")
    }

    fn first_stages(&self, source: &Path, mcc: &[u8]) -> Result<Vec<u8>, String> {
        let files = gather(&self.root, source)?;
        let made = files.source.with_file_name(".six.asm");
        self.make(&files, mcc, 2, &made)
    }

    fn build(&self, files: &Files) -> Result<Vec<u8>, String> {
        self.make(files, b"mcc .six.i", STAGES, Path::new(".six"))
    }

    /// Runs the first `stages` commands, and gives a file that they made.
    fn make(
        &self,
        files: &Files,
        mcc: &[u8],
        stages: usize,
        made: &Path,
    ) -> Result<Vec<u8>, String> {
        let temp = TempDir::new("six-cc-").map_err(|err| format!("six-cc: {err}"))?;
        for (name, body) in &files.bodies {
            let path = temp.path().join(name);
            let made = path.parent().map_or(Ok(()), fs::create_dir_all);
            let written = made.and_then(|()| fs::write(&path, body));
            written.map_err(|err| format!("{}: {err}", path.display()))?;
        }
        let shell = session::shell(&self.root, self.include.as_deref())?;
        let shell_at = temp.path().join("bin/sh");
        fs::write(&shell_at, shell).map_err(|err| format!("/bin/sh: {err}"))?;
        let mut session = Session::open(temp.path(), None)?;
        let dir = quoted(files.source.parent().unwrap_or(Path::new("")));
        let name = quoted(Path::new(files.source.file_name().unwrap_or_default()));
        // In the source's directory, so that errors name it as its user does.
        session.enter(&[b"cd /", &dir[..]].concat());
        let lines = [
            [b"cpp ", &name[..], b" > .six.i"].concat(),
            mcc.to_vec(),
            b"asm -o /.six .six.asm".to_vec(),
        ];
        for line in lines.into_iter().take(stages) {
            // The tools say nothing unless they fail, but for warnings, which
            // `cc` shows.
            let said = session.enter(&line);
            let mut lines = said.lines().map(str::trim);
            if let Some(error) =
                lines.find(|line| !line.is_empty() && !line.contains(": warning: "))
            {
                return Err(error.to_owned());
            }
        }
        fs::read(temp.path().join(made)).map_err(|err| format!("no program: {err}"))
    }
}

/// A path as a word of the shell.
fn quoted(path: &Path) -> Vec<u8> {
    let bytes = path.as_os_str().as_bytes();
    let plain = |b: &u8| b.is_ascii_alphanumeric() || b"/._-+".contains(b);
    if bytes.iter().all(plain) {
        return bytes.to_vec();
    }
    let parts: Vec<_> = bytes.split(|&b| b == b'\'').collect();
    [b"'", &parts.join(&b"'\"'\"'"[..])[..], b"'"].concat()
}

/// The sum of all that a build reads, so an image is used only for exactly
/// these files.
fn sum(files: &Files) -> [u8; 32] {
    let mut sum = Sha256::new();
    sum.update(files.source.as_os_str().as_bytes());
    for (name, body) in &files.bodies {
        let name = name.as_os_str().as_bytes();
        for part in [name, body] {
            sum.update((part.len() as u64).to_le_bytes());
            sum.update(part);
        }
    }
    sum.finalize().into()
}

/// The file that keeps a source's image, after the sum of what made it.
fn entry(dir: &Path, source: &Path) -> PathBuf {
    let sum = Sha256::digest(source.as_os_str().as_bytes());
    let name: String = sum.iter().map(|b| format!("{b:02x}")).collect();
    dir.join(name + ".img")
}

/// Writes through a rename, so no partial entry is ever read.
fn keep(dir: &Path, path: &Path, body: &[u8]) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let (mut file, temp) = create_temp(dir, "tmp-")?;
    let written = file.write_all(body).and_then(|()| fs::rename(&temp, path));
    if written.is_err() {
        let _ = fs::remove_file(&temp);
    }
    written
}

/// The name of a file as the shell has it.
fn shown(path: &Path) -> String {
    OsStr::to_string_lossy(path.as_os_str()).into_owned()
}

#[cfg(test)]
mod tests {
    use super::quoted;
    use std::path::Path;

    #[test]
    fn names_are_words_of_the_shell() {
        for (name, want) in [
            ("a/b_1-2.c", "a/b_1-2.c"),
            ("a b.c", "'a b.c'"),
            ("$x's.c", "'$x'\"'\"'s.c'"),
        ] {
            assert_eq!(quoted(Path::new(name)), want.as_bytes());
        }
    }
}
