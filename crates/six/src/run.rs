use std::any::Any;
use std::cell::RefCell;
use std::ffi::OsString;
use std::io::{self, Read};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use six_assemble::hostfile::absolute;
use six_clock::Clock;
use six_computer::bank::first_firmware_change;
use six_computer::serial::Line;
use six_computer::{Computer, Devices, HostedOptions, KEY_WAIT};
use six_cpu::{Core, Cpu, Stop};
use six_dap::Server;
use six_display::{Sink, format_plain_page};
use six_keyboard::{Device as Keyboard, Try};
use six_monitor::Output;
use six_serial::Wire;
use six_sound::Output as Sound;
use six_video::MODE_BITMAP;
use six_window::{Painter, Screen};

use crate::audio::{Audio, Movie, Recording, create_wav};
use crate::coverage::{self, Coverage};
use crate::interrupt;
use crate::live::Live;
use crate::options::{Build, Launch};
use crate::profile::Profile;
use crate::screenshot::{self, MODE, Shots};

/// How often, in instructions, a run with a cycle limit checks it.
const SLICE: u64 = 10_000;
/// How often one with pictures at ticks looks for them.
const SHOT_SLICE: u64 = 1_000;

/// Starts a video at a path.
pub type CreateMovie = Box<dyn FnOnce(&Path) -> Result<Box<dyn Movie>, String>>;

/// Looks a variable of the environment up.
pub type Environment = Box<dyn Fn(&str) -> Option<OsString>>;

/// What a run has around it.
pub struct System {
    pub input: Box<dyn Read + Send>,
    /// The input is a terminal.
    pub in_tty: bool,
    pub out: Output,
    pub out_tty: bool,
    pub env: Environment,
    /// Waits, to keep the processor's pace.
    pub sleep: Box<dyn FnMut(Duration)>,
    pub create_movie: CreateMovie,
    /// Has the terminal give each key at once until the result is dropped.
    pub raw: Box<dyn FnOnce() -> Box<dyn Any>>,
    /// Opens the window, or nothing without a display.
    pub open_window: Box<dyn FnOnce() -> Option<Arc<Screen>>>,
    /// The speaker, which a run with a window has.
    pub open_speaker: Box<dyn FnOnce() -> Box<dyn Sound>>,
    /// Opens the port for an editor.
    pub listen: Box<dyn Fn(u16) -> io::Result<TcpListener>>,
}

impl System {
    /// A variable of the environment that is not empty.
    pub fn var(&self, name: &str) -> Option<OsString> {
        (self.env)(name).filter(|value| !value.is_empty())
    }

    pub(crate) fn raw(&mut self) -> Box<dyn Any> {
        std::mem::replace(&mut self.raw, Box::new(|| Box::new(())))()
    }

    pub(crate) fn speaker(&mut self) -> Box<dyn Sound> {
        std::mem::replace(&mut self.open_speaker, Box::new(|| Box::new(Silence)))()
    }

    pub fn print(&self, text: &str) {
        // Nobody can be told that the output is gone.
        let _ = self.out.borrow_mut().write_all(text.as_bytes());
    }
}

/// What the operator of a program sees and types on.
struct Front {
    live: Option<Live>,
    keys: Keyboard,
    window: Option<Arc<Screen>>,
}

impl Front {
    fn closed(&self) -> bool {
        self.window.as_ref().is_some_and(|window| window.closed())
    }
}

struct Silence;

impl Sound for Silence {
    fn write_samples(&mut self, _: &[i16]) -> std::io::Result<()> {
        Ok(())
    }
}

/// What is noted in a run besides its recordings.
#[derive(Clone, Default)]
pub(crate) struct Watch {
    pub shots: Option<Rc<RefCell<Shots>>>,
    pub profile: Option<Rc<RefCell<Profile>>>,
    pub coverage: Option<Rc<RefCell<Coverage>>>,
    /// The mounted root, or the directory of the run.
    pub root: PathBuf,
}

