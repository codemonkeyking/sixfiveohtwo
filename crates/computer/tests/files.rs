mod common;

use std::cell::{Cell, RefCell};
use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::rc::Rc;

use common::*;
use six_computer::bank::{HIGH_RD_ON, HIGH_WRT_ON};
use six_computer::filedev::*;
use six_computer::sound::*;
use six_computer::{Computer, Devices};
use six_cpu::Cpu;
use six_sound::*;
use six_soundtest::Ear;

/// A file that counts how often it was closed.
struct Watched(Cursor<Vec<u8>>, Rc<Cell<u32>>);

impl Read for Watched {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        self.0.read(out)
    }
}

impl Seek for Watched {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.0.seek(to)
    }
}

impl Drop for Watched {
    fn drop(&mut self) {
        self.1.set(self.1.get() + 1);
    }
}

/// A root that records what the port asks of it. Handle 2 is open.
#[derive(Clone, Default)]
struct Fake(Rc<RefCell<State>>);

#[derive(Default)]
struct State {
    data: Vec<u8>,
    wrote: Vec<u8>,
    calls: Vec<String>,
    listed: bool,
    fails: Option<Errno>,
    /// What handle 2 hands over.
    take: Option<(Watched, u64)>,
}

impl Fake {
    fn note(&self, call: &str, args: &[&[u8]]) -> Result<(), Errno> {
        let mut s = self.0.borrow_mut();
        let args = args.join(&b' ');
        s.calls
            .push(format!("{call} {}", String::from_utf8_lossy(&args)));
        s.fails.map_or(Ok(()), Err)
    }

    /// Puts a file where `take` finds it, and returns the count of its closes.
    fn offer(&self, data: Vec<u8>, left: u64) -> Rc<Cell<u32>> {
        let closed = Rc::new(Cell::new(0));
        let file = Watched(Cursor::new(data), Rc::clone(&closed));
        self.0.borrow_mut().take = Some((file, left));
        closed
    }
}

impl FileDev for Fake {
    fn open(&mut self, path: &[u8], mode: u8) -> Result<(u8, FileInfo), Errno> {
        self.note(&format!("open {mode}"), &[path])?;
        let info = FileInfo {
            dir: path == b"dir",
            size: 0x010203,
            ..FileInfo::default()
        };
        Ok((2, info))
    }

    fn read(&mut self, _: &mut Cpu<Devices>, _: u8, buf: &mut [u8]) -> Result<usize, Errno> {
        let mut s = self.0.borrow_mut();
        let n = buf.len().min(s.data.len());
        buf[..n].copy_from_slice(&s.data[..n]);
        s.data.drain(..n);
        Ok(n)
    }

    fn write(&mut self, _: &mut Cpu<Devices>, _: u8, data: &[u8]) -> Result<(), Errno> {
        self.0.borrow_mut().wrote.extend(data);
        Ok(())
    }

    fn seek(&mut self, handle: u8, at: u32) -> Result<(), Errno> {
        self.note(&format!("seek {handle} {at}"), &[])
    }

    fn close(&mut self, handle: u8) -> Result<(), Errno> {
        self.note(&format!("close {handle}"), &[])
    }

    fn close_all(&mut self) {
        self.note("closeall", &[]).unwrap();
    }

    fn read_dir(&mut self, _: u8) -> Result<Option<FileInfo>, Errno> {
        let mut s = self.0.borrow_mut();
        let info = FileInfo {
            name: b"a.txt".to_vec(),
            size: 7,
            ..FileInfo::default()
        };
        Ok((!std::mem::replace(&mut s.listed, true)).then_some(info))
    }

    fn chdir(&mut self, path: &[u8]) -> Result<(), Errno> {
        self.note("cd", &[path])
    }

    fn mkdir(&mut self, path: &[u8]) -> Result<(), Errno> {
        self.note("mkdir", &[path])
    }

    fn cwd(&self) -> Vec<u8> {
        b"/work".to_vec()
    }

    fn remove(&mut self, path: &[u8]) -> Result<(), Errno> {
        self.note("rm", &[path])
    }

