use std::cell::RefCell;
use std::rc::Rc;

use six_computer::bank::{HIRES_1, HIRES_2};
use six_computer::dcc::Dcc;
use six_computer::rtc::LocalTime;
use six_computer::serial::Line;
use six_computer::timer::TMR_CTL;
use six_computer::{Computer, Devices, HostedOptions, KEY_LATCH, REQ_BYTE};
use six_cpu::{Core, Cpu, Outcome, Stop};

use crate::disc::Port;
use crate::ear::Listener;
use crate::{Disc, Ears, IMAGE_FILE, JIFFY, Recording, bin, image};

/// Where a program returns to.
const CALLER: u16 = 0x0700;
/// The request with which the shell closes a program's files as it ends.
const CLOSE_FILES: u8 = 16;

/// When the shows run unless a test says otherwise. The songs' order comes from
/// the time.
pub const EVENING: LocalTime = LocalTime {
    year: 2026,
    month: 12,
    day: 24,
    hour: 18,
    minute: 30,
    second: 0,
};

/// Some seconds after the evening began.
pub fn after(seconds: u32) -> LocalTime {
    LocalTime {
        minute: EVENING.minute + (seconds / 60) as u8,
        second: (seconds % 60) as u8,
        ..EVENING
    }
}

/// Sees the processor before a store to an absolute address, with the address
/// and the value.
pub type Watch = Box<dyn FnMut(&mut Cpu<Devices>, u16, u8)>;

/// Runs a program by its frames, without a shell.
pub struct Show {
    pub m: Computer,
    pub ears: Rc<RefCell<Ears>>,
    pub disc: Rc<RefCell<Disc>>,
    pub start: u64,
    pub result: Outcome,
    pub watch: Option<Watch>,
}

/// The address and value of the absolute store at the program counter.
fn store_at(core: &Core) -> Option<(u16, u8)> {
    let at = |n: u16| core.memory[usize::from(core.pc.wrapping_add(n))];
    let value = match at(0) {
        0x8c => core.y,
        0x8d => core.a,
        0x8e => core.x,
        _ => return None,
    };
    Some((u16::from_le_bytes([at(1), at(2)]), value))
}

impl Show {
    /// A program of examples/bin, on its evening.
    pub fn new(name: &str) -> Self {
        Show::image(&image(&bin(name)), EVENING, Disc::default())
    }

    /// A program of examples/bin that is recorded.
    pub fn recorded(name: &str) -> Self {
        let image = image(&bin(name));
        Show::prepared(
            &image,
            EVENING,
            Disc::default(),
            "",
            |_| {},
            |ears, start| {
                ears.all = Some(Recording::new(start));
                ears.melody = Some(Recording::new(start));
                ears.bass = Some(Recording::new(start));
            },
        )
    }

    /// Starts a program from its load image.
    pub fn image(image: &[u8], at: LocalTime, disc: Disc) -> Self {
        Show::with_args(image, at, disc, "")
    }

    /// The same with the text after the command's name.
    pub fn with_args(image: &[u8], at: LocalTime, disc: Disc, args: &str) -> Self {
        Show::prepared(image, at, disc, args, |_| {}, |_, _| {})
    }

    /// The same with a track at the DCC port.
    pub fn on_track(image: &[u8], disc: Disc, args: &str, line: Box<dyn Line>) -> Self {
        let attach = |port: Dcc| port.attach(Some(line));
        Show::prepared(image, EVENING, disc, args, attach, |_, _| {})
    }

    /// The same with a LocoNet there.
    pub fn on_loconet(image: &[u8], disc: Disc, args: &str, line: Box<dyn Line>) -> Self {
        let attach = |port: Dcc| port.attach_loconet(line);
        Show::prepared(image, EVENING, disc, args, attach, |_, _| {})
    }

    fn prepared(
        image: &[u8],
        at: LocalTime,
        mut disc: Disc,
        args: &str,
        attach: impl FnOnce(Dcc),
        prepare: impl FnOnce(&mut Ears, u64),
    ) -> Self {
        let mut m = Computer::new();
        m.cpu.bus.set_now(move || at);
        attach(m.cpu.bus.dcc());
        let mut ears = Ears::default();
        let core = &mut m.cpu.core;
        prepare(&mut ears, core.cycles);
        // As the shell leaves them, with ARGPTR.
        core.memory[0x0600..0x0600 + args.len()].copy_from_slice(args.as_bytes());
        core.memory[0xae..0xb0].copy_from_slice(&[0x00, 0x06]);
        let main = match image {
            // It has segments (ADR 0108).
            [0xff, 0xff, _, _, low, high, _, _, rest @ ..] => {
                let path = [IMAGE_FILE.as_bytes(), &[0]].concat();
                // As the loader leaves it.
                core.memory[0x0400..0x0400 + path.len()].copy_from_slice(&path);
                disc.image = Some(image.to_vec());
                &rest[..usize::from(u16::from_le_bytes([*low, *high]))]
            }
            _ => &image[2..],
        };
        core.memory[0x0a00..0x0a00 + main.len()].copy_from_slice(main);
        core.pc = CALLER;
        let start = core.cycles;
        let (ears, disc) = (Rc::new(RefCell::new(ears)), Rc::new(RefCell::new(disc)));
        m.cpu.bus.set_sound(Some(Box::new(Listener(ears.clone()))));
        m.cpu.bus.set_file_dev(Some(Box::new(Port(disc.clone()))));
        let mut options = HostedOptions {
            halts: true,
            ..HostedOptions::default()
        };
        let result = m.call(0x0a00, &mut options);
        Show {
            m,
            ears,
            disc,
            start,
            result,
            watch: None,
        }
    }

