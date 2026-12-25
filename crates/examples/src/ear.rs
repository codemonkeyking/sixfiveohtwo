use std::cell::RefCell;
use std::io::{self, Read};
use std::rc::Rc;

use go65_computer::sound::SoundSink;
use go65_sound::{Output, RATE, REG_ROOM, Renderer, VOICE_STRIDE, VOICES};
use go65_soundtest::Ear;

use crate::HZ;

struct Samples(Rc<RefCell<Vec<i16>>>);

impl Output for Samples {
    fn write_samples(&mut self, samples: &[i16]) -> io::Result<()> {
        self.0.borrow_mut().extend(samples);
        Ok(())
    }
}

/// The samples that a sound makes.
pub struct Recording {
    renderer: Renderer,
    start: u64,
    samples: Rc<RefCell<Vec<i16>>>,
}

impl Recording {
    pub fn new(start: u64) -> Self {
        let samples = Rc::<RefCell<Vec<i16>>>::default();
        let output = Box::new(Samples(samples.clone()));
        Recording {
            renderer: Renderer::new(HZ, start, vec![output]),
            start,
            samples,
        }
    }

    /// The samples up to a cycle, from the start on.
    pub fn until(&mut self, cycle: u64) -> Vec<i16> {
        self.renderer.advance(cycle);
        self.samples.borrow().clone()
    }

    /// The loudest sample from one cycle to another, which the recording has.
    pub fn peak(&self, from: u64, to: u64) -> i64 {
        let samples = self.samples.borrow();
        let at = |cycle: u64| {
            samples
                .len()
                .min(((cycle - self.start) * RATE as u64 / HZ) as usize)
        };
        let part = samples[at(from)..at(to)].iter();
        part.map(|&v| i64::from(v).abs()).max().unwrap_or(0)
    }
}

/// Hears the notes, and records the sound when a test asks for it.
#[derive(Default)]
pub struct Ears {
    pub notes: Ear,
    pub all: Option<Recording>,
    /// Without the other voices and the room, to show what its pipes do.
    pub melody: Option<Recording>,
    pub bass: Option<Recording>,
}

pub(crate) struct Listener(pub Rc<RefCell<Ears>>);

impl SoundSink for Listener {
    fn store(&mut self, cycle: u64, reg: u8, value: u8) {
        let ears = &mut *self.0.borrow_mut();
        ears.notes.store(cycle, reg, value);
        let voice = usize::from(reg) / usize::from(VOICE_STRIDE);
        let shared = voice >= VOICES;
        for (recording, hears) in [
            (&mut ears.all, true),
            (&mut ears.melody, voice == 0 || shared && reg != REG_ROOM),
            (&mut ears.bass, voice == 2 || shared),
        ] {
            if let Some(recording) = recording.as_mut().filter(|_| hears) {
                recording.renderer.store(cycle, reg, value);
            }
        }
    }

    fn reset(&mut self, cycle: u64) {
        self.0.borrow_mut().notes.reset(cycle);
    }

    fn queue(&mut self, _: u64, _: &[u8]) {}

    fn file(&mut self, _: u64, _: Box<dyn Read>, _: u64) {}
}