    fn rename(&mut self, from: &[u8], to: &[u8]) -> Result<(), Errno> {
        self.note("mv", &[from, to])
    }

    fn stat(&mut self, _: &[u8]) -> Result<FileInfo, Errno> {
        Ok(FileInfo {
            size: 5,
            mtime: 0x01020304,
            ..FileInfo::default()
        })
    }

    fn take(&mut self, handle: u8) -> Result<(Box<dyn SoundFile>, u64), Errno> {
        let mut s = self.0.borrow_mut();
        let (file, left) = s.take.take_if(|_| handle == 2).ok_or(9)?;
        Ok((Box::new(file), left))
    }
}

fn with_files() -> (Computer, Fake) {
    let fake = Fake::default();
    let mut m = machine();
    m.cpu.bus.set_file_dev(Some(Box::new(fake.clone())));
    (m, fake)
}

/// Runs a command and returns the errno.
fn run(m: &mut Computer, cmd: u8, path: usize, buf: usize, count: usize) -> u8 {
    store_word(m, FILE_PATH, path);
    store_word(m, FILE_BUF, buf);
    store_word(m, FILE_CNT, count);
    m.store(FILE_CMD, cmd);
    m.load(FILE_ERR)
}

fn count(m: &mut Computer) -> u16 {
    u16::from_le_bytes([m.load(FILE_CNT), m.load(FILE_CNT + 1)])
}

#[test]
fn without_a_root_and_unknown_commands() {
    let mut m = machine();
    assert_eq!(run(&mut m, F_OPEN, 0x300, 0x400, 0), 38);
    assert_eq!(m.load(FILE_CMD), 0);
    let (mut m, _) = with_files();
    assert_eq!(run(&mut m, 99, 0x300, 0x400, 0), 22);
}

#[test]
fn open_reports_the_entry() {
    let (mut m, fake) = with_files();
    poke(&mut m, 0x300, b"dir\0");
    m.store(FILE_MODE, 1);
    assert_eq!(run(&mut m, F_OPEN, 0x300, 0x400, 0), 0);
    let results = [FILE_HAND, FILE_DIR, FILE_SIZE, FILE_SIZE + 1, FILE_SIZE + 2];
    assert_eq!(results.map(|a| m.load(a)), [2, 0x80, 3, 2, 1]);
    assert_eq!(fake.0.borrow().calls, ["open 1 dir"]);
    fake.0.borrow_mut().fails = Some(2);
    assert_eq!(
        (run(&mut m, F_OPEN, 0x300, 0x400, 0), m.load(FILE_HAND)),
        (2, 2)
    );
    poke(&mut m, 0x300, &[b'x'; 300]); // no NUL ends it
    fake.0.borrow_mut().fails = None;
    assert_eq!(run(&mut m, F_OPEN, 0x300, 0x400, 0), 2);
    assert_eq!(fake.0.borrow().calls.len(), 2);
}

#[test]
fn read_moves_a_block_and_spares_rom() {
    let (mut m, fake) = with_files();
    fake.0.borrow_mut().data = (0..300).map(|i| (i + 1) as u8).collect();
    assert_eq!(run(&mut m, F_READ, 0, 0x2000, 1000), 0);
    assert_eq!(count(&mut m), 256);
    assert_eq!(
        (peek(&m, 0x2000), peek(&m, 0x20fe), peek(&m, 0x20ff)),
        (1, 255, 0)
    );
    run(&mut m, F_READ, 0, 0x2000, 256);
    assert_eq!(count(&mut m), 44);
    let before = m.cpu.core.memory.clone();
    fake.0.borrow_mut().data = vec![!before[0xf000], 0xbb];
    run(&mut m, F_READ, 0, 0xf000, 256);
    assert!(m.cpu.core.memory == before);
}

#[test]
fn write_close_and_close_all() {
    let (mut m, fake) = with_files();
    poke(&mut m, 0x500, b"hello");
    m.store(FILE_HAND, 2);
    assert_eq!(run(&mut m, F_WRITE, 0, 0x500, 5), 0);
    assert_eq!(fake.0.borrow().wrote, b"hello");
    run(&mut m, F_WRITE, 0, 0x500, 1000);
    assert_eq!(fake.0.borrow().wrote.len(), 5 + 256);
    assert_eq!(run(&mut m, F_CLOSE, 0, 0, 0), 0);
    assert_eq!(run(&mut m, F_CLOSE_ALL, 0, 0, 0), 0);
    assert_eq!(fake.0.borrow().calls, ["close 2 ", "closeall "]);
}

