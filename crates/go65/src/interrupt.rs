use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use signal_hook::consts::SIGINT;
use signal_hook::flag;

/// Ctrl+C: it asks a running program to stop. While none runs, it ends the
/// process as always.
pub struct Interrupt {
    idle: Arc<AtomicBool>,
    asked: Arc<AtomicBool>,
}

impl Interrupt {
    /// Takes over SIGINT, for as long as the process lives.
    pub fn new() -> io::Result<Self> {
        let interrupt = Interrupt {
            idle: Arc::new(AtomicBool::new(true)),
            asked: Arc::default(),
        };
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
}
