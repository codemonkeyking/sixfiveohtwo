//! Compiles C source into go65 load images with a cc65 toolchain on the host
//! (ADR 0071). The toolchain directory holds cc65's bin/ and share/cc65/, plus
//! go65/ with the go65 target's go65.lib, go65.cfg, and include/go65.h and
//! go65sys.h that `make clib` installs. It is the Rust version of the Go
//! package `internal/cc` (ADR 0138).

mod cache;
mod confine;

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::{fmt, fs, io};

use go65_assemble::hostfile::{TempDir, describe};

/// Why a program could not be compiled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The directory has no cc65 or no go65 target.
    NotFound(PathBuf),
    /// The source or an include, as the text calls it, is not in the root.
    OutsideRoot(String),
    /// What a tool or the system said.
    Failed(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NotFound(dir) => write!(f, "cc65 not found: {}", dir.display()),
            Error::OutsideRoot(what) => write!(f, "{what} is outside the mounted root"),
            Error::Failed(text) => f.write_str(text),
        }
    }
}

impl std::error::Error for Error {}

/// An error of the system.
fn failed(operation: &str, path: &Path) -> impl FnOnce(io::Error) -> Error {
    move |err| Error::Failed(describe(operation, path, &err))
}

/// A cc65 install with the go65 target.
#[derive(Clone, Debug)]
pub struct Toolchain {
    pub dir: PathBuf,
    /// When set, the only directory besides the toolchain's headers that the
    /// source and its include files may come from.
    pub root: Option<PathBuf>,
}

/// What a tool printed, and how it ended.
struct Run {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    status: ExitStatus,
}

impl Toolchain {
    fn bin(&self, name: &str) -> PathBuf {
        self.dir.join("bin").join(name)
    }

    fn target(&self, name: &str) -> PathBuf {
        self.dir.join("go65").join(name)
    }

    /// Reports whether cc65 and the go65 target are there.
    pub fn check(&self) -> Result<(), Error> {
        let tools = ["cc65", "ca65", "ld65"].map(|name| self.bin(name));
        let target = ["go65.lib", "go65.cfg"].map(|name| self.target(name));
        if tools.iter().chain(&target).all(|path| path.exists()) {
            return Ok(());
        }
        Err(Error::NotFound(self.dir.clone()))
    }

    /// Compiles a C file for the go65 target and returns the load image: two
    /// bytes of load address, then the program. Build files go to a temporary
    /// directory, never beside the source. `#include "..."` resolves from the
    /// source's directory. A compile or link error is the first error line the
    /// tools printed. For a source or an include outside the root nothing else
    /// of the build is told.
    pub fn compile(&self, source: &Path) -> Result<Vec<u8>, Error> {
        Ok(self.build(source)?.0)
    }

    /// `compile`, which also gives the files the build read: the source and
    /// every include file.
    fn build(&self, source: &Path) -> Result<(Vec<u8>, Vec<PathBuf>), Error> {
        self.check()?;
        if !self.allowed(source) {
            return Err(Error::OutsideRoot("source".into()));
        }
        let temp = TempDir::new("go65-cc-").map_err(failed("mkdir", Path::new("go65-cc-")))?;
        let [asm, object, out] =
            ["prog.s", "prog.o", "prog.bin"].map(|name| temp.path().join(name));
        // What comes before the name, with its slash: not a parent, which would
        // drop "." and "..".
        let bytes = source.as_os_str().as_bytes();
        let slash = bytes
            .iter()
            .rposition(|&b| b == b'/')
            .map_or(0, |at| at + 1);
        let (dir, name) = bytes.split_at(slash);
        let dir = Path::new(OsStr::from_bytes(dir));

        // cc65 reads include files itself; -v makes it name each one, also when
        // the compile then fails.
        let mut cc65 = self.command("cc65", dir);
        cc65.args(["-v", "-t", "none", "-O", "-I"]);
        cc65.arg(self.target("include")).arg("-o").arg(&asm);
        let run = run(cc65.arg(OsStr::from_bytes(name)), "cc65")?;
        let (opened, complete) = confine::report(&run.stdout, &asm);
        let includes = self.includes(&opened, dir)?;
        if !complete && self.root.is_some() {
            return Err(Error::OutsideRoot("an #include".into()));
        }
        check(&run, "cc65", &run.stderr)?;

        let mut ca65 = self.command("ca65", dir);
        ca65.args(["-t", "none", "-o"]).arg(&object).arg(&asm);
        let mut ld65 = self.command("ld65", dir);
        ld65.arg("-C").arg(self.target("go65.cfg")).arg("-o");
        ld65.arg(&out).arg(&object).arg(self.target("go65.lib"));
        for (tool, command) in [("ca65", &mut ca65), ("ld65", &mut ld65)] {
            let run = self::run(command, tool)?;
            check(&run, tool, &[&run.stderr[..], &run.stdout].concat())?;
        }
        let image = fs::read(&out).map_err(failed("open", &out))?;
        let read = [source.to_owned()].into_iter().chain(includes);
        Ok((image, read.collect()))
    }

