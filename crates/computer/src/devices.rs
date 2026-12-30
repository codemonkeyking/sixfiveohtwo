use six_cpu::{Bus, Core, Cpu};
use six_text::Bank;

use crate::bank::*;
use crate::dcc::{DCC_LAST, DCC_STAT, Dcc};
use crate::filedev::{FILE_BASE, FILE_CMD, FILE_LAST, FileDev, Files, run_command};
use crate::mm::{MM_BASE, MM_LAST, MM_PAL, MM_ROWS, MemoryManager};
use crate::pad::{JOY_STK, PAD_LAST, Pad, Port as PadPort};
use crate::rtc::{Clock, LocalTime, RTC_LAST, RTC_SNAP};
use crate::serial::{SER_DATA, SER_LAST, Serial};
use crate::sound::{SND_CTL, SND_LAST, SoundDevice, SoundSink};
use crate::stdio::{Port, STD_GET, STD_STAT, StdIo};
use crate::timer::{TMR_CTL, TMR_LAST, Timer};

/// All that is behind the processor's addresses but main memory: the aux banks,
/// the switches and the devices.
pub struct Devices {
    pub(crate) banks: [Box<Bank>; 3],
    /// The RAM under the ROM.
    pub(crate) high: Box<HighRam>,
    pub(crate) mapper: Mapper,
    pub(crate) mm: MemoryManager,
    pub(crate) files: Files,
    pub(crate) sound: SoundDevice,
    timer: Timer,
    stdio: Port,
    clock: Clock,
    pad: PadPort,
    serial: Serial,
    dcc: Dcc,
    picture: u64,
    lost: u64,
}

/// The timer and the switches of a program that waits in the monitor.
pub struct Suspended {
    timer: Timer,
    mapper: Mapper,
}

impl Devices {
    pub(crate) fn new() -> Self {
        Devices {
            banks: [(); 3].map(|()| Box::new([0; 0x10000])),
            high: Box::new([0; 0x3000]),
            mapper: Mapper::new(),
            mm: MemoryManager::default(),
            files: Files::default(),
            sound: SoundDevice::new(),
            timer: Timer::default(),
            stdio: Port::default(),
            clock: Clock::new(),
            pad: PadPort::default(),
            serial: Serial::default(),
            dcc: Dcc::default(),
            picture: 0,
            lost: 0,
        }
    }

    /// A number that goes up when a store or a memory-manager command changes
    /// the text page, the palette, a hires page or the display mode. Whoever
    /// draws the screen keeps the number it drew.
    pub fn picture(&self) -> u64 {
        self.picture
    }

    /// How many stores nothing took: those into ROM and into the free parts of
    /// the I/O page. The firmware makes none (ADR 0064).
    pub fn lost_stores(&self) -> u64 {
        self.lost
    }

    pub(crate) fn picture_changed(&mut self) {
        self.picture += 1;
    }

    /// Connects the listener to the sound device, or none.
    pub fn set_sound(&mut self, sink: Option<Box<dyn SoundSink>>) {
        self.sound.sink = sink;
    }

    /// Wires the file port, or unwires it.
    pub fn set_file_dev(&mut self, host: Option<Box<dyn FileDev>>) {
        self.files.host = host;
    }

    /// Wires the standard-I/O port, or unwires it. Hold is cleared.
    pub fn set_std_io(&mut self, host: Option<Box<dyn StdIo>>) {
        self.stdio.host = host;
        self.stdio.set_hold(false);
    }

    /// Turns the hold bit on or off, as a store to $08A0 does. The OS clears it
    /// before each prompt.
    pub fn set_hold(&mut self, on: bool) {
        self.stdio.set_hold(on);
    }

    /// The hold bit, without asking the port's host.
    pub fn hold(&self) -> bool {
        self.stdio.hold
    }

    /// Reads $08A0.
    pub fn std_status(&self) -> u8 {
        self.stdio.status()
    }

    /// Sets the source of the time.
    pub fn set_now(&mut self, now: impl FnMut() -> LocalTime + 'static) {
        self.clock.now = Box::new(now);
    }

    /// Stops the timer and clears its registers.
    pub fn reset_timer(&mut self) {
        self.timer = Timer::default();
    }

    /// Takes the timer and the switches for loads and stores from a program that
    /// stops for a while, so that the monitor runs as without it.
    pub fn suspend(&mut self) -> Suspended {
        let (bank_sel, page_2) = (self.mapper.bank_sel, self.mapper.page_2);
        let plain = Mapper {
            bank_sel,
            page_2,
            ..Mapper::new()
        };
        Suspended {
            timer: std::mem::take(&mut self.timer),
            mapper: std::mem::replace(&mut self.mapper, plain),
        }
    }

