use std::ffi::OsString;
use std::panic::resume_unwind;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use six_assemble::hostfile::{self, absolute};
use six_assemble::{Options as Sources, listing, routines};
use six_cc::Compiler;
use six_clock::Clock;
use six_computer::Computer;
use six_computer::serial::Line;
use six_keyboard::{Source, Try};
use six_monitor::{self as monitor, Keyboard, Options, RunHooks, SHELL, Trace};
use six_osfs::Fs;
use six_serial::Wire;
use six_window::Screen;

use crate::audio::Audio;
use crate::coverage::Coverage;
use crate::interrupt::Interrupt;
use crate::live::Live;
use crate::options::Launch;
use crate::profile::Profile;
use crate::run::{Notes, Ports, System, sink};

/// The system's include files for .asm programs in a mounted root.
const INCLUDE: &str = "include";

/// The first line of a shell in a window: the startup screen (ADR 0129).
const SPLASH: &[u8] = b"splash\r";

/// Paces a program of the shell, and stops it on Ctrl+C or when its window is
/// closed.
struct Hooks {
    clock: Clock,
    audio: Audio,
    interrupt: Interrupt,
    window: Option<Arc<Screen>>,
}

struct Keys(Arc<Screen>);

impl Keyboard for Keys {
    fn poll(&mut self) -> Try {
        self.0.try_read()
    }

    fn wait(&mut self) -> Option<u8> {
        self.0.read()
    }

    fn wait_for(&mut self, most: Duration) -> Try {
        self.0.read_for(most)
    }
}

impl RunHooks for Hooks {
    fn start(&mut self, cycles: u64) {
        self.clock.start(cycles);
        self.interrupt.program_runs(true);
    }

    fn sync(&mut self, cycles: u64) {
        self.clock.sync(cycles);
        self.audio.advance(cycles);
    }

    fn interrupted(&mut self) -> bool {
        let closed = self.window.as_ref().is_some_and(|window| window.closed());
        self.interrupt.take() || closed
    }

    fn done(&mut self) {
        self.interrupt.program_runs(false);
    }
}

/// Where images of C programs are kept (ADR 0159): $SIX_CACHE, else `six` in the
/// user's cache directory. Without either there is no cache.
fn cache_dir(var: impl Fn(&str) -> Option<OsString>, mac: bool) -> Option<PathBuf> {
    if let Some(dir) = var("SIX_CACHE") {
        return Some(dir.into());
    }
    let home = || var("HOME").map(PathBuf::from);
    let dir = if mac {
        home()?.join("Library/Caches")
    } else if let Some(dir) = var("XDG_CACHE_HOME") {
        Some(PathBuf::from(dir)).filter(|dir| dir.is_absolute())?
    } else {
        home()?.join(".cache")
    };
    Some(dir.join("six"))
}

fn is_c(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "c")
}

/// Where the includes of a source are.
fn sources<'a>(file: &'a Path, root: Option<&'a Path>) -> Sources<'a> {
    Sources {
        dir: file.parent(),
        root,
        allow: None,
        ..Default::default()
    }
}

/// The tools of a root, for its C programs.
fn compiler(
    root: &Path,
    include: Option<PathBuf>,
    var: impl Fn(&str) -> Option<OsString>,
) -> Result<Compiler, String> {
    Ok(Compiler {
        root: absolute(root).map_err(|err| format!("-root: {err}"))?,
        include,
        cache: cache_dir(var, cfg!(target_os = "macos")),
    })
}

impl Launch {
    /// Reads the source of a program to follow: its text, and where it is.
    fn followed_source(
        &self,
        path: &Path,
        include: Option<PathBuf>,
        lines: bool,
    ) -> Result<(Vec<u8>, PathBuf), String> {
        let body = match &self.root {
            Some(root) if is_c(path) => {
                let tools = compiler(root, include, |_| None)?;
                if lines {
                    tools.assembly_with_lines(path)?
                } else {
                    tools.assembly(path)?
                }
            }
            None if is_c(path) => {
                return Err(format!("a C program needs -root: {}", path.display()));
            }
            _ => hostfile::read(path)?,
        };
        Ok((body, absolute(path).map_err(|err| err.to_string())?))
    }