impl Watch {
    /// Sees the processor before an instruction, and which of the programs that
    /// are followed runs.
    pub(crate) fn see(&self, core: &Core, runs: Option<usize>) {
        if let Some(profile) = &self.profile {
            profile.borrow_mut().see(core, runs.is_some());
        }
        if let Some(coverage) = &self.coverage {
            coverage.borrow_mut().see(core, runs);
        }
    }

    pub(crate) fn follows(&self) -> bool {
        self.profile.is_some() || self.coverage.is_some()
    }

    /// Prints the profile or the coverage, and tells whether pictures are missing.
    pub(crate) fn end(&self, computer: &Computer, out: &Output) -> Result<(), String> {
        if let Some(profile) = &self.profile {
            let report = profile.borrow_mut().report(computer.cpu.core.cycles);
            // Nobody can be told that the output is gone.
            let _ = out.borrow_mut().write_all(report.as_bytes());
        }
        if let Some(coverage) = &self.coverage {
            let report = coverage.borrow().report(&self.root);
            let _ = out.borrow_mut().write_all(report.as_bytes());
        }
        let shots = self.shots.as_ref();
        shots.map_or(Ok(()), |shots| shots.borrow_mut().end())
    }
}

/// The line of the DCC port: with packets over TCP, or to a LocoNet through a serial
/// device (ADR 0201).
pub(crate) enum Railroad {
    Packets(Wire),
    Loconet(Wire),
}

impl Railroad {
    /// Only the path of a device has a `/`.
    fn open(address: &str) -> Result<Self, String> {
        if address.contains('/') {
            Wire::device(address).map(Railroad::Loconet)
        } else {
            Wire::open(address).map(Railroad::Packets)
        }
    }

    pub fn attach(self, computer: &Computer, ends: impl FnOnce(Wire) -> Box<dyn Line>) {
        let port = computer.cpu.bus.dcc();
        match self {
            Railroad::Packets(line) => port.attach(Some(ends(line))),
            Railroad::Loconet(line) => port.attach_loconet(ends(line)),
        }
    }
}

/// Who is at the other end of a session.
pub(crate) struct Ports {
    pub line: Option<Wire>,
    pub railroad: Option<Railroad>,
    pub editor: Option<Server>,
}

/// All that a run leaves besides its output.
pub(crate) struct Notes {
    pub recording: Recording,
    pub watch: Watch,
}

/// The sink of a window.
pub(crate) fn sink(window: &Arc<Screen>) -> Box<dyn Sink> {
    Box::new(Painter(window.clone()))
}

impl Launch {
    /// Reports whether no window may be opened (ADR 0084).
    pub(crate) fn no_window(&self, system: &System) -> bool {
        self.headless || system.var("SIX_NO_WINDOW").is_some()
    }

    /// Opens the window unless the run is headless.
    pub(crate) fn window(&self, system: &mut System) -> Option<Arc<Screen>> {
        if self.no_window(system) {
            return None;
        }
        let window = std::mem::replace(&mut system.open_window, Box::new(|| None))()?;
        interrupt::ends_window_runs();
        Some(window)
    }

    /// Reports whether the shell builds sources inside the machine: if asked
    /// to, or by default unless the run is headless.
    pub(crate) fn native_build(&self, system: &System) -> bool {
        match self.build {
            Some(build) => build == Build::Native,
            None => !self.no_window(system),
        }
    }