    /// Puts them back.
    pub fn resume(&mut self, program: Suspended) {
        (self.timer, self.mapper) = (program.timer, program.mapper);
    }

    /// Puts them back for a program that stood still while the processor's count
    /// went on, so that its timer has not moved. The screen is drawn again.
    pub fn resume_after(&mut self, mut program: Suspended, cycles: u64) {
        program.timer.delay(cycles);
        self.resume(program);
        self.picture_changed();
    }

    /// The joystick and the mouse, for whoever sees the operator's hands.
    pub fn pad(&self) -> Pad {
        self.pad.pad.clone()
    }

    /// The serial line, for whoever attaches or uses it.
    pub fn serial(&self) -> Serial {
        self.serial.clone()
    }

    /// The port to a model railroad, for whoever attaches its line.
    pub fn dcc(&self) -> Dcc {
        self.dcc.clone()
    }

    /// Forgets what was pressed, and has the keys of the stick typed again.
    pub fn reset_pad(&mut self) {
        self.pad.reset();
    }

    fn io_load(&mut self, core: &Core, addr: u16) -> u8 {
        if let Some(value) = self.switch_load(addr) {
            return value;
        }
        match addr {
            STD_STAT..=STD_GET => self.stdio.load(addr),
            MM_BASE..=MM_LAST | MM_ROWS..=MM_PAL => self.mm.load(addr),
            TMR_CTL..=TMR_LAST => self.timer.load(core, addr),
            SND_CTL..=SND_LAST => self.sound.load(core, addr),
            RTC_SNAP..=RTC_LAST => self.clock.load(addr),
            FILE_BASE..=FILE_LAST => self.files.load(addr),
            JOY_STK..=PAD_LAST => self.pad.load(addr),
            SER_DATA..=SER_LAST => self.serial.load(addr),
            DCC_STAT..=DCC_LAST => self.dcc.load(addr),
            _ => 0,
        }
    }

    fn io_store(&mut self, core: &mut Core, addr: u16, value: u8) {
        if self.switch_store(addr, value) {
            return;
        }
        match addr {
            STD_STAT..=STD_GET => self.stdio.store(addr, value),
            MM_BASE..=MM_LAST | MM_ROWS..=MM_PAL => self.mm_store(core, addr, value),
            TMR_CTL..=TMR_LAST => self.timer.store(core, addr, value),
            SND_CTL..=SND_LAST => self.sound_store(core, addr, value),
            RTC_SNAP..=RTC_LAST => self.clock.store(addr),
            FILE_BASE..=FILE_LAST => self.files.store(addr, value),
            JOY_STK..=PAD_LAST => self.pad.store(addr, value),
            SER_DATA..=SER_LAST => self.serial.store(addr, value),
            DCC_STAT..=DCC_LAST => self.dcc.store(addr, value),
            _ => self.lost += 1,
        }
    }
}

impl Devices {
    /// A load that a switch or a device may answer.
    #[inline(never)]
    fn mapped_load(&mut self, core: &Core, addr: u16) -> u8 {
        if let IO_BASE..=IO_LAST = addr {
            return self.io_load(core, addr);
        }
        let window = self.window_load(addr);
        window.unwrap_or_else(|| self.main_load(core, addr))
    }

    /// A store that a switch, a device or the picture may see.
    #[inline(never)]
    fn mapped_store(cpu: &mut Cpu<Self>, addr: u16, value: u8) {
        let Cpu { core, bus } = &mut *cpu;
        match addr {
            FILE_CMD => run_command(cpu, value),
            IO_BASE..=IO_LAST => bus.io_store(core, addr, value),
            ROM_BASE.. if bus.high_store(addr, value) => {}
            ROM_BASE.. => bus.lost += 1,
            _ if bus.window_store(addr, value) => {}
            _ => core.memory[usize::from(addr)] = value,
        }
        if cpu.bus.video_store(addr) {
            cpu.bus.picture_changed();
        }
    }
}

impl Bus for Devices {
    // Nearly every load and store is one of plain memory. Those are told first,
    // because the processor makes some three for each instruction.
    #[inline]
    fn load(&mut self, core: &mut Core, addr: u16) -> u8 {
        if self.mapper.loads_main() && !in_io_page(addr) {
            return core.memory[usize::from(addr)];
        }
        self.mapped_load(core, addr)
    }

    #[inline]
    fn store(cpu: &mut Cpu<Self>, addr: u16, value: u8) {
        if cpu.bus.mapper.stores_main()
            && addr < ROM_BASE
            && !in_io_page(addr)
            && addr != VIDEO_MODE
        {
            cpu.core.memory[usize::from(addr)] = value;
            return;
        }
        Self::mapped_store(cpu, addr, value);
    }

    fn irq(&mut self, core: &mut Core) -> bool {
        self.timer.irq(core)
    }
}
