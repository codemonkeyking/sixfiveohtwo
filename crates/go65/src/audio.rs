//! Where a run's sound goes (ADR 0114), and its picture when it is recorded.

use std::cell::RefCell;
use std::io::{self, Read};
use std::path::Path;
use std::rc::Rc;

use go65_assemble::hostfile::{describe, reason};
use go65_computer::Computer;
use go65_computer::sound::SoundSink;
use go65_display::Image;
use go65_movie::Recorder;
use go65_sound::{Output, Renderer, Wav};

use crate::screenshot::picture;

/// Records a run's sound with its picture (ADR 0117). One that is dropped
/// leaves nothing.
pub trait Movie: Output {
    fn show(&mut self, picture: &Image);
    fn finish(self: Box<Self>) -> Result<(), String>;
}

impl Movie for Recorder {
    fn show(&mut self, picture: &Image) {
        Recorder::show(self, picture);
    }

    fn finish(self: Box<Self>) -> Result<(), String> {
        Recorder::finish(*self)
    }
}

/// Something that the devices, the renderer and the launch use, until one of
/// them takes it.
struct Shared<T>(Rc<RefCell<Option<T>>>);

impl<T> Shared<T> {
    fn new(value: T) -> Self {
        Shared(Rc::new(RefCell::new(Some(value))))
    }

    fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        self.0.borrow_mut().as_mut().map(f)
    }

    fn take(&self) -> Option<T> {
        self.0.borrow_mut().take()
    }
}

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Shared(self.0.clone())
    }
}

impl Output for Shared<Wav> {
    fn write_samples(&mut self, samples: &[i16]) -> io::Result<()> {
        let written = self.with(|wav| wav.write_samples(samples));
        written.unwrap_or(Ok(()))
    }
}

impl Output for Shared<Box<dyn Movie>> {
    fn write_samples(&mut self, samples: &[i16]) -> io::Result<()> {
        let written = self.with(|movie| movie.write_samples(samples));
        written.unwrap_or(Ok(()))
    }
}

impl SoundSink for Shared<Renderer> {
    fn store(&mut self, cycle: u64, reg: u8, value: u8) {
        self.with(|r| r.store(cycle, reg, value));
    }

    fn reset(&mut self, cycle: u64) {
        self.with(|r| r.reset(cycle));
    }

    fn queue(&mut self, cycle: u64, block: &[u8]) {
        self.with(|r| r.queue(cycle, block));
    }

    fn file(&mut self, cycle: u64, file: Box<dyn Read>, size: u64) {
        self.with(|r| r.file(cycle, file, size));
    }
}

/// The files a run writes as it goes.
#[derive(Default)]
pub struct Recording {
    pub movie: Option<Box<dyn Movie>>,
    pub wav: Option<Wav>,
}

pub fn create_wav(path: &Path) -> Result<Wav, String> {
    Wav::create(path).map_err(|err| format!("-wav: {}", describe("open", path, &err)))
}

#[derive(Clone)]
struct Film {
    movie: Shared<Box<dyn Movie>>,
    /// The number of the picture that was shown last (`Devices::picture`).
    shown: Shared<u64>,
}

/// The renderer of a run and its outputs. A run that nobody hears or records
/// has none, and then nothing here does anything.
#[derive(Clone, Default)]
pub struct Audio {
    renderer: Option<Shared<Renderer>>,
    wav: Option<Shared<Wav>>,
    film: Option<Film>,
}

impl Audio {
    /// Connects the computer's sound to the files, and to the speaker of a run
    /// with a window.
    pub fn listen(
        computer: &mut Computer,
        hz: i64,
        recording: Recording,
        speaker: Option<Box<dyn Output>>,
    ) -> Self {
        let wav = recording.wav.map(Shared::new);
        let film = recording.movie.map(|movie| Film {
            movie: Shared::new(movie),
            shown: Shared::new(u64::MAX),
        });
        let mut outputs: Vec<Box<dyn Output>> = speaker.into_iter().collect();
        if let Some(wav) = &wav {
            outputs.push(Box::new(wav.clone()));
        }
        if let Some(film) = &film {
            outputs.push(Box::new(film.movie.clone()));
        }
        if outputs.is_empty() {
            return Audio::default();
        }
        let cycles = computer.cpu.core.cycles;
        let renderer = Shared::new(Renderer::new(hz.unsigned_abs(), cycles, outputs));
        let sink = Box::new(renderer.clone());
        computer.cpu.bus.set_sound(Some(sink));
        Audio {
            renderer: Some(renderer),
            wav,
            film,
        }
    }

    pub fn is_on(&self) -> bool {
        self.renderer.is_some()
    }

    pub fn has_film(&self) -> bool {
        self.film.is_some()
    }

    pub fn advance(&self, cycles: u64) {
        if let Some(renderer) = &self.renderer {
            renderer.with(|r| r.advance(cycles));
        }
    }

    /// Goes on from this cycle without any sound for the jump.
    pub fn rebase(&self, cycles: u64) {
        if let Some(renderer) = &self.renderer {
            renderer.with(|r| r.rebase(cycles));
        }
    }

    /// Records the screen as it is now, if it changed.
    pub fn present(&self, computer: &Computer) {
        self.advance(computer.cpu.core.cycles);
        if let Some(film) = &self.film {
            let now = computer.cpu.bus.picture();
            let shown = film.shown.with(|shown| std::mem::replace(shown, now));
            if shown != Some(now) {
                film.movie.with(|movie| movie.show(&picture(computer)));
            }
        }
    }

    /// Renders the rest of the run, finishes the files and plays what the
    /// speaker still has. The result is the first error.
    pub fn close(self, computer: &mut Computer) -> Result<(), String> {
        self.advance(computer.cpu.core.cycles);
        computer.cpu.bus.set_sound(None);
        let renderer = self.renderer.and_then(|r| r.take());
        let rendered = match renderer.as_ref().and_then(Renderer::err) {
            Some(err) => Err(reason(err)),
            None => Ok(()),
        };
        let mut result = Ok(());
        if let Some(wav) = self.wav.and_then(|wav| wav.take()) {
            let closed = wav.finish().map(drop).map_err(|err| reason(&err));
            result = rendered.and(closed).map_err(|err| format!("-wav: {err}"));
        }
        if let Some(mut movie) = self.film.and_then(|film| film.movie.take()) {
            movie.show(&picture(computer));
            let finished = movie.finish().map_err(|err| format!("-video: {err}"));
            result = result.and(finished);
        }
        result
    }
}
