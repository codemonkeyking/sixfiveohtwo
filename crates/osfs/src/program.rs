//! Finds programs, and builds the ones that are sources.

use std::path::{Path, PathBuf};

use six_assemble::{Listing, Names, Options, Segment, assemble_overlays, hostfile};
use six_computer::bank::{first_firmware, first_firmware_change};
use six_cpu::Cpu;
use six_text::Bank;

use crate::image::{IMAGE_STAGE, build_image};
use crate::{Errno, Fs, base, clean, join, parent, rel};

/// The first address a loaded program may write. Below it are the zero page,
/// the stack, and the OS buffers (ADR 0067); the shell refuses a load that would
/// change them.
pub const PROGRAM_BASE: u16 = 0x0a00;

/// The region the resident shell /bin/sh owns starts here (ADR 0110). Only the
/// boot load of /bin/sh or /bin/sh.asm may write it.
pub const SHELL_BASE: u16 = 0xbb00;
/// And ends below here.
pub const SHELL_END: u16 = 0xc800;

/// Reports whether `abs` names the shell, which may write its region.
pub fn is_shell(abs: &[u8]) -> bool {
    abs == b"/bin/sh" || abs == b"/bin/sh.asm"
}

/// The startup screen, which the host builds even in native mode so that a boot
/// does not wait for the tools (ADR 0129).
const STARTUP: [&[u8]; 2] = [b"/bin/splash", b"/bin/splash.asm"];

/// The commands of the shell that are programs of /bin (ADR 0151). The host
/// builds these too: a source that `run` builds loses its pipe or redirect.
pub const COMMANDS: [&str; 11] = [
    "ls", "cat", "more", "rm", "mv", "mkdir", "clear", "cp", "head", "wc", "grep",
];

/// Reports whether `abs` is the source of a program that the host builds in
/// native mode too.
fn is_for_host(abs: &[u8]) -> bool {
    let name = abs.strip_prefix(b"/bin/");
    let name = name.and_then(|name| name.strip_suffix(b".asm"));
    let command = |name: &[u8]| COMMANDS.iter().any(|command| command.as_bytes() == name);
    STARTUP.contains(&abs) || name.is_some_and(command)
}

/// What the shell does to run a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Program {
    /// Load the image at this path. It is `IMAGE_STAGE` for a source that the
    /// host built.
    Image(Vec<u8>),
    /// Build the source at this path with the tools in /bin.
    Build(Vec<u8>),
}

/// A program that a debugger can follow.
pub struct Traced {
    /// Its source in the root, and on the host.
    pub path: Vec<u8>,
    pub file: PathBuf,
    pub image: Vec<u8>,
    /// Where it starts.
    pub origin: u16,
    pub listing: Listing,
    pub root: PathBuf,
    /// The directory of the C library, whose lines are not the user's.
    pub library: PathBuf,
}

impl Refusal {
    /// The reason, for a program with this name.
    pub fn describe(&self, name: &str) -> String {
        match self.text.as_str() {
            "" if self.errno == Errno::ENOENT => format!("{name}: no such file"),
            "" => format!("{name}: error {}", u8::from(self.errno)),
            text => text.to_owned(),
        }
    }
}

/// Why there is no program. The text is empty when the number says it all: the
/// shell has the texts of the numbers (ADR 0154).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub errno: Errno,
    pub text: String,
}

fn refuse(text: impl Into<String>) -> Refusal {
    Refusal {
        errno: Errno::ENOEXEC,
        text: text.into(),
    }
}

impl From<Errno> for Refusal {
    fn from(errno: Errno) -> Self {
        Refusal {
            errno,
            text: String::new(),
        }
    }
}

/// The name's part from its last dot on.
fn extension(abs: &[u8]) -> &[u8] {
    let name = base(abs);
    let dot = name.iter().rposition(|&b| b == b'.');
    dot.map_or(b"", |dot| &name[dot..])
}

/// The files in a list that `cpp` or `asm` left beside a build (ADR 0170), with
/// names that start at the directory of the source. A list without its last line
/// comes from a build that stopped, and names a file that does not exist.
fn included_files(list: &[u8], dir: &[u8]) -> Vec<Vec<u8>> {
    let list = list.strip_suffix(b".\n").unwrap_or(b"?\n");
    let names = list.split(|&b| b == b'\n').filter(|name| !name.is_empty());
    let resolve = |name: &[u8]| match name {
        [b'/', ..] => clean(name),
        _ => join(dir, name),
    };
    names.map(resolve).collect()
}

