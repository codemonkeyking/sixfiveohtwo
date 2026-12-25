//! Hears what a scenario plays.

use std::cell::RefCell;
use std::f64::consts::TAU;
use std::io::{self, Read};
use std::rc::Rc;

use go65_clock::DEFAULT_HZ;
use go65_computer::sound::SoundSink;
use go65_sound::{Output, RATE, Renderer};
use go65_soundtest::Ear;

const HZ: u64 = DEFAULT_HZ as u64;

#[derive(Clone, Default)]
struct Samples(Rc<RefCell<Vec<i16>>>);

impl Output for Samples {
    fn write_samples(&mut self, samples: &[i16]) -> io::Result<()> {
        self.0.borrow_mut().extend(samples);
        Ok(())
    }
}

/// Collects the notes, and the samples if they are asked for.
#[derive(Default)]
pub struct Recorder {
    pub ear: Ear,
    track: Option<(Renderer, Samples)>,
}

impl Recorder {
    pub fn with_samples(start: u64) -> Self {
        let samples = Samples::default();
        let renderer = Renderer::new(HZ, start, vec![Box::new(samples.clone())]);
        Recorder {
            ear: Ear::default(),
            track: Some((renderer, samples)),
        }
    }

    /// Voice 1's notes as pitches in Hz and lengths in ms.
    pub fn notes(&self) -> Vec<(u64, u64)> {
        let notes = self.ear.notes[0].iter();
        notes
            .map(|note| {
                let period = u64::from(note.period);
                let held = note.end.saturating_sub(note.start);
                ((HZ + period / 2) / period, (held * 1000 + HZ / 2) / HZ)
            })
            .collect()
    }

    fn samples(&mut self, cycle: u64) -> Vec<i16> {
        let (renderer, samples) = self.track.as_mut().expect("the samples are not recorded");
        renderer.advance(cycle);
        samples.0.borrow().clone()
    }

    /// How many ms a frequency sounds up to a cycle, in pieces of 10 ms.
    pub fn heard(&mut self, cycle: u64, hz: u64) -> u64 {
        let piece = RATE as usize / 100;
        let samples = self.samples(cycle);
        let loud = samples.chunks_exact(piece).filter(|piece| {
            let (mut re, mut im) = (0.0, 0.0);
            for (i, &v) in piece.iter().enumerate() {
                let (sin, cos) = (TAU * hz as f64 * i as f64 / f64::from(RATE)).sin_cos();
                re += f64::from(v) * cos;
                im += f64::from(v) * sin;
            }
            2.0 * f64::hypot(re, im) / piece.len() as f64 > 2000.0
        });
        loud.count() as u64 * 10
    }

    /// The ms up to the last sample that is not silent.
    pub fn lasts(&mut self, cycle: u64) -> u64 {
        let samples = self.samples(cycle);
        let last = samples.iter().rposition(|&v| v != 0).unwrap_or(0);
        last as u64 * 1000 / u64::from(RATE)
    }
}

/// Connects a recorder to the device.
pub struct Listener(pub Rc<RefCell<Recorder>>);

impl Listener {
    fn track(&self, f: impl FnOnce(&mut Renderer)) {
        if let Some((renderer, _)) = &mut self.0.borrow_mut().track {
            f(renderer);
        }
    }
}

impl SoundSink for Listener {
    fn store(&mut self, cycle: u64, reg: u8, value: u8) {
        self.0.borrow_mut().ear.store(cycle, reg, value);
        self.track(|t| t.store(cycle, reg, value));
    }

    fn reset(&mut self, cycle: u64) {
        self.0.borrow_mut().ear.reset(cycle);
        self.track(|t| t.reset(cycle));
    }

    fn queue(&mut self, cycle: u64, block: &[u8]) {
        self.track(|t| t.queue(cycle, block));
    }

    fn file(&mut self, cycle: u64, file: Box<dyn Read>, size: u64) {
        self.track(|t| t.file(cycle, file, size));
    }
}