    /// Reads the source that is to be profiled.
    pub(crate) fn profile(&self, system: &System) -> Result<Option<Profile>, String> {
        let Some(path) = &self.profile else {
            return Ok(None);
        };
        let root = self.root.as_ref().and_then(|root| absolute(root).ok());
        let read = self.followed_source(path, self.include_dir(system), false);
        let routines = read.and_then(|(body, file)| {
            let found = routines(&body, &sources(&file, root.as_deref()));
            found.map_err(|err| format!("{}: {err}", path.display()))
        });
        let routines = routines.map_err(|err| format!("-profile: {err}"))?;
        Ok(Some(Profile::new(&routines, is_c(path))))
    }

    /// Reads the sources whose lines are looked for.
    pub(crate) fn coverage(&self, system: &System) -> Result<Option<Coverage>, String> {
        if self.coverage.is_empty() {
            return Ok(None);
        }
        let root = self.root.as_ref().and_then(|root| absolute(root).ok());
        let names = self.followed();
        for (n, name) in names.iter().enumerate() {
            if names[..n].contains(name) {
                return Err(format!("-coverage: two programs with the name {name}"));
            }
        }
        let include = self.include_dir(system);
        let read = |path: &PathBuf| {
            let (body, file) = self.followed_source(path, include.clone(), true)?;
            // The marks in assembly made from C name the source itself.
            let own = if is_c(path) { Path::new("") } else { &file };
            let found = listing(&body, own, &sources(&file, root.as_deref()));
            let mut found = found.map_err(|err| format!("{}: {err}", path.display()))?;
            if is_c(path) {
                // What `mcc` adds to a program is no line of it.
                found.drop_unmarked();
            }
            Ok(found)
        };
        // Compiling takes seconds, so all are read at once.
        let listings: Result<Vec<_>, String> = thread::scope(|scope| {
            let read = &read;
            let all = self.coverage.iter();
            let all: Vec<_> = all.map(|path| scope.spawn(move || read(path))).collect();
            let ended = all.into_iter().map(|one| one.join());
            ended
                .map(|found| found.unwrap_or_else(|panic| resume_unwind(panic)))
                .collect()
        });
        let listings = listings.map_err(|err| format!("-coverage: {err}"))?;
        Ok(Some(Coverage::new(listings)))
    }

    /// Where the system's include files are.
    fn include_dir(&self, system: &System) -> Option<PathBuf> {
        let include = self.include.clone();
        let include = include.or_else(|| system.var("SIX_INCLUDE").map(PathBuf::from));
        absolute(&include.unwrap_or_else(|| INCLUDE.into())).ok()
    }

    /// Opens the root that becomes the shell's /.
    pub(crate) fn mount(&self, root: &Path, system: &System) -> Result<Fs, String> {
        let var = |name: &str| system.var(name);
        let mut fs = Fs::open(root).map_err(|err| format!("-root: {err}"))?;
        fs.include_dir = self.include_dir(system);
        let compiler = compiler(root, fs.include_dir.clone(), var)?;
        let names = compiler.clone();
        fs.compile = Some(Box::new(move |source| compiler.compile(source)));
        fs.assembly = Some(Box::new(move |source, lines| {
            if lines {
                names.assembly_with_lines(source)
            } else {
                names.assembly(source)
            }
        }));
        fs.native_build = self.native_build(system);
        Ok(fs)
    }

