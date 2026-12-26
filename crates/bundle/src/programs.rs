//! The root of the app, with its programs built inside the machine.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::sync::Mutex;
use std::{fs, thread};

use six_assemble::hostfile::TempDir;
use six_cc::Toolchain;
use six_computer::Computer;
use six_monitor::{Host, Options, SHELL};
use six_osfs::{COMMANDS, Fs};

use crate::{read, write};

/// What `run` needs to build a program, and make. cc65 builds them, as `cc`
/// cannot build itself.
const TOOLS: [&str; 6] = ["run", "cc", "asm", "cpp", "mcc", "make"];

/// What the host would assemble each time it runs: the shell, its commands and
/// the startup screen. As images they do not need the include directory beside
/// the root.
fn hosted() -> impl Iterator<Item = &'static str> {
    ["sh", "splash"].into_iter().chain(COMMANDS)
}

/// The programs of /bin that are there as `name`, not as `name.img`.
fn ready() -> impl Iterator<Item = &'static str> {
    TOOLS.into_iter().chain(hosted())
}

/// Where the root has programs. What is below other directories is a part of
/// one.
const PLACES: [&str; 3] = ["", "bin/", "mcc/"];

/// The files of a directory of the repository that git knows, from there.
pub fn tracked(repository: &Path, dir: &str) -> Result<Vec<String>, String> {
    let mut git = Command::new("git");
    git.arg("-C")
        .arg(repository.join(dir))
        .args(["ls-files", "-z"]);
    let out = git.output().map_err(|err| format!("git: {err}"))?;
    if !out.status.success() {
        return Err(format!("git: {}", String::from_utf8_lossy(&out.stderr)));
    }
    let names = String::from_utf8(out.stdout).map_err(|err| format!("git: {err}"))?;
    let names = names.split('\0').filter(|name| !name.is_empty());
    Ok(names.map(str::to_owned).collect())
}

/// What the app gets, below a directory of its own: `root`, `include` beside
/// it, and `files.txt`, the list of the root.
pub struct Contents<'a> {
    /// The examples and their names.
    pub examples: (&'a Path, &'a [String]),
    pub include: (&'a Path, &'a [String]),
    /// The directory of cc65.
    pub cc65: &'a Path,
    pub out: &'a Path,
}

/// A program of the root: its source, and the name without the ending.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Program {
    source: String,
    name: String,
}

impl Program {
    fn of(source: &str) -> Option<Self> {
        let name = source.strip_suffix(".c").or(source.strip_suffix(".asm"))?;
        let at = name.rfind('/').map_or(0, |at| at + 1);
        let (dir, base) = name.split_at(at);
        let ready = dir == "bin/" && ready().any(|tool| tool == base);
        (PLACES.contains(&dir) && !ready).then(|| Program {
            source: source.into(),
            name: name.into(),
        })
    }

    /// The files that `run` looks at before it builds anything (ADR 0100).
    fn built(&self) -> Vec<String> {
        let at = self.name.rfind('/').map_or(0, |at| at + 1);
        let (dir, base) = self.name.split_at(at);
        let mut files = vec![format!("{}.img", self.name)];
        if self.source.ends_with(".c") {
            files.extend([".i", ".asm"].map(|end| format!("{dir}.{base}{end}")));
        }
        files
    }
}

fn copy(from: &Path, to: &Path, names: &[String]) -> Result<(), String> {
    let copy = |name: &String| write(&to.join(name), read(&from.join(name))?);
    names.iter().try_for_each(copy)
}

/// Types a line at the shell of a root, and gives what it prints.
fn enter(root: &Path, include: &Path, line: &str) -> Result<String, String> {
    let mut fs = Fs::open(root)?;
    fs.include_dir = Some(include.to_owned());
    let out = Rc::<RefCell<Vec<u8>>>::default();
    let options = Options {
        fs: Some(fs),
        start: Some(SHELL),
        ..Options::default()
    };
    let computer = Computer::new().map_err(|err| err.to_string())?;
    let mut host = Host::new(computer, out.clone(), options);
    host.keys(b"");
    host.type_line(line);
    let out = out.borrow();
    Ok(String::from_utf8_lossy(&out).into_owned())
}

