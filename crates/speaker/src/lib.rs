//! Plays samples on the default output of the host (ADR 0114). The output opens
//! at the first tone. It is the Rust version of the Go package
//! `internal/sound/speaker` (ADR 0140).

mod convert;
mod output;

use std::any::Any;
use std::collections::VecDeque;
use std::io::{self, Write};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use go65_sound::{Output, RATE};

pub use convert::Converter;

/// The samples that wait before a writer blocks: 400 ms.
pub const QUEUE: usize = RATE as usize * 2 / 5;
/// The silence before a new sound, in which a late frame is made up for: 200
/// ms.
pub const LEAD: usize = RATE as usize / 5;
/// The silence that is still played after a tone: 1 s.
pub const HOLD: usize = RATE as usize;
/// How long an output may take no samples.
const STALL: Duration = Duration::from_secs(1);

#[derive(Default)]
struct Waiting {
    samples: VecDeque<i16>,
    /// How often the output took samples.
    reads: u64,
}

#[derive(Default)]
struct Queue {
    waiting: Mutex<Waiting>,
    read: Condvar,
}

impl Queue {
    fn lock(&self) -> MutexGuard<'_, Waiting> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes the samples that there is room for, and gives the others back.
    fn fill<'a>(&self, samples: &'a [i16]) -> &'a [i16] {
        let queue = &mut self.lock().samples;
        let room = QUEUE.saturating_sub(queue.len()).min(samples.len());
        let (now, later) = samples.split_at(room);
        queue.extend(now);
        later
    }

    fn is_empty(&self) -> bool {
        self.lock().samples.is_empty()
    }

    /// Waits until the output takes samples. False means that it stopped.
    fn wait(&self, stall: Duration) -> bool {
        let waiting = self.lock();
        let reads = waiting.reads;
        let woken = self
            .read
            .wait_timeout_while(waiting, stall, |waiting| waiting.reads == reads);
        !woken.unwrap_or_else(PoisonError::into_inner).1.timed_out()
    }
}

/// Where an output takes its samples.
#[derive(Clone)]
pub struct Feed(Arc<Queue>);

impl Feed {
    /// Fills `out`, with silence after the last sample that is there.
    pub fn read(&self, out: &mut [i16]) {
        let mut waiting = self.0.lock();
        let n = out.len().min(waiting.samples.len());
        for (to, sample) in out.iter_mut().zip(waiting.samples.drain(..n)) {
            *to = sample;
        }
        out[n..].fill(0);
        waiting.reads += 1;
        self.0.read.notify_all();
    }

    /// The samples that wait.
    pub fn waiting(&self) -> usize {
        self.0.lock().samples.len()
    }
}

/// Starts an output that reads from the feed until what is returned is dropped.
pub type Open = Box<dyn FnMut(Feed) -> Result<Box<dyn Any>, String>>;

/// Writing blocks while the queue is full, which keeps a program that never
/// waits in step with what is heard. Dropping it plays what is queued.
pub struct Speaker {
    open: Open,
    stall: Duration,
    warn: Box<dyn Write>,
    queue: Arc<Queue>,
    output: Option<Box<dyn Any>>,
    failed: bool,
    /// Silent samples that are still worth playing.
    hold: usize,
    /// The last samples written held sound.
    loud: bool,
    gaps: usize,
}

impl Speaker {
    /// The host's default output. If it fails, `warn` is told once.
    pub fn new(warn: impl Write + 'static) -> Self {
        Self::with_output(warn, STALL, Box::new(output::open))
    }

    /// An output that counts as failed when it takes no samples for so long.
    pub fn with_output(warn: impl Write + 'static, stall: Duration, open: Open) -> Self {
        Speaker {
            open,
            stall,
            warn: Box::new(warn),
            queue: Arc::default(),
            output: None,
            failed: false,
            hold: 0,
            loud: false,
            gaps: 0,
        }
    }

    /// How often the queue ran empty in the middle of a sound, which is heard
    /// as a break.
    pub fn gaps(&self) -> usize {
        self.gaps
    }

    fn fail(&mut self, reason: &str) {
        self.failed = true;
        // Nobody can be told that the warning failed.
        let _ = writeln!(self.warn, "go65: no sound: {reason}");
    }

    /// Queues the whole lead before a new sound, also when a stall in the
    /// silence before it left less than that in the queue.
    fn start_sound(&mut self, silent: bool) {
        let mut waiting = self.queue.lock();
        let gap = self.loud && waiting.samples.is_empty();
        if !silent && (gap || !self.loud) && waiting.samples.len() < LEAD {
            waiting.samples.resize(LEAD, 0);
            self.gaps += usize::from(gap);
        }
        self.loud = !silent;
    }

    fn wait(&mut self) -> bool {
        let read = self.queue.wait(self.stall);
        if !read {
            self.fail("the device stopped taking samples");
        }
        read
    }
}

impl Output for Speaker {
    /// Queues samples. Silence opens nothing, and only the first second of it
    /// after a tone is played, so a quiet program is never slowed.
    fn write_samples(&mut self, mut samples: &[i16]) -> io::Result<()> {
        if self.failed {
            return Ok(());
        }
        let silent = samples.iter().all(|&sample| sample == 0);
        if silent {
            samples = &samples[..samples.len().min(self.hold)];
            self.hold -= samples.len();
        } else {
            self.hold = HOLD;
        }
        if samples.is_empty() {
            return Ok(());
        }
        if self.output.is_none() {
            match (self.open)(Feed(self.queue.clone())) {
                Ok(output) => self.output = Some(output),
                Err(reason) => {
                    self.fail(&reason);
                    return Ok(());
                }
            }
        }
        self.start_sound(silent);
        while !samples.is_empty() {
            samples = self.queue.fill(samples);
            if !samples.is_empty() && !self.wait() {
                break;
            }
        }
        Ok(())
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        if self.output.is_none() {
            return;
        }
        while !self.failed && !self.queue.is_empty() && self.wait() {}
    }
}
