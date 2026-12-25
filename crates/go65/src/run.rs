use std::ffi::OsString;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

use go65_clock::Clock;
use go65_computer::bank::first_firmware_change;
use go65_computer::{Computer, HostedOptions, KEY_WAIT};
use go65_cpu::Stop;
use go65_display::{Device, Screen, format_plain_page};
use go65_keyboard::Device as Keyboard;
use go65_monitor::Output;
use go65_video::MODE_BITMAP;

use crate::audio::{Audio, Movie, Recording, create_wav};
use crate::options::{Build, Launch};
use crate::screenshot::{self, MODE};

/// How often, in instructions, a run with a cycle limit checks it.
const SLICE: u64 = 10_000;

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
}

impl System {
    /// A variable of the environment that is not empty.
    pub fn var(&self, name: &str) -> Option<OsString> {
        (self.env)(name).filter(|value| !value.is_empty())
    }

    pub fn print(&self, text: &str) {
        // Nobody can be told that the output is gone.
        let _ = self.out.borrow_mut().write_all(text.as_bytes());
    }
}

/// The text page on a terminal while a file runs.
struct Live {
    device: Device,
    /// The number of the picture that was painted last (`Devices::picture`).
    painted: u64,
}

impl Live {
    fn new(computer: &Computer) -> Self {
        Live {
            device: Device::default(),
            painted: computer.cpu.bus.picture(),
        }
    }

    fn flush(&mut self, computer: &Computer, out: &Output) {
        let bus = &computer.cpu.bus;
        if self.painted != bus.picture() {
            self.painted = bus.picture();
            self.device.mark_dirty();
        }
        let screen = Screen {
            mode: computer.cpu.core.memory[MODE],
            text: bus.text(),
            shown: Some(bus.shown()),
            other: Some(bus.other()),
        };
        // Nobody can be told that the output is gone.
        let _ = self.device.flush(&screen, &mut *out.borrow_mut());
    }
}

impl Launch {
    /// Reports whether no window may be opened (ADR 0084).
    pub(crate) fn no_window(&self, system: &System) -> bool {
        self.headless || system.var("GO65_NO_WINDOW").is_some()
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
        let mut computer = Computer::new().map_err(|err| err.to_string())?;
        let clock = self.clock(&mut system)?;
        let recording = self.record(&mut system)?;
        if self.files.is_empty() {
            return self.session(computer, fs, clock, recording, system);
        }
        self.program(&mut computer, clock, recording, system)?;
        Ok(computer)
    }

    fn clock(&self, system: &mut System) -> Result<Clock, String> {
        let sleep = std::mem::replace(&mut system.sleep, Box::new(|_| {}));
        // Nobody watches a headless recording of piped input, so it goes as
        // fast as it can. Its timing comes from the cycles.
        let mut clock = if self.video.is_some() && self.no_window(system) && !system.in_tty {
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
        system: System,
    ) -> Result<(), String> {
        // A headless run paints the terminal live only when both ends are one.
        let no_window = self.no_window(&system);
        let paints = system.in_tty && (!no_window || system.out_tty);
        let mut live = paints.then(|| Live::new(computer));
        let origin = match self.load(computer) {
            Ok(origin) => origin,
            Err(err) => {
                if let Some(wav) = recording.wav {
                    wav.abandon();
                }
                return self.finish(computer, Audio::default(), Err(err));
            }
        };
        let audio = Audio::listen(computer, clock.hz(), recording);
        let mut keys = Keyboard::new(Some(system.input));
        let ran = self.run_program(
            computer,
            origin,
            clock,
            &mut keys,
            &audio,
            &mut |computer| {
                if let Some(live) = &mut live {
                    live.flush(computer, &system.out);
                }
            },
        );
        if no_window && !paints && computer.cpu.core.memory[MODE] != MODE_BITMAP {
            let page = format_plain_page(computer.cpu.bus.text());
            let _ = writeln!(system.out.borrow_mut(), "{page}");
        }
        self.finish(computer, audio, ran)
    }

    fn load(&self, computer: &mut Computer) -> Result<u16, String> {
        let mut origin = None;
        for path in &self.files {
            let before = computer.cpu.core.memory.clone();
            let at = go65_load::file(&mut computer.cpu, path).map_err(|err| err.to_string())?;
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
        keys: &mut Keyboard,
        audio: &Audio,
        flush: &mut dyn FnMut(&Computer),
    ) -> Result<(), String> {
        // Slices also keep a tone that no store interrupts coming. A timer halt
        // comes back here to be paced and shown.
        let slice = if self.cycles != 0 || audio.is_on() {
            SLICE
        } else {
            0
        };
        let options = || HostedOptions {
            slice,
            halts: true,
            ..HostedOptions::default()
        };
        let first = computer.cpu.core.cycles;
        clock.start(first);
        let mut result = computer.call(origin, &mut options());
        loop {
            let cycles = computer.cpu.core.cycles;
            // A slice made only for sound must not start pacing a program that
            // runs unpaced.
            if result.stop != Stop::Slice || self.cycles != 0 {
                clock.sync(cycles);
                flush(computer);
                audio.present(computer);
            } else {
                audio.advance(cycles);
            }
            if self.cycles != 0 && cycles - first >= self.cycles {
                return Ok(());
            }
            match result.stop {
                Stop::Rts | Stop::Unknown => return Ok(()),
                Stop::Slice | Stop::Halt | Stop::Brk => {}
                Stop::Pause if computer.cpu.core.pc == KEY_WAIT => {
                    if !keys.fill(&mut computer.cpu.core) {
                        return Ok(());
                    }
                }
                stop => return Err(format!("program stopped: {stop}")),
            }
            result = computer.run_hosted(0, &mut options());
        }
    }
}
