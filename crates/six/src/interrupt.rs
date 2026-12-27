use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use signal_hook::consts::{SIGINT, SIGTERM};
use signal_hook::flag;

/// Ctrl+C: it asks a running program to stop. While none runs, it ends the
/// process as always.
#[derive(Clone)]
pub struct Interrupt {
    idle: Arc<AtomicBool>,
    asked: Arc<AtomicBool>,
}

/// Has SIGINT and SIGTERM end a run with a window at once, and not count as a
/// failure.
pub fn ends_window_runs() {
    for signal in [SIGINT, SIGTERM] {
        // If it cannot be taken over, the signal ends the run as always.
        let _ = flag::register_conditional_shutdown(signal, 0, Arc::new(AtomicBool::new(true)));
    }
}

impl Interrupt {
    /// One that only `ask` raises.
    pub fn quiet() -> Self {
        Interrupt {
            idle: Arc::new(AtomicBool::new(true)),
            asked: Arc::default(),
        }
    }

    /// Takes over SIGINT, for as long as the process lives.
    pub fn new() -> io::Result<Self> {
        let interrupt = Self::quiet();
        flag::register_conditional_default(SIGINT, interrupt.idle.clone())?;
        flag::register(SIGINT, interrupt.asked.clone())?;
        Ok(interrupt)
    }

    pub fn program_runs(&self, runs: bool) {
        self.idle.store(!runs, Ordering::SeqCst);
        if !runs {
            self.asked.store(false, Ordering::SeqCst);
        }
    }

    /// Asks the program that runs to stop, and reports whether there is one.
    pub fn ask(&self) -> bool {
        let runs = !self.idle.load(Ordering::SeqCst);
        if runs {
            self.asked.store(true, Ordering::SeqCst);
        }
        runs
    }

    /// Reports an interrupt that `take` will report.
    pub fn is_asked(&self) -> bool {
        self.asked.load(Ordering::SeqCst)
    }

    /// Reports an interrupt once.
    pub fn take(&self) -> bool {
        self.asked.swap(false, Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use signal_hook::low_level::raise;

    #[test]
    fn an_interrupt_is_for_the_program_that_runs() {
        let interrupt = Interrupt::new().unwrap();
        interrupt.program_runs(true);
        assert!(!interrupt.take());
        raise(SIGINT).unwrap();
        assert!(interrupt.take() && !interrupt.take());
        raise(SIGINT).unwrap();
        interrupt.program_runs(false);
        assert!(!interrupt.take());
    }

    #[test]
    fn a_window_can_ask_only_while_a_program_runs() {
        let interrupt = Interrupt::quiet();
        assert!(!interrupt.ask() && !interrupt.take());
        interrupt.program_runs(true);
        assert!(!interrupt.is_asked() && interrupt.ask() && interrupt.is_asked());
        assert!(interrupt.take() && !interrupt.take() && !interrupt.is_asked());
        assert!(interrupt.ask());
        interrupt.program_runs(false);
        assert!(!interrupt.take() && !interrupt.ask());
    }
}