#[test]
fn directories() {
    let (mut m, _) = with_files();
    run(&mut m, F_READ_DIR, 0, 0x600, 0);
    assert_eq!(m.cpu.core.memory[0x600..0x606], *b"a.txt\0");
    assert_eq!((count(&mut m), m.load(FILE_SIZE)), (5, 7));
    run(&mut m, F_READ_DIR, 0, 0x600, 0);
    assert_eq!(count(&mut m), 0);
    run(&mut m, F_GETCWD, 0, 0x700, 0);
    assert_eq!(m.cpu.core.memory[0x700..0x706], *b"/work\0");
}

#[test]
fn commands_with_paths() {
    let (mut m, fake) = with_files();
    poke(&mut m, 0x300, b"a\0");
    poke(&mut m, 0x400, b"b\0");
    for cmd in [F_CHDIR, F_MKDIR, F_REMOVE, F_RENAME] {
        assert_eq!(run(&mut m, cmd, 0x300, 0x400, 0), 0);
    }
    let want = ["cd a", "mkdir a", "rm a", "mv a b"];
    assert_eq!(fake.0.borrow().calls, want);
    assert_eq!(run(&mut m, F_STAT, 0x300, 0x500, 0), 0);
    assert_eq!(m.cpu.core.memory[0x500..0x504], [4, 3, 2, 1]);
    assert_eq!(m.load(FILE_SIZE), 5);
    for (at, cmd) in [(0x400, F_RENAME), (0x300, F_CHDIR)] {
        poke(&mut m, at, &[b'x'; 256]);
        assert_eq!(run(&mut m, cmd, 0x300, 0x400, 0), 2);
    }
    assert_eq!(fake.0.borrow().calls, want);
}

#[test]
fn seek_takes_three_bytes() {
    let (mut m, fake) = with_files();
    m.store(FILE_HAND, 2);
    for (i, b) in (0..).zip([0x56, 0x34, 0x12]) {
        m.store(FILE_SIZE + i, b);
    }
    assert_eq!(run(&mut m, F_SEEK, 0, 0, 0), 0);
    assert_eq!(fake.0.borrow().calls, ["seek 2 1193046 "]);
    fake.0.borrow_mut().fails = Some(29);
    assert_eq!(run(&mut m, F_SEEK, 0, 0, 0), 29);
}

/// Keeps what the sound device tells. A reset has register $FF.
#[derive(Clone, Default)]
struct Heard(Rc<RefCell<HeardState>>);

#[derive(Default)]
struct HeardState {
    stores: Vec<(u64, u8, u8)>,
    block: Vec<u8>,
    file: Option<(Box<dyn Read>, u64)>,
}

impl SoundSink for Heard {
    fn store(&mut self, cycle: u64, reg: u8, value: u8) {
        self.0.borrow_mut().stores.push((cycle, reg, value));
    }

    fn reset(&mut self, cycle: u64) {
        self.0.borrow_mut().stores.push((cycle, 0xff, 0));
    }

    fn queue(&mut self, _: u64, block: &[u8]) {
        self.0.borrow_mut().block = block.to_vec();
    }

    fn file(&mut self, _: u64, file: Box<dyn Read>, size: u64) {
        self.0.borrow_mut().file = Some((file, size));
    }
}

fn listen(m: &mut Computer) -> Heard {
    let heard = Heard::default();
    m.cpu.bus.set_sound(Some(Box::new(heard.clone())));
    heard
}

#[test]
fn sound_registers_read_back() {
    let mut m = machine();
    let start = power_on();
    for (addr, want) in (SND_CTL..=SND_LAST).zip(start) {
        assert_eq!(m.load(addr), want, "${addr:04X}");
    }
    let before = m.cpu.core.memory.clone();
    for addr in SND_CTL..=SND_LAST {
        let reg = (addr - SND_CTL) as u8;
        m.store(addr, 0xff); // no command
        assert_eq!(m.load(addr), mask(reg), "${addr:04X}");
    }
    assert!(m.cpu.core.memory == before);
}

