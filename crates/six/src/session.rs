use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use six_assemble::hostfile::absolute;
use six_cc::Toolchain;
use six_clock::Clock;
use six_computer::Computer;
use six_keyboard::{Source, Try};
use six_monitor::{self as monitor, Keyboard, Options, RunHooks, SHELL};
use six_osfs::Fs;
use six_window::Screen;

use crate::audio::{Audio, Recording};
use crate::interrupt::Interrupt;
use crate::live::Live;
use crate::options::Launch;
use crate::run::{System, sink};

/// The toolchain that `make cc65` builds, relative to the working directory.
const CC65: &str = "tools/cc65";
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

/// Where compiled C images are kept (ADR 0078): $SIX_CACHE, else `six` in the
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

impl Launch {
    /// The cc65 toolchain: -cc65, then $SIX_CC65, then tools/cc65 (ADR 0071).
    /// It is absolute, because the compiler runs from the source's directory.
    fn toolchain(&self, var: impl Fn(&str) -> Option<OsString>) -> PathBuf {
        let dir = self.cc65.clone();
        let dir = dir.or_else(|| var("SIX_CC65").map(PathBuf::from));
        let dir = dir.unwrap_or_else(|| CC65.into());
        absolute(&dir).unwrap_or(dir)
    }

    /// Opens the root that becomes the shell's /.
    pub(crate) fn mount(&self, root: &Path, system: &System) -> Result<Fs, String> {
        let var = |name: &str| system.var(name);
        let mut fs = Fs::open(root).map_err(|err| format!("-root: {err}"))?;
        let toolchain = Toolchain {
            dir: self.toolchain(var),
            root: Some(absolute(root).map_err(|err| format!("-root: {err}"))?),
        };
        let cache = cache_dir(var, cfg!(target_os = "macos"));
        fs.compile = Some(Box::new(move |source| {
            let image = match &cache {
                Some(dir) => toolchain.compile_cached(source, dir),
                None => toolchain.compile(source),
            };
            image.map_err(|err| err.to_string())
        }));
        let include = self.include.clone();
        let include = include.or_else(|| var("SIX_INCLUDE").map(PathBuf::from));
        let include = include.unwrap_or_else(|| INCLUDE.into());
        fs.include_dir = absolute(&include).ok();
        fs.native_build = self.native_build(system);
        Ok(fs)
    }

    /// Runs the shell if a root is mounted, else the monitor, in the window or
    /// on the terminal.
    pub(crate) fn session(
        &self,
        mut computer: Computer,
        fs: Option<Fs>,
        clock: Clock,
        recording: Recording,
        mut system: System,
    ) -> Result<Computer, String> {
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
        options.fs = fs;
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
        self.finish(&mut computer, audio, Ok(()))?;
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

    #[test]
    fn the_toolchain_is_found() {
        let vars = env(&[("SIX_CC65", "/env/cc65")]);
        let mut launch = Launch::default();
        let here = std::env::current_dir().unwrap();
        assert_eq!(launch.toolchain(env(&[])), here.join("tools/cc65"));
        assert_eq!(launch.toolchain(&vars), Path::new("/env/cc65"));
        launch.cc65 = Some("x/../cc65".into());
        assert_eq!(launch.toolchain(&vars), here.join("cc65"));
    }
}