/// Does the work for each item, several at once, and gives the first error.
fn at_once<T: Sync>(
    items: &[T],
    work: impl Fn(&T) -> Result<(), String> + Sync,
) -> Result<(), String> {
    let next = Mutex::new(items.iter());
    let take = || next.lock().ok()?.next();
    let worker = || {
        while let Some(item) = take() {
            work(item)?;
        }
        Ok(())
    };
    let count = thread::available_parallelism().map_or(1, usize::from);
    thread::scope(|scope| {
        let workers: Vec<_> = (0..count.min(items.len()))
            .map(|_| scope.spawn(worker))
            .collect();
        let ended = workers.into_iter().map(|worker| worker.join());
        // All are waited for before one error is given.
        let ended: Vec<_> = ended.collect();
        let failed = |_| Err("a build has panicked".to_owned());
        ended
            .into_iter()
            .try_for_each(|end| end.unwrap_or_else(failed))
    })
}

impl Contents<'_> {
    fn root(&self) -> PathBuf {
        self.out.join("root")
    }

    fn include_dir(&self) -> PathBuf {
        self.out.join("include")
    }

    pub fn prepare(&self) -> Result<(), String> {
        let (from, names) = self.examples;
        copy(from, &self.root(), names)?;
        copy(self.include.0, &self.include_dir(), self.include.1)?;
        at_once(&TOOLS, |tool| self.compile(tool))?;
        for name in hosted() {
            let line = format!("asm -o bin/{name} bin/{name}.asm");
            let out = enter(&self.root(), &self.include_dir(), &line)?;
            if !self.root().join("bin").join(name).is_file() {
                return Err(format!("bin/{name}.asm: {out}"));
            }
        }
        let programs: Vec<_> = names.iter().filter_map(|name| Program::of(name)).collect();
        at_once(&programs, |program| self.build(program))?;
        self.list()
    }

    fn compile(&self, tool: &str) -> Result<(), String> {
        let toolchain = Toolchain {
            dir: self.cc65.to_owned(),
            root: None,
        };
        let source = self.root().join(format!("bin/{tool}.c"));
        let image = toolchain.compile(&source);
        let image = image.map_err(|err| format!("bin/{tool}.c: {err}"))?;
        write(&self.root().join("bin").join(tool), image)
    }

    /// Builds a program as `run` would, in a copy of the root, as the tools
    /// may use the same names for what they keep in between.
    fn build(&self, program: &Program) -> Result<(), String> {
        let temp = TempDir::new("six-bundle-").map_err(|err| err.to_string())?;
        let (from, names) = self.examples;
        copy(from, temp.path(), names)?;
        let ready: Vec<_> = ready().map(|name| format!("bin/{name}")).collect();
        copy(&self.root(), temp.path(), &ready)?;
        let line = format!("cc -u -o {}.img {}", program.name, program.source);
        let out = enter(temp.path(), &self.include_dir(), &line)?;
        for name in program.built() {
            let body = fs::read(temp.path().join(&name));
            let body = body.map_err(|_| format!("{}: {out}", program.source))?;
            write(&self.root().join(name), body)?;
        }
        Ok(())
    }

    /// Writes the list that the app installs from.
    fn list(&self) -> Result<(), String> {
        let (_, names) = self.examples;
        let ready = ready().map(|name| format!("bin/{name}"));
        let built = names.iter().filter_map(|name| Program::of(name));
        let built = built.flat_map(|program| program.built());
        let mut names: Vec<_> = names.iter().cloned().chain(ready).chain(built).collect();
        names.sort();
        let mut list = String::new();
        for name in names {
            let sum = six::digest(&read(&self.root().join(&name))?);
            list += &format!("{sum} {name}\n");
        }
        write(&self.out.join("files.txt"), list)
    }
}