    /// Runs the shell if a root is mounted, else the monitor, in the window or
    /// on the terminal.
    pub(crate) fn session(
        &self,
        mut computer: Computer,
        fs: Option<Fs>,
        ports: Ports,
        clock: Clock,
        notes: Notes,
        mut system: System,
    ) -> Result<Computer, String> {
        let Notes { recording, watch } = notes;
        let Ports {
            line,
            railroad,
            editor,
        } = ports;
        computer.cpu.core.pc = monitor::MON;
        let window = self.window(&mut system);
        let mut options = Options {
            start: fs.is_some().then_some(SHELL),
            cycle_limit: self.cycles,
            ..Options::default()
        };
        let mut speaker = None;
        let interrupt;
        if let Some(window) = &window {
            speaker = Some(system.speaker());
            interrupt = Interrupt::quiet();
            let asks = interrupt.clone();
            window.set_interrupt(move || asks.ask());
            window.set_pad(computer.cpu.bus.pad());
            if !self.no_splash && fs.as_ref().is_some_and(Fs::has_startup_screen) {
                options.typed = SPLASH.into();
            }
            let live = Live::new(&computer, Some(sink(window)), system.out.clone());
            options.screen = Some(Box::new(live));
            options.keyboard = Some(Box::new(Keys(window.clone())));
            let titled = window.clone();
            options.title = Some(Box::new(move |name| titled.set_program(name)));
        } else {
            // Without a window nothing blanks the page, and its colors start
            // black on black; clear it so a screenshot can be read.
            if self.no_window(&system) || self.screenshot.is_some() {
                monitor::clear_page(&mut computer);
            }
            if system.in_tty && fs.is_none() {
                system.print("6502 monitor\n");
            }
            interrupt = Interrupt::new().map_err(|err| err.to_string())?;
        }
        let ends = |mut line: Wire| -> Box<dyn Line> {
            let (asked, window) = (interrupt.clone(), window.clone());
            line.stop_when(move || {
                asked.is_asked() || window.as_ref().is_some_and(|window| window.closed())
            });
            Box::new(line)
        };
        if let Some(line) = line {
            computer.cpu.bus.serial().attach(Some(ends(line)));
        }
        if let Some(railroad) = railroad {
            railroad.attach(&computer, ends);
        }
        options.fs = fs;
        options.editor = editor.map(|editor| Box::new(editor) as _);
        let audio = Audio::listen(&mut computer, clock.hz(), recording, speaker);
        if !self.no_beep {
            // The beep leaves the processor and its cycles as they were.
            computer.beep();
            audio.rebase(computer.cpu.core.cycles);
        }
        if audio.is_on() {
            let audio = audio.clone();
            options.advance_sound = Some(Box::new(move |cycles| audio.advance(cycles)));
        }
        if audio.has_film() {
            let audio = audio.clone();
            options.frame = Some(Box::new(move |computer| audio.present(computer)));
        }
        if let Some(shots) = &watch.shots {
            let shots = shots.clone();
            let see = move |computer: &_, cycles| shots.borrow_mut().see(computer, cycles);
            options.watch = Some(Box::new(see));
        }
        if watch.follows() {
            let watch = watch.clone();
            options.trace = Some(Trace {
                programs: self.followed(),
                see: Box::new(move |core, runs| watch.see(core, runs)),
            });
        }
        let out = system.out.clone();
        options.hooks = Some(Box::new(Hooks {
            clock,
            audio: audio.clone(),
            interrupt,
            window: window.clone(),
        }));
        let host = if let Some(window) = window {
            let host = monitor::start_window(computer, options);
            window.close();
            host
        } else {
            let _raw = system.raw();
            monitor::start(computer, system.input, system.out, options)
        };
        let mut computer = host.computer;
        // What was sent goes out.
        computer.cpu.bus.serial().attach(None);
        computer.cpu.bus.dcc().attach(None);
        let ran = watch.end(&computer, &out);
        self.finish(&mut computer, audio, ran)?;
        Ok(computer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(vars: &[(&'static str, &'static str)]) -> impl Fn(&str) -> Option<OsString> {
        let vars = vars.to_vec();
        move |name| {
            let found = vars.iter().find(|(key, _)| *key == name);
            found.map(|(_, value)| OsString::from(value))
        }
    }

    #[test]
    fn the_cache_is_the_user_s() {
        let home = ("HOME", "/home/me");
        for (vars, mac, want) in [
            (&[("SIX_CACHE", "c"), home][..], false, Some("c")),
            (&[home], true, Some("/home/me/Library/Caches/six")),
            (&[home], false, Some("/home/me/.cache/six")),
            (&[home, ("XDG_CACHE_HOME", "/x")], false, Some("/x/six")),
            (&[home, ("XDG_CACHE_HOME", "x")], false, None),
            (&[], true, None),
            (&[], false, None),
        ] {
            let got = cache_dir(env(vars), mac);
            assert_eq!(got.as_deref(), want.map(Path::new), "{vars:?}");
        }
    }
}