#[test]
fn the_sink_hears_stores_at_their_cycle() {
    let mut m = machine();
    let heard = listen(&mut m);
    let mut at = |cycle, addr, value| {
        m.cpu.core.cycles = cycle;
        m.store(addr, value);
    };
    at(100, 0x0923, 9);
    at(200, snd(REG_VOLUME), 0xf7);
    at(200, 0x0906, 1); // unused
    at(300, SND_CTL, 0x41);
    at(300, SND_CTL, 0x41); // the same again is heard too
    m.cpu.core.cycles = 900;
    m.reset_sound();
    let want = [
        (100, 0x23, 9),
        (200, 0x30, 7),
        (300, 0, 0x41),
        (300, 0, 0x41),
        (900, 0xff, 0),
    ];
    assert_eq!(heard.0.borrow().stores, want);
    let regs: Vec<u8> = (SND_CTL..=SND_LAST).map(|addr| m.load(addr)).collect();
    assert_eq!(regs, power_on());
}

/// An ear that the test can look at.
struct Listener(Rc<RefCell<Ear>>);

impl SoundSink for Listener {
    fn store(&mut self, cycle: u64, reg: u8, value: u8) {
        self.0.borrow_mut().store(cycle, reg, value);
    }

    fn reset(&mut self, cycle: u64) {
        self.0.borrow_mut().reset(cycle);
    }

    fn queue(&mut self, _: u64, _: &[u8]) {}

    fn file(&mut self, _: u64, _: Box<dyn Read>, _: u64) {}
}

/// The beep is the Apple //e bell: period 1092 for 6 jiffies.
#[test]
fn a_beep_leaves_the_processor_as_it_was() {
    let mut m = machine();
    let ear = Rc::new(RefCell::new(Ear::new()));
    m.cpu
        .bus
        .set_sound(Some(Box::new(Listener(Rc::clone(&ear)))));
    let c = &mut m.cpu.core;
    (c.a, c.x, c.y, c.s, c.pc, c.cycles) = (1, 2, 3, 0xf0, 0xf000, 77);
    (c.c, c.z) = (true, true);
    let before = c.clone();
    m.beep();
    let c = &m.cpu.core;
    assert_eq!(
        (c.a, c.x, c.y, c.s, c.pc, c.cycles),
        (1, 2, 3, 0xf0, 0xf000, 77)
    );
    assert_eq!(c.pack(), before.pack());
    let ear = ear.borrow();
    assert_eq!((ear.notes[0].len(), ear.on), (1, [false; 3]));
    let note = ear.notes[0][0];
    let held = note.end - note.start;
    assert!(note.period == 1092 && (6 * 17050..=6 * 17050 + 100).contains(&held));
    assert_eq!(m.load(snd(REG_PERIOD)), 0);
}

trait Pack {
    fn pack(&self) -> [bool; 6];
}

impl Pack for six_cpu::Core {
    fn pack(&self) -> [bool; 6] {
        [self.n, self.v, self.d, self.i, self.z, self.c]
    }
}

#[test]
fn a_renderer_can_listen() {
    let mut m = machine();
    let r = Renderer::new(1_023_000, 0, Vec::new());
    m.cpu.bus.set_sound(Some(Box::new(r)));
    put_block(&mut m, 0x3000, 3);
    m.store(SMP_CMD, SAMPLE_CLEAR);
    m.reset_sound();
}

/// Queues `n` bytes at `addr` and returns the command's result.
fn put_block(m: &mut Computer, addr: usize, n: usize) -> u8 {
    store_word(m, SMP_PTR, addr);
    store_word(m, SMP_LEN, n);
    m.store(SMP_CMD, SAMPLE_PUT);
    m.load(SMP_CMD)
}

fn left(m: &mut Computer) -> u16 {
    let low = m.load(SMP_LEFT);
    u16::from_le_bytes([low, m.load(SMP_LEFT + 1)])
}