    /// Runs the files, or a session if there are none. The result is the
    /// computer as the run left it.
    pub fn run(&self, mut system: System) -> Result<Computer, String> {
        let fs = match &self.root {
            Some(root) => Some(self.mount(root, &system)?),
            None => None,
        };
        let watch = Watch {
            shots: self.shots().map(RefCell::new).map(Rc::new),
            profile: self.profile(&system)?.map(RefCell::new).map(Rc::new),
            coverage: self.coverage(&system)?.map(RefCell::new).map(Rc::new),
            root: absolute(self.root.as_deref().unwrap_or(Path::new("."))).unwrap_or_default(),
        };
        let mut computer = Computer::new();
        // Before anything runs or is recorded.
        let line = self.serial.as_deref().map(Wire::open).transpose();
        let line = line.map_err(|err| format!("-serial: {err}"))?;
        let railroad = self.dcc.as_deref().map(Railroad::open).transpose();
        let railroad = railroad.map_err(|err| format!("-dcc: {err}"))?;
        let editor = self.debug.map(|port| {
            let opened = (system.listen)(port);
            opened.map_err(|err| format!("-debug: port {port}: {err}"))
        });
        let editor = editor.transpose()?.map(Server::new);
        let clock = self.clock(&mut system)?;
        let recording = self.record(&mut system)?;
        if self.files.is_empty() {
            let notes = Notes { recording, watch };
            return self.session(
                computer,
                fs,
                Ports {
                    line,
                    railroad,
                    editor,
                },
                clock,
                notes,
                system,
            );
        }
        if let Some(line) = line {
            computer.cpu.bus.serial().attach(Some(Box::new(line)));
        }
        if let Some(railroad) = railroad {
            railroad.attach(&computer, |line| Box::new(line));
        }
        self.program(&mut computer, clock, recording, &watch, system)?;
        Ok(computer)
    }

    fn shots(&self) -> Option<Shots> {
        let path = self.screenshot.as_ref()?;
        (!self.ticks.is_empty()).then(|| Shots::new(path, &self.ticks))
    }

    /// The programs that are followed, as the shell names them.
    pub(crate) fn followed(&self) -> Vec<String> {
        let paths = self.profile.iter().chain(&self.coverage);
        paths.map(|path| coverage::name(path)).collect()
    }

    fn clock(&self, system: &mut System) -> Result<Clock, String> {
        let sleep = std::mem::replace(&mut system.sleep, Box::new(|_| {}));
        // Nobody watches a headless recording or profile of piped input, so it
        // goes as fast as it can. Its timing comes from the cycles.
        let measures = self.video.is_some()
            || self.profile.is_some()
            || !self.coverage.is_empty()
            || !self.ticks.is_empty();
        let mut clock = if measures && self.no_window(system) && !system.in_tty {
            Clock::with_sleep(|_| {})
        } else {
            Clock::with_sleep(sleep)
        };
        if self.hz != 0 {
            clock.set_hz(self.hz).map_err(|err| err.to_string())?;
        }
        Ok(clock)
    }

    /// Opens the -video and -wav files.
    fn record(&self, system: &mut System) -> Result<Recording, String> {
        let mut recording = Recording::default();
        if let Some(path) = &self.video {
            let none: CreateMovie = Box::new(|_| Err("no recorder".into()));
            let create = std::mem::replace(&mut system.create_movie, none);
            let movie = create(path).map_err(|err| format!("-video: {err}"))?;
            recording.movie = Some(movie);
        }
        recording.wav = self.wav.as_deref().map(create_wav).transpose()?;
        Ok(recording)
    }

    /// Ends the recordings and writes the screenshot. The run's own error comes
    /// first.
    pub(crate) fn finish(
        &self,
        computer: &mut Computer,
        audio: Audio,
        ran: Result<(), String>,
    ) -> Result<(), String> {
        let recorded = audio.close(computer);
        let saved = match &self.screenshot {
            Some(path) => screenshot::save(path, computer),
            None => Ok(()),
        };
        ran.and(recorded).and(saved)
    }