/// The first address that the assembler changed and may not.
fn forbidden(before: &Bank, after: &Bank, shell: bool) -> Option<String> {
    if let Some(addr) = first_firmware_change(before, after) {
        return Some(format!("writes firmware at ${addr:04X}"));
    }
    let changed = |addrs: std::ops::Range<u16>| {
        addrs.into_iter().find(|&addr| {
            let at = usize::from(addr);
            before[at] != after[at]
        })
    };
    if let Some(addr) = changed(0..PROGRAM_BASE) {
        return Some(format!("writes OS memory at ${addr:04X}"));
    }
    let addr = changed(SHELL_BASE..SHELL_END).filter(|_| !shell)?;
    Some(format!("writes shell memory at ${addr:04X}"))
}

impl Fs {
    fn is_file(&self, abs: &[u8]) -> bool {
        self.metadata(abs).is_ok_and(|info| info.is_file())
    }

    /// Reports whether the root has the startup screen, as an image or as its
    /// source.
    pub fn has_startup_screen(&self) -> bool {
        STARTUP.iter().any(|path| self.is_file(path))
    }

    /// Finds the program a command names. A name without "/" is looked up in
    /// /bin: the binary /bin/name (or source when the name ends in .asm or
    /// .c), else /bin/name.asm, else /bin/name.c. A name with "/" is a path
    /// from the current directory. A source is assembled or compiled, over
    /// `memory` as it is, and staged as `IMAGE_STAGE`; one that would write
    /// memory it may not is refused.
    pub fn exec(&mut self, memory: &Bank, name: &[u8]) -> Result<Program, Refusal> {
        if self.native_build
            && let Some(source) = self.native_source(name)
        {
            return Ok(match self.fresh_image(&source) {
                Some(image) => Program::Image(image),
                None => Program::Build(source),
            });
        }
        if name.contains(&b'/') {
            return self.load(memory, name);
        }
        match self.find_command(name) {
            Some(abs) => self.stage(memory, abs),
            None => Err(Refusal {
                errno: Errno::ENOENT,
                text: String::new(),
            }),
        }
    }

    /// Finds the program at a path, without looking in /bin.
    pub fn load(&mut self, memory: &Bank, path: &[u8]) -> Result<Program, Refusal> {
        if path.is_empty() {
            return Err(Errno::ENOENT.into());
        }
        let abs = self.resolve(path);
        if self.metadata(&abs)?.is_dir() {
            return Err(Errno::EISDIR.into());
        }
        self.stage(memory, abs)
    }

    /// The bytes of a program's image, which a source is built into first.
    pub fn image(&mut self, memory: &Bank, path: &[u8]) -> Result<Vec<u8>, Refusal> {
        match self.load(memory, path)? {
            Program::Image(abs) if abs != IMAGE_STAGE.as_bytes() => {
                let body = self.root.read(rel(&abs));
                Ok(body.map_err(Errno::from)?)
            }
            _ => Ok(std::mem::take(&mut self.staged)),
        }
    }

    fn find_command(&self, name: &[u8]) -> Option<Vec<u8>> {
        let paths = ["", ".asm", ".c"].map(|end| [b"/bin/", name, end.as_bytes()].concat());
        paths.into_iter().find(|path| self.is_file(path))
    }

    /// The source a name resolves to, when the tools that build it are in /bin.
    fn native_source(&self, name: &[u8]) -> Option<Vec<u8>> {
        let abs = if name.contains(&b'/') {
            Some(self.resolve(name)).filter(|abs| self.is_file(abs))
        } else {
            self.find_command(name)
        }?;
        let tools: &[&str] = match extension(&abs) {
            b".asm" => &["run", "cc", "asm"],
            b".c" => &["run", "cc", "asm", "cpp", "mcc", "mcg65"],
            _ => return None,
        };
        let installed = |tool: &&str| self.loadable(&[b"/bin/", tool.as_bytes()].concat());
        let native = !is_for_host(&abs) && tools.iter().all(installed);
        native.then_some(abs)
    }