fn busy(m: &mut Computer) -> bool {
    m.load(SMP_CTL) & 0x80 != 0
}

#[test]
fn files_and_samples_reach_the_ram_under_the_rom() {
    let (mut m, fake) = with_files();
    fake.0.borrow_mut().data = b"abc".to_vec();
    m.store(HIGH_WRT_ON, 0);
    assert_eq!(run(&mut m, F_READ, 0x300, 0xf000, 3), 0);
    assert_eq!(run(&mut m, F_WRITE, 0x300, 0xf000, 1), 0);
    assert_ne!(fake.0.borrow().wrote, b"a"); // the ROM
    fake.0.borrow_mut().wrote.clear();
    m.store(HIGH_RD_ON, 0);
    assert_eq!(run(&mut m, F_WRITE, 0x300, 0xf000, 3), 0);
    assert_eq!(fake.0.borrow().wrote, b"abc");
    let heard = listen(&mut m);
    assert_eq!(put_block(&mut m, 0xf000, 3), 0);
    assert_eq!(heard.0.borrow().block, b"abc");
}

/// Plays 8-bit mono at 100 cycles a sample.
fn start_samples(m: &mut Computer) {
    store_word(m, SMP_PER, 100 * 256);
    m.store(SMP_CTL, 1);
}

#[test]
fn blocks_queue_until_the_device_is_full() {
    let mut m = machine();
    let heard = listen(&mut m);
    poke(&mut m, 0x3000, &[1, 2, 3]);
    page(&mut m, 1)[0x1000] = 99;
    m.store(0x0803, 0); // the window does not matter
    assert_eq!((put_block(&mut m, 0x3000, 3), left(&mut m)), (0, 3));
    assert_eq!(
        (heard.0.borrow().block.clone(), m.cpu.core.cycles),
        (vec![1, 2, 3], 0)
    );
    assert_eq!((put_block(&mut m, 0x3000, 7997), left(&mut m)), (0, 8000));
    assert_eq!((put_block(&mut m, 0x3000, 256), left(&mut m)), (0xff, 8000));
    assert_eq!((put_block(&mut m, 0x3000, 192), left(&mut m)), (0, 8192));
    assert!(busy(&mut m));
    m.store(SMP_CMD, 9);
    assert_eq!((m.load(SMP_CMD), left(&mut m)), (0xff, 8192));
    m.store(SMP_CMD, SAMPLE_CLEAR);
    assert_eq!((m.load(SMP_CMD), left(&mut m), busy(&mut m)), (0, 0, false));
    let last = heard.0.borrow().stores.last().copied();
    assert_eq!(last, Some((0, REG_SAMPLE_COMMAND, SAMPLE_CLEAR)));
}

#[test]
fn samples_run_out_while_nobody_listens() {
    let mut m = machine();
    put_block(&mut m, 0x3000, 600);
    start_samples(&mut m);
    for (at, want) in [
        (0, 600),
        (99, 600),
        (100, 599),
        (8800, 512),
        (8801, 512),
        (8900, 511),
        (59_999, 1),
        (60_000, 0),
    ] {
        m.cpu.core.cycles = at;
        assert_eq!((left(&mut m), busy(&mut m)), (want, want > 0), "at {at}");
    }
    put_block(&mut m, 0x3000, 256);
    let low = m.load(SMP_LEFT);
    m.cpu.core.cycles += 100; // $0100 becomes $00FF
    assert_eq!((low, m.load(SMP_LEFT + 1)), (0, 1));
    m.reset_sound();
    assert_eq!((left(&mut m), m.load(SMP_CTL)), (0, 0));
}

/// Hands handle `h` over, to play `size` bytes of it.
fn hand_over(m: &mut Computer, h: u8, size: usize) -> u8 {
    m.store(SMP_HAND, h);
    store_word(m, SMP_SIZE, size);
    store_word(m, SMP_SIZE + 2, size >> 16);
    m.store(SMP_CMD, SAMPLE_FILE);
    m.load(SMP_CMD)
}