    /// Loads the files and runs the first one.
    fn program(
        &self,
        computer: &mut Computer,
        clock: Clock,
        recording: Recording,
        watch: &Watch,
        mut system: System,
    ) -> Result<(), String> {
        let origin = match self.load(computer) {
            Ok(origin) => origin,
            Err(err) => {
                if let Some(wav) = recording.wav {
                    wav.abandon();
                }
                return self.finish(computer, Audio::default(), Err(err));
            }
        };
        let window = self.window(&mut system);
        let no_window = self.no_window(&system);
        // A headless run paints the terminal live only when both ends are one.
        let paints = system.in_tty && (!no_window || system.out_tty);
        let live = (window.is_some() || paints)
            .then(|| Live::new(computer, window.as_ref().map(sink), system.out.clone()));
        let _raw = system.raw();
        let speaker = window.is_some().then(|| system.speaker());
        let audio = Audio::listen(computer, clock.hz(), recording, speaker);
        let mut keys = Keyboard::new(Some(system.input));
        if let Some(window) = &window {
            let name = self.files.first().and_then(|path| path.file_stem());
            window.set_program(&name.unwrap_or_default().to_string_lossy());
            keys.set_source(window.clone());
            window.set_pad(computer.cpu.bus.pad());
        }
        let mut front = Front { live, keys, window };
        let ran = self.run_program(computer, origin, clock, &mut front, &audio, watch);
        if let Some(window) = &front.window {
            window.close();
        }
        if no_window && !paints && computer.cpu.core.memory[MODE] != MODE_BITMAP {
            let page = format_plain_page(computer.cpu.bus.text());
            let _ = writeln!(system.out.borrow_mut(), "{page}");
        }
        // What was sent goes out.
        computer.cpu.bus.serial().attach(None);
        computer.cpu.bus.dcc().attach(None);
        let ran = ran.and(watch.end(computer, &system.out));
        self.finish(computer, audio, ran)
    }

    fn load(&self, computer: &mut Computer) -> Result<u16, String> {
        let mut origin = None;
        for path in &self.files {
            let before = computer.cpu.core.memory.clone();
            let at = six_load::file(&mut computer.cpu, path).map_err(|err| err.to_string())?;
            if let Some(addr) = first_firmware_change(&before, &computer.cpu.core.memory) {
                computer.cpu.core.memory = before;
                let path = path.display();
                return Err(format!("{path} writes firmware at ${addr:04X}"));
            }
            origin.get_or_insert(at);
        }
        origin.ok_or_else(|| "no files".into())
    }

    fn run_program(
        &self,
        computer: &mut Computer,
        origin: u16,
        mut clock: Clock,
        front: &mut Front,
        audio: &Audio,
        watch: &Watch,
    ) -> Result<(), String> {
        // Slices also keep a tone that no store interrupts coming. A timer halt
        // comes back here to be paced and shown.
        let slice = if watch.shots.is_some() {
            SHOT_SLICE
        } else if self.cycles != 0 || audio.is_on() {
            SLICE
        } else {
            0
        };
        let run = |computer: &mut Computer, call: Option<u16>| {
            let mut see = |cpu: &mut Cpu<Devices>| watch.see(&cpu.core, Some(0));
            let mut options = HostedOptions {
                slice,
                halts: true,
                ..HostedOptions::default()
            };
            if watch.follows() {
                options.trace = Some(&mut see);
            }
            match call {
                Some(origin) => computer.call(origin, &mut options),
                None => computer.run_hosted(0, &mut options),
            }
        };
        let first = computer.cpu.core.cycles;
        clock.start(first);
        let mut result = run(computer, Some(origin));
        loop {
            let cycles = computer.cpu.core.cycles;
            if let Some(shots) = &watch.shots {
                shots.borrow_mut().see(computer, cycles - first);
            }
            // A slice made only for sound must not start pacing a program that
            // runs unpaced.
            if result.stop != Stop::Slice || self.cycles != 0 {
                clock.sync(cycles);
                if let Some(live) = &mut front.live {
                    live.flush(computer);
                }
                audio.present(computer);
            } else {
                audio.advance(cycles);
            }
            if self.cycles != 0 && cycles - first >= self.cycles {
                return Ok(());
            }
            match result.stop {
                Stop::Rts | Stop::Unknown => return Ok(()),
                // A program that looks at no key ends with its window too.
                Stop::Slice | Stop::Halt if front.closed() => return Ok(()),
                Stop::Slice | Stop::Halt => {}
                Stop::Brk => {
                    if front.keys.try_fill(&mut computer.cpu.core) == Try::Closed {
                        return Ok(());
                    }
                }
                Stop::Pause if computer.cpu.core.pc == KEY_WAIT => {
                    if !front.keys.fill(&mut computer.cpu.core) {
                        return Ok(());
                    }
                }
                stop => return Err(format!("program stopped: {stop}")),
            }
            result = run(computer, None);
        }
    }
}
