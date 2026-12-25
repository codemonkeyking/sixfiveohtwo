//! The real-time pace of the processor. It is the Rust version of the Go
//! package `internal/clock`.

use std::fmt;
use std::thread;
use std::time::{Duration, Instant};

pub const DEFAULT_HZ: i64 = 1_023_000;

/// How far behind real time a program may fall and still catch up. It has to
/// stay under the speaker's spare queue (200 ms): a program that catches up
/// further fills the queue and then runs in bursts, one for each block of
/// samples the sound device takes. It must not be much less either: a stall
/// that is dropped is never put back into the queue, so a few of them empty it
/// and break the sound.
pub const MAX_LAG: Duration = Duration::from_millis(180);

/// A clock rate that is not above zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidRate(pub i64);

impl fmt::Display for InvalidRate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid clock rate: {}", self.0)
    }
}

impl std::error::Error for InvalidRate {}

pub struct Clock {
    hz: i64,
    sleep: Box<dyn FnMut(Duration)>,
    start: Instant,
    base: u64,
}

impl Clock {
    pub fn new() -> Self {
        Self::with_sleep(thread::sleep)
    }

    /// A clock that waits by calling `sleep`.
    pub fn with_sleep(sleep: impl FnMut(Duration) + 'static) -> Self {
        Clock {
            hz: DEFAULT_HZ,
            sleep: Box::new(sleep),
            start: Instant::now(),
            base: 0,
        }
    }

    pub fn hz(&self) -> i64 {
        self.hz
    }

    pub fn set_hz(&mut self, hz: i64) -> Result<(), InvalidRate> {
        if hz <= 0 {
            return Err(InvalidRate(hz));
        }
        self.hz = hz;
        Ok(())
    }

    pub fn start(&mut self, cycles: u64) {
        self.base = cycles;
        self.start = Instant::now();
    }

    /// Sleeps until real time reaches `cycles`. A program that is late runs on
    /// without waiting until it catches up, unless it is more than `MAX_LAG`
    /// late: then it goes on at the normal pace from here, as it does when the
    /// cycles went back to before the start.
    pub fn sync(&mut self, cycles: u64) {
        let Some(elapsed) = cycles.checked_sub(self.base) else {
            self.start(cycles);
            return;
        };
        let nanos = elapsed as f64 / self.hz as f64 * 1e9;
        let want = Duration::from_nanos(nanos as u64);
        let got = self.start.elapsed();
        if let Some(early) = want.checked_sub(got).filter(|d| !d.is_zero()) {
            (self.sleep)(early);
        } else if got - want > MAX_LAG {
            self.start(cycles);
        }
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}