#[test]
fn the_device_takes_a_file() {
    assert_eq!(hand_over(&mut machine(), 2, 10), 0xff); // no root
    let (mut m, fake) = with_files();
    let heard = listen(&mut m);
    let closed = fake.offer(vec![0; 10], 10);
    start_samples(&mut m);
    put_block(&mut m, 0x3000, 100);
    assert_eq!((hand_over(&mut m, 1, 10), left(&mut m)), (0xff, 100));
    assert_eq!(hand_over(&mut m, 2, 1 << 30), 0);
    assert_eq!((busy(&mut m), left(&mut m), closed.get()), (true, 0, 0));
    assert_eq!(heard.0.borrow().file.as_ref().unwrap().1, 10);
    assert_eq!(put_block(&mut m, 0x3000, 1), 0xff); // beside a file
    m.cpu.core.cycles = 999;
    assert!(busy(&mut m));
    m.cpu.core.cycles = 1000;
    assert!(!busy(&mut m));
    assert_eq!(put_block(&mut m, 0x3000, 1), 0);
    // The program can ask for less than the file holds.
    fake.offer(vec![0; 10], 10);
    hand_over(&mut m, 2, 4);
    assert_eq!(heard.0.borrow().file.as_ref().unwrap().1, 4);
    assert_eq!(closed.get(), 1); // the listener let go of the first
}

#[test]
fn a_file_nobody_hears_is_closed_and_still_lasts() {
    let (mut m, fake) = with_files();
    let closed = fake.offer(vec![0; 10], 10);
    start_samples(&mut m);
    hand_over(&mut m, 2, 10);
    assert_eq!(closed.get(), 1);
    m.cpu.core.cycles = 999;
    assert!(busy(&mut m));
}

fn testdata(name: &str) -> Vec<u8> {
    std::fs::read(repository().join("crates/sound/testdata").join(name)).unwrap()
}

fn play_mp3(m: &mut Computer, h: u8) -> u8 {
    m.store(SMP_HAND, h);
    m.store(SMP_CMD, SAMPLE_MP3);
    m.load(SMP_CMD)
}

#[test]
fn the_device_plays_an_mp3() {
    for (name, period, samples) in [
        ("mono16000.mp3", 16368, 30 * 576),
        ("mono22050.mp3", 11877, 41 * 576),
        ("mono24000.mp3", 10912, 44 * 576),
        ("mono32000.mp3", 8184, 29 * 1152),
        ("mono44100.mp3", 5938, 40 * 1152),
        ("mono48000.mp3", 5456, 43 * 1152),
        ("vbr44100.mp3", 5938, 41 * 1152),
    ] {
        let (mut m, fake) = with_files();
        let heard = listen(&mut m);
        fake.offer(testdata(name), 5); // the size is not asked
        assert_eq!((play_mp3(&mut m, 2), m.cpu.core.cycles), (0, 0), "{name}");
        let per = u16::from_le_bytes([m.load(SMP_PER), m.load(SMP_PER + 1)]);
        assert_eq!(
            (m.load(SMP_CTL), per, left(&mut m)),
            (0x87, period, 0),
            "{name}"
        );
        assert_eq!(put_block(&mut m, 0x3000, 1), 0xff);
        assert_eq!(heard.0.borrow().file.as_ref().unwrap().1, samples * 4);
        let stores = heard.0.borrow().stores.clone();
        let [low, high] = period.to_le_bytes();
        for store in [(0, 0x40, 7), (0, 0x42, low), (0, 0x43, high)] {
            assert!(stores.contains(&store), "{name}: {store:?}");
        }
        let over = (samples * u64::from(period)).div_ceil(256);
        m.cpu.core.cycles = over - 1;
        assert!(busy(&mut m), "{name}: over early");
        m.cpu.core.cycles = over;
        assert!(!busy(&mut m), "{name}: not over");
    }
}

#[test]
fn a_refused_mp3_changes_nothing() {
    assert_eq!(play_mp3(&mut machine(), 2), 0xff); // no root
    let (mut m, fake) = with_files();
    start_samples(&mut m);
    fake.offer(vec![0; 1000], 1000);
    hand_over(&mut m, 2, 1000);
    let closed = fake.offer(b"Not a sound, but long enough.".to_vec(), 0);
    for h in [1, 2] {
        assert_eq!((play_mp3(&mut m, h), busy(&mut m)), (0xff, true));
        assert_eq!((m.load(SMP_CTL), m.load(SMP_PER + 1)), (0x81, 100));
    }
    assert_eq!(closed.get(), 1);
    m.cpu.core.cycles += 1000 * 100;
    assert!(!busy(&mut m));
}

