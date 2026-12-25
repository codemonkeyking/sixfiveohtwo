use go65_cpu::{Bus, Core};
use go65_text::Bank;

use crate::bank::*;
use crate::filedev::{FILE_BASE, FILE_LAST, FileDev, Files};
use crate::mm::{MM_BASE, MM_LAST, MM_PAL, MM_ROWS, MemoryManager};
use crate::rtc::{Clock, LocalTime, RTC_LAST, RTC_SNAP};
use crate::sound::{SND_CTL, SND_LAST, SoundDevice, SoundSink};
use crate::stdio::{Port, STD_GET, STD_STAT, StdIo};
use crate::timer::{TMR_CTL, TMR_LAST, Timer};

/// All that is behind the processor's addresses but main memory: the aux banks,
/// the switches and the devices.
pub struct Devices {
    pub(crate) banks: [Box<Bank>; 3],
    pub(crate) mapper: Mapper,
    pub(crate) mm: MemoryManager,
    pub(crate) files: Files,
    pub(crate) sound: SoundDevice,
    timer: Timer,
    stdio: Port,
    clock: Clock,
    picture: u64,
}

impl Devices {
    pub(crate) fn new() -> Self {
        Devices {
            banks: [(); 3].map(|()| Box::new([0; 0x10000])),
            mapper: Mapper::new(),
            mm: MemoryManager::default(),
            files: Files::default(),
            sound: SoundDevice::new(),
            timer: Timer::default(),
            stdio: Port::default(),
            clock: Clock::new(),
            picture: 0,
        }
    }

    /// A number that goes up when a store or a memory-manager command changes
    /// the text page, the palette, a hires page or the display mode. Whoever
    /// draws the screen keeps the number it drew.
    pub fn picture(&self) -> u64 {
        self.picture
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
            FILE_BASE..=FILE_LAST => self.files.store(core, addr, value),
            _ => {}
        }
    }
}

impl Bus for Devices {
    fn load(&mut self, core: &mut Core, addr: u16) -> u8 {
        if let IO_BASE..=IO_LAST = addr {
            return self.io_load(core, addr);
        }
        let window = self.window_load(addr);
        window.unwrap_or(core.memory[usize::from(addr)])
    }

    fn store(&mut self, core: &mut Core, addr: u16, value: u8) {
        match addr {
            IO_BASE..=IO_LAST => self.io_store(core, addr, value),
            ROM_BASE.. => {}
            _ if self.window_store(addr, value) => {}
            _ => core.memory[usize::from(addr)] = value,
        }
        if self.video_store(addr) {
            self.picture_changed();
        }
    }

    fn irq(&mut self, core: &mut Core) -> bool {
        self.timer.irq(core)
    }
}