    pub fn cycles(&self) -> u64 {
        self.m.cpu.core.cycles
    }

    pub fn memory(&self, addr: usize) -> u8 {
        self.m.cpu.core.memory[addr]
    }

    pub fn load(&mut self, addr: u16) -> u8 {
        self.m.load(addr)
    }

    pub fn press(&mut self, key: u8) {
        self.m.cpu.core.memory[KEY_LATCH] = key | 0x80;
    }

    /// Runs to the next stop.
    pub fn step(&mut self) {
        let watched = self.watch.is_some();
        let watch = &mut self.watch;
        let mut trace = |cpu: &mut Cpu<Devices>| {
            if let Some(watch) = watch
                && let Some((addr, value)) = store_at(&cpu.core)
            {
                watch(cpu, addr, value);
            }
        };
        let mut options = HostedOptions {
            halts: true,
            ..HostedOptions::default()
        };
        if watched {
            options.trace = Some(&mut trace);
        }
        self.result = self.m.run_hosted(CALLER, &mut options);
    }

    /// Runs to the next frame. The result is false when the program returned.
    pub fn frame(&mut self) -> bool {
        loop {
            let request = &mut self.m.cpu.core.memory[REQ_BYTE];
            match self.result.stop {
                Stop::Halt | Stop::Brk => {}
                Stop::Pause if *request == CLOSE_FILES => *request = 0,
                Stop::Rts => return false,
                stop => panic!("stopped at ${:04X}: {stop}", self.m.cpu.core.pc),
            }
            self.step();
            if self.result.stop == Stop::Brk {
                return true;
            }
        }
    }

    pub fn frames(&mut self, n: u32) {
        for _ in 0..n {
            assert!(self.frame(), "the program ended");
        }
    }

    /// Runs until the program returns.
    pub fn finish(&mut self) {
        while self.frame() {}
    }

    /// Runs to the first frame of the show, when the timer runs.
    pub fn ready(&mut self) {
        while self.result.stop != Stop::Brk || self.load(TMR_CTL) == 0 {
            assert!(self.frame(), "ended before its first frame");
        }
    }

    /// Page 1 of the bitmap.
    pub fn page(&self) -> &[u8] {
        &self.m.cpu.bus.bank(HIRES_1).unwrap()[..64000]
    }

    /// Checks that nothing was written where the shell keeps its parts and its
    /// lines in the text bank, from $DE00 up to the font.
    pub fn left_the_shell_alone(&self) {
        let bank = &self.m.cpu.bus.text()[0xde00..0xf800];
        let at = bank.iter().position(|&b| b != 0);
        assert_eq!(at.map(|at| format!("${:04X}", 0xde00 + at)), None);
    }

    pub fn page_2(&self) -> &[u8] {
        &self.m.cpu.bus.bank(HIRES_2).unwrap()[..64000]
    }

    /// The characters of the text page.
    pub fn text(&self) -> String {
        let page = &self.m.cpu.bus.text()[0x0400..0x0b80];
        page.iter().map(|&b| char::from(b)).collect()
    }

    /// A palette slot's color.
    pub fn color(&self, slot: u8) -> [u8; 4] {
        let at = 0x1300 + 4 * usize::from(slot);
        self.m.cpu.bus.text()[at..at + 4].try_into().unwrap()
    }

    /// The sum of a slot's red, green and blue.
    pub fn level(&self, slot: u8) -> u32 {
        self.color(slot)[..3].iter().map(|&v| u32::from(v)).sum()
    }

    /// Whether a voice is on.
    pub fn sounds(&self, voice: usize) -> bool {
        self.ears.borrow().notes.on[voice]
    }

    /// Presses a key in the middle of a note, and checks that the program ends
    /// at once and leaves nothing on.
    pub fn quits(mut self) {
        self.ready();
        loop {
            let ears = self.ears.borrow();
            let first = ears.notes.notes[0]
                .first()
                .map_or(u64::MAX, |note| note.start);
            if ears.notes.on[0] && self.cycles().saturating_sub(first) >= 5 * JIFFY {
                break;
            }
            drop(ears);
            assert!(self.frame(), "ended early");
        }
        self.ends_at_a_key();
        assert!(!self.sounds(0) && !self.sounds(1), "sound left on");
    }

    pub fn ends_at_a_key(&mut self) {
        let pressed = self.cycles();
        self.press(b'x');
        while self.frame() {
            assert!(self.cycles() - pressed <= 2 * JIFFY, "it goes on");
        }
        assert!(self.cycles() - pressed <= 2 * JIFFY);
        self.left_the_shell_alone();
        assert_eq!(
            (
                self.load(TMR_CTL),
                self.memory(KEY_LATCH),
                self.memory(0x28)
            ),
            (0, 0, 0)
        );
    }
}