#[test]
fn the_include_file_names_the_sound() {
    let voices = ["", "2", "3"].into_iter().zip([0x0900, 0x0910, 0x0920]);
    let mut names: Vec<(String, u16)> = Vec::new();
    for (n, base) in voices {
        for (name, reg) in ["CTL", "DUTY", "PER", "PER", "AD", "SR"].iter().zip(0..) {
            let high = if reg == 3 { "H" } else { "" };
            names.push((format!("SND{name}{n}{high}"), base + reg));
        }
    }
    for (name, addr) in [
        ("SNDVOL", snd(REG_VOLUME)),
        ("SNDFLT", snd(REG_FILTER)),
        ("SNDCUT", snd(REG_CUTOFF)),
        ("SNDCUTH", snd(REG_CUTOFF_H)),
        ("SNDRES", snd(REG_RESONANT)),
        ("SNDROOM", snd(REG_ROOM)),
        ("SMPVOL", snd(REG_SAMPLE_VOLUME)),
        ("SMPPER", SMP_PER),
        ("SMPPERH", SMP_PER + 1),
        ("SMPPTR", SMP_PTR),
        ("SMPPTRH", SMP_PTR + 1),
        ("SMPLEN", SMP_LEN),
        ("SMPLENH", SMP_LEN + 1),
        ("SMPHND", SMP_HAND),
        ("SMPSIZE", SMP_SIZE),
    ] {
        names.push((name.into(), addr));
    }
    let value = |i: usize| (i % 15 + 1) as u8;
    let mut source = String::new();
    for (i, (name, _)) in names.iter().enumerate() {
        source += &format!("  LDA #{}\n  STA {name}\n", value(i));
    }
    let mut m = run_timed(&(source + "  BRK\n"));
    for (i, (name, addr)) in names.iter().enumerate() {
        assert_eq!(m.load(*addr), value(i), "{name}");
    }
}

#[test]
fn the_include_file_names_the_sound_bits() {
    let bits = [
        ("SNDGATE", GATE),
        ("SNDSYNC", SYNC),
        ("SNDRING", RING),
        ("SNDTEST", TEST),
        ("SNDTRI", TRIANGLE),
        ("SNDSAW", SAWTOOTH),
        ("SNDPUL", PULSE),
        ("SNDNOI", NOISE),
        ("SNDON", PULSE | GATE),
        ("SNDLOW", LOW_PASS),
        ("SNDBAND", BAND_PASS),
        ("SNDHIGH", HIGH_PASS),
        ("SNDMUTE3", MUTE_3),
        ("SNDSMP", FILTER_SAMPLES),
        ("SMPRUN", SAMPLE_RUN),
        ("SMP16", SAMPLE_16),
        ("SMPSTER", SAMPLE_STEREO),
        ("SMPBUSY", SAMPLE_BUSY),
        ("SMPPUT", SAMPLE_PUT),
        ("SMPCLR", SAMPLE_CLEAR),
        ("SMPFILE", SAMPLE_FILE),
        ("SMPMP3", SAMPLE_MP3),
    ];
    let mut source = String::new();
    for (i, (name, _)) in bits.iter().enumerate() {
        source += &format!("  LDA #{name}\n  STA $3000+{i}\n");
    }
    let m = run_timed(&(source + "  BRK\n"));
    for (i, (name, want)) in bits.iter().enumerate() {
        assert_eq!(peek(&m, 0x3000 + i), *want, "{name}");
    }
    let m = run_timed(
        "
  LDA #SMPRUN
  STA SMPCTL
  LDA #3
  STA SMPLEN
  LDA #SMPPUT
  STA SMPCMD
  LDA SMPLEFT
  LDX SMPLEFTH
  BRK
",
    );
    assert_eq!((m.cpu.core.a, m.cpu.core.x), (3, 0));
}