    /// The image that `run` built from a source, unless the source or a file
    /// that it includes is newer. It runs as any image does.
    fn fresh_image(&self, source: &[u8]) -> Option<Vec<u8>> {
        let name = &source[..source.len() - extension(source).len()];
        let image = [name, b".img"].concat();
        let time = |abs: &[u8]| Some(self.info(abs).ok()?.mtime);
        let built = time(&image)?;
        let not_newer = |abs: &[u8]| time(abs).is_some_and(|time| time <= built);
        let dir = parent(source);
        let list = [b".", base(name), b".d"].concat();
        // An image from before the lists has none.
        let included = self.root.read(rel(&join(dir, &list))).ok();
        let fresh = not_newer(source)
            && included
                .is_none_or(|list| included_files(&list, dir).iter().all(|abs| not_newer(abs)))
            && self.loadable(&image);
        fresh.then_some(image)
    }

    /// Reports whether a file is an image that the loader would accept: an
    /// address and at least one byte, none below `PROGRAM_BASE` or in firmware.
    /// A tool built too large for memory does not count as installed. The
    /// segments of an extended image are for the loader to check.
    fn loadable(&self, abs: &[u8]) -> bool {
        let body = self.root.read(rel(abs)).unwrap_or_default();
        let (load, main) = match &body[..] {
            [0xff, 0xff, low, high, len_low, len_high, _, _, rest @ ..] => {
                let len = u16::from_le_bytes([*len_low, *len_high]);
                let Some(main) = rest.get(..len.into()) else {
                    return false;
                };
                ([*low, *high], main)
            }
            [low, high, main @ ..] => ([*low, *high], main),
            _ => return false,
        };
        let load = u16::from_le_bytes(load);
        let end = usize::from(load) + main.len();
        let in_shell = load < SHELL_END && end > usize::from(SHELL_BASE);
        !main.is_empty()
            && load >= PROGRAM_BASE
            && !in_shell
            && first_firmware(load, main.len()).is_none()
    }

    /// Builds or names the image of a file for the shell's loader: a source is
    /// built on the host and staged, a binary is named by its path in the root.
    fn stage(&mut self, memory: &Bank, abs: Vec<u8>) -> Result<Program, Refusal> {
        self.staged = match extension(&abs) {
            b".asm" => self.assemble(memory, &abs)?,
            b".c" => {
                let compile = self.compile.as_ref();
                let compile = compile.ok_or_else(|| refuse("no C compiler"))?;
                compile(&hostfile::join(&self.host_dir, rel(&abs))).map_err(refuse)?
            }
            _ => return Ok(Program::Image(abs)),
        };
        Ok(Program::Image(IMAGE_STAGE.into()))
    }

    /// Assembles a source and turns what it wrote into an image. Two runs over
    /// opposite memories tell the written bytes (equal in both) from the rest;
    /// bytes between the first and the last written one that the source did not
    /// write keep what `memory` holds.
    fn assemble(&self, memory: &Bank, abs: &[u8]) -> Result<Vec<u8>, Refusal> {
        let body = self.root.read(rel(abs)).map_err(|err| Refusal {
            text: hostfile::describe("openat", rel(abs), &err),
            errno: err.into(),
        })?;
        Ok(self.assemble_body(memory, abs, &body)?.0)
    }

    /// The same for the assembly of a source, with where the program starts.
    fn assemble_body(
        &self,
        memory: &Bank,
        abs: &[u8],
        body: &[u8],
    ) -> Result<(Vec<u8>, u16), Refusal> {
        let (a, origin, segments) = self.assemble_over(memory, abs, body)?;
        let mut opposite = Box::new(*memory);
        opposite.iter_mut().for_each(|b| *b = !*b);
        let (b, _, _) = self.assemble_over(&opposite, abs, body)?;
        let mut written = (0..a.len()).filter(|&at| a[at] == b[at]);
        let first = written.next().ok_or_else(|| refuse("not an executable"))?;
        let last = written.next_back().unwrap_or(first);
        let main = &a[first..=last];
        let image = build_image(first as u16, main, origin, &segments);
        Ok((image, origin))
    }

