//! The machine: processor, aux banks, devices and ROM. It is the Rust version
//! of the Go package `internal/computer` (ADR 0133, 0137), and `make parity`
//! compares the two.

pub mod bank;
mod devices;
pub mod filedev;
pub mod mm;
pub mod rtc;
pub mod sound;
pub mod stdio;
pub mod timer;

use std::sync::LazyLock;

use go65_assemble::{Error, assemble};
use go65_cpu::{Core, Cpu, Outcome, RunOptions, Stop};
use go65_text::{Bank, init_font, init_palette};
use go65_video::Video;

pub use devices::Devices;

pub const RDKEY: u16 = 0xfd0c;
/// Where RDKEY reads the key latch, after its standard-input check (ADR 0068).
/// The host pauses here for a key.
pub const KEY_WAIT: u16 = 0xfd11;
pub const YIELD: u16 = 0xf7f0;
pub const HOST_LIMIT: u64 = 16_777_216;

/// The zero-page byte the monitor and shell store a host request in before they
/// call YIELD (ADR 0063). It is not VIDMOD ($28).
pub const REQ_BYTE: usize = 0x93;
/// The zero-page byte that holds a key, with bit 7 set.
pub const KEY_LATCH: usize = 0x27;

/// The ROM routine that sounds the power-on beep (ADR 0114, ADR 0121).
pub const POWER_BEEP: u16 = 0xefb0;

/// Memory after the ROM sources are assembled, built once because every
/// computer would otherwise assemble them again.
static ROM: LazyLock<Result<Box<Bank>, Error>> = LazyLock::new(|| assemble_rom(&go65_rom::ALL));

fn assemble_rom(sources: &[&str]) -> Result<Box<Bank>, Error> {
    let mut c = Cpu::new();
    for source in sources {
        assemble(&mut c, source.as_bytes())?;
    }
    Ok(c.core.memory)
}

pub struct Computer {
    /// The processor. Its bus holds the devices.
    pub cpu: Cpu<Devices>,
    pub video: Video,
}

/// Sees the processor.
pub type Tracer<'a> = dyn FnMut(&mut Cpu<Devices>) + 'a;

/// How a hosted run goes. A limit of 0 is `HOST_LIMIT`.
#[derive(Default)]
pub struct HostedOptions<'a> {
    pub limit: u64,
    /// When not 0, gives a `Stop::Slice` after that many instructions, so long
    /// firmware work (a large D listing) can go on across calls instead of
    /// reaching the limit.
    pub slice: u64,
    /// Gives a `Stop::Halt` each time the program halts on the timer, so the
    /// host can pace it (ADR 0113).
    pub halts: bool,
    /// Sees the processor before each instruction.
    pub trace: Option<&'a mut Tracer<'a>>,
    /// Gives the next key when the program waits for one.
    pub read_key: Option<&'a mut dyn FnMut() -> Option<u8>>,
}

impl HostedOptions<'_> {
    /// Options with an instruction limit.
    pub fn limit(limit: u64) -> Self {
        HostedOptions {
            limit,
            ..Self::default()
        }
    }
}

impl Computer {
    pub fn new() -> Result<Self, Error> {
        let rom = ROM.as_ref().map_err(Clone::clone)?;
        let mut cpu = Cpu::with_bus(Devices::new());
        cpu.core.memory.copy_from_slice(&rom[..]);
        init_palette(cpu.bus.text_mut());
        init_font(cpu.bus.text_mut());
        Ok(Computer {
            cpu,
            video: Video::new(),
        })
    }

    /// Runs from the program counter until a return to `resume`, a pause for a
    /// key that nobody gives, a host request, or another stop.
    pub fn run_hosted(&mut self, resume: u16, options: &mut HostedOptions) -> Outcome {
        loop {
            let result = hosted(&mut self.cpu, options, |cpu, run| {
                cpu.run_from_memory(resume, run)
            });
            let core = &mut self.cpu.core;
            let waits = result.stop == Stop::Pause && core.pc == KEY_WAIT;
            let key = match &mut options.read_key {
                Some(read_key) if waits && core.memory[KEY_LATCH] == 0 => read_key(),
                _ => None,
            };
            if !fill_key(core, key) {
                return result;
            }
        }
    }

    /// Calls the routine at `addr` with the pauses of a hosted run.
    pub fn call(&mut self, addr: u16, options: &mut HostedOptions) -> Outcome {
        call_routine(&mut self.cpu, addr, options)
    }

    /// Silences the voices and puts the sound registers back to their power-on
    /// values.
    pub fn reset_sound(&mut self) {
        self.cpu.bus.sound.reset(&self.cpu.core);
    }

    /// Runs the ROM's power-on beep. The processor's registers and cycle count
    /// are left as they were, so a session starts as before, and so are the
    /// sound registers.
    pub fn beep(&mut self) {
        let c = &self.cpu.core;
        let registers = (c.a, c.x, c.y, c.s, c.pc, c.cycles);
        let flags = (c.n, c.v, c.d, c.i, c.z, c.c);
        let options = RunOptions {
            limit: HOST_LIMIT,
            ..RunOptions::default()
        };
        self.cpu.call_from_memory(POWER_BEEP, options);
        self.reset_sound();
        let c = &mut self.cpu.core;
        (c.a, c.x, c.y, c.s, c.pc, c.cycles) = registers;
        (c.n, c.v, c.d, c.i, c.z, c.c) = flags;
    }

    /// Loads as the processor does.
    pub fn load(&mut self, addr: u16) -> u8 {
        self.cpu.load(addr)
    }

    /// Stores as the processor does.
    pub fn store(&mut self, addr: u16, value: u8) {
        self.cpu.store(addr, value);
    }
}

/// `Computer::call` for a device that has only the processor.
pub fn call_routine(cpu: &mut Cpu<Devices>, addr: u16, options: &mut HostedOptions) -> Outcome {
    hosted(cpu, options, |cpu, run| cpu.call_from_memory(addr, run))
}

fn hosted(
    cpu: &mut Cpu<Devices>,
    options: &mut HostedOptions,
    run: impl FnOnce(&mut Cpu<Devices>, RunOptions<Devices>) -> Outcome,
) -> Outcome {
    let trace = &mut options.trace;
    let mut pause = |cpu: &mut Cpu<Devices>| {
        if let Some(trace) = trace {
            trace(cpu);
        }
        host_pause(&cpu.core)
    };
    let limit = match options.limit {
        0 => HOST_LIMIT,
        limit => limit,
    };
    let settings = RunOptions {
        limit,
        slice: options.slice,
        halts: options.halts,
        break_when: None,
        pause_when: Some(&mut pause),
    };
    run(cpu, settings)
}

/// Reports whether a program waits for the host: for a key, or with a request.
pub fn host_pause(core: &Core) -> bool {
    match core.pc {
        KEY_WAIT => core.memory[KEY_LATCH] == 0,
        YIELD => core.memory[REQ_BYTE] != 0,
        _ => false,
    }
}

/// Puts a key into the latch, and reports whether there was one.
pub fn fill_key(core: &mut Core, key: Option<u8>) -> bool {
    if let Some(key) = key {
        core.memory[KEY_LATCH] = key | 0x80;
    }
    key.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bad_rom_source_is_an_error() {
        let err = assemble_rom(&["NOP\n", "BAD\n"]).unwrap_err();
        assert_eq!(err.to_string(), "unknown mnemonic: BAD");
    }
}