    fn command(&self, tool: &str, dir: &Path) -> Command {
        let mut command = Command::new(self.bin(tool));
        if !dir.as_os_str().is_empty() {
            command.current_dir(dir);
        }
        // CC65_INC would add header directories of the caller's choosing.
        command.env_remove("CC65_INC");
        command.env("CC65_HOME", self.dir.join("share/cc65"));
        command
    }
}

fn run(command: &mut Command, tool: &str) -> Result<Run, Error> {
    let output = command.output();
    let output = output.map_err(|err| {
        let path = Path::new(command.get_program());
        Error::Failed(format!("{tool}: {}", describe("fork/exec", path, &err)))
    })?;
    Ok(Run {
        stdout: output.stdout,
        stderr: output.stderr,
        status: output.status,
    })
}

/// A tool that failed gives its first error line, or how it ended.
fn check(run: &Run, tool: &str, text: &[u8]) -> Result<(), Error> {
    if run.status.success() {
        return Ok(());
    }
    let line = first_error(&String::from_utf8_lossy(text));
    Err(Error::Failed(line.unwrap_or_else(
        || match run.status.code() {
            Some(code) => format!("{tool}: exit status {code}"),
            None => format!("{tool}: signal {}", run.status.signal().unwrap_or(0)),
        },
    )))
}

/// The line that says which memory area overflowed, else the first line that
/// names an error, else the first line that is not empty.
fn first_error(text: &str) -> Option<String> {
    let lines = || text.lines().map(str::trim).filter(|line| !line.is_empty());
    let with = |what: &str| lines().find(|line| line.contains(what));
    let line = with("overflows memory area")
        .or_else(|| with("Error"))
        .or_else(|| lines().next())?;
    Some(line.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_that_says_most_is_the_error() {
        for (text, want) in [
            ("", None),
            ("\n  \n", None),
            ("one\ntwo\n", Some("one")),
            (
                "one\n a.c(1): Error: x \nError: y",
                Some("a.c(1): Error: x"),
            ),
            (
                "Error: x\nMAIN overflows memory area by 1\n",
                Some("MAIN overflows memory area by 1"),
            ),
        ] {
            assert_eq!(first_error(text).as_deref(), want, "{text:?}");
        }
    }

    #[test]
    fn a_silent_failure_tells_the_status() {
        for (script, want) in [
            ("exit 3", "sh: exit status 3"),
            ("kill -9 $$", "sh: signal 9"),
        ] {
            let run = run(Command::new("sh").args(["-c", script]), "sh").unwrap();
            assert_eq!(check(&run, "sh", b"").unwrap_err().to_string(), want);
        }
        let err = run(&mut Command::new("/no/such"), "such").err().unwrap();
        assert_eq!(
            err.to_string(),
            "such: fork/exec /no/such: no such file or directory"
        );
    }
}