    /// Builds the source at a path for a debugger, which needs to know where
    /// each instruction comes from (ADR 0191).
    pub fn build_to_debug(&self, memory: &Bank, path: &[u8]) -> Result<Traced, Refusal> {
        let abs = self.resolve(path);
        let file = hostfile::join(&self.host_dir, rel(&abs));
        let is_c = extension(&abs) == b".c";
        if !self.is_file(&abs) {
            self.metadata(&abs)?;
            return Err(Errno::EISDIR.into());
        }
        let body = match extension(&abs) {
            b".asm" => self.root.read(rel(&abs)).map_err(Errno::from)?,
            b".c" => {
                let assembly = self.assembly.as_ref();
                let assembly = assembly.ok_or_else(|| refuse("no C compiler"))?;
                assembly(&file, true).map_err(refuse)?
            }
            _ => return Err(refuse("not a .c or .asm file")),
        };
        let (image, origin) = self.assemble_body(memory, &abs, &body)?;
        let dir = hostfile::join(&self.host_dir, rel(parent(&abs)));
        let allow = |path: &Path| self.include_allowed(path);
        // The marks in assembly made from C name the source itself.
        let own = if is_c { Path::new("") } else { &file };
        let listing = six_assemble::listing(&body, own, &self.sources(&dir, &allow));
        Ok(Traced {
            path: abs,
            image,
            origin,
            listing: listing.map_err(|err| refuse(err.0))?,
            root: self.host_dir.clone(),
            library: self.host_dir.join("lib/mcc"),
            file,
        })
    }

    /// The path that an absolute host path has in the root, if it is there.
    pub fn path_of(&self, file: &Path) -> Option<Vec<u8>> {
        let root = self.host_dir.canonicalize().ok()?;
        let below = file.canonicalize().ok()?;
        let below = below.strip_prefix(root).ok()?;
        Some([b"/", below.as_os_str().as_encoded_bytes()].concat())
    }

    /// Has the loader read this image as `IMAGE_STAGE`.
    pub fn stage_image(&mut self, image: Vec<u8>) {
        self.staged = image;
    }

    fn sources<'a>(&'a self, dir: &'a Path, allow: &'a dyn Fn(&Path) -> bool) -> Options<'a> {
        Options {
            dir: Some(dir),
            root: Some(&self.host_dir),
            allow: Some(allow),
            ..Default::default()
        }
    }

    /// The names of the program at a path, if that is a source. Those of a C
    /// program are its functions, and what the library has.
    pub fn names(&self, path: &[u8]) -> Option<Names> {
        let abs = self.resolve(path);
        let c = extension(&abs) == b".c";
        let body = match extension(&abs) {
            b".asm" => self.root.read(rel(&abs)).ok()?,
            b".c" => {
                let assembly = self.assembly.as_ref()?;
                assembly(&hostfile::join(&self.host_dir, rel(&abs)), false).ok()?
            }
            _ => return None,
        };
        let dir = hostfile::join(&self.host_dir, rel(parent(&abs)));
        let allow = |path: &Path| self.include_allowed(path);
        let mut names = six_assemble::names(&body, &self.sources(&dir, &allow)).ok()?;
        if c {
            // The compiler makes the others.
            let own = |name: &str| {
                ["L_", "E_", "S_"]
                    .iter()
                    .any(|start| name.starts_with(start))
            };
            names.labels.retain(|(name, _)| !own(name));
            names.constants.clear();
            for (name, _) in &mut names.labels {
                if let Some(function) = name.strip_prefix("F_") {
                    *name = function.into();
                }
            }
        }
        Some(names)
    }

    fn assemble_over(
        &self,
        memory: &Bank,
        abs: &[u8],
        body: &[u8],
    ) -> Result<(Box<Bank>, u16, Vec<Segment>), Refusal> {
        let mut c = Cpu::new();
        c.core.memory.copy_from_slice(memory);
        let dir = hostfile::join(&self.host_dir, rel(parent(abs)));
        let allow = |path: &Path| self.include_allowed(path);
        let built = assemble_overlays(&mut c, body, &self.sources(&dir, &allow));
        let (origin, segments) = built.map_err(|err| refuse(err.0))?;
        match forbidden(memory, &c.core.memory, is_shell(abs)) {
            Some(text) => Err(refuse(text)),
            None => Ok((c.core.memory, origin, segments)),
        }
    }

    /// Reports whether a host file, after symlinks, lies inside the mounted
    /// root or the system include directory.
    fn include_allowed(&self, path: &Path) -> bool {
        let Ok(real) = path.canonicalize() else {
            // The include fails on its own with "cannot include".
            return true;
        };
        let mut dirs = [Some(&self.host_dir), self.include_dir.as_ref()]
            .into_iter()
            .flatten();
        dirs.any(|dir| dir.canonicalize().is_ok_and(|dir| real.starts_with(dir)))
    }
}
