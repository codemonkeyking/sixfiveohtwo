//! Sound files, played from the root (ADR 0122, ADR 0126).

mod common;

use std::cell::RefCell;
use std::io::{self, Read};
use std::rc::Rc;

use common::*;
use go65_computer::Computer;
use go65_computer::filedev::*;
use go65_computer::sound::*;
use go65_cpu::{RunOptions, Stop};
use go65_monitor::Options;
use go65_osfs::HANDLES;
use go65_sound::*;
use go65_soundtest::{WavFile, chunk};
use go65_testroot::repository;

const WAV_PLAY: u16 = 0xea73;
const WAV_STOP: u16 = 0xea76;

/// Keeps the samples of a run.
#[derive(Clone)]
struct Recorder {
    renderer: Rc<RefCell<Renderer>>,
    samples: Rc<RefCell<Vec<i16>>>,
}

struct Samples(Rc<RefCell<Vec<i16>>>);

impl Output for Samples {
    fn write_samples(&mut self, samples: &[i16]) -> io::Result<()> {
        self.0.borrow_mut().extend(samples);
        Ok(())
    }
}

impl SoundSink for Recorder {
    fn store(&mut self, cycle: u64, reg: u8, value: u8) {
        self.renderer.borrow_mut().store(cycle, reg, value);
    }

    fn reset(&mut self, cycle: u64) {
        self.renderer.borrow_mut().reset(cycle);
    }

    fn queue(&mut self, cycle: u64, block: &[u8]) {
        self.renderer.borrow_mut().queue(cycle, block);
    }

    fn file(&mut self, cycle: u64, file: Box<dyn Read>, size: u64) {
        self.renderer.borrow_mut().file(cycle, file, size);
    }
}

fn record(m: &mut Computer) -> Recorder {
    let samples = Rc::<RefCell<Vec<i16>>>::default();
    let outputs: Vec<Box<dyn Output>> = vec![Box::new(Samples(samples.clone()))];
    let renderer = Renderer::new(HERTZ, m.cpu.core.cycles, outputs);
    let recorder = Recorder {
        renderer: Rc::new(RefCell::new(renderer)),
        samples,
    };
    m.cpu.bus.set_sound(Some(Box::new(recorder.clone())));
    recorder
}

impl Recorder {
    /// The sound up to now that has not been taken.
    fn take(&self, m: &Computer) -> Vec<i16> {
        self.renderer.borrow_mut().advance(m.cpu.core.cycles);
        self.samples.take()
    }

    /// Lets cycles go by with no program running, and gives their sound.
    fn pass(&self, m: &mut Computer, cycles: u64) -> Vec<i16> {
        self.take(m);
        m.cpu.core.cycles += cycles;
        self.take(m)
    }
}

fn top(samples: &[i16]) -> i32 {
    samples
        .iter()
        .map(|&s| i32::from(s).abs())
        .max()
        .unwrap_or(0)
}

fn waves(samples: &[i16]) -> usize {
    samples.windows(2).filter(|w| w[0] <= 0 && w[1] > 0).count()
}

/// Calls a kernal entry and gives its cycles.
fn call(m: &mut Computer, entry: u16) -> u64 {
    let before = m.cpu.core.cycles;
    let options = RunOptions {
        limit: 10_000_000,
        ..RunOptions::default()
    };
    assert_eq!(m.cpu.call_from_memory(entry, options).stop, Stop::Rts);
    m.cpu.core.cycles - before
}

const PATH_AT: u16 = 0x3000;

fn put_path(m: &mut Computer, path: &str) {
    let at = usize::from(PATH_AT);
    let memory = &mut m.cpu.core.memory;
    memory[at..at + path.len()].copy_from_slice(path.as_bytes());
    memory[at + path.len()] = 0;
}

fn play(m: &mut Computer, path: &str) -> u64 {
    put_path(m, path);
    m.cpu.core.memory[0x0e..0x10].copy_from_slice(&PATH_AT.to_le_bytes());
    call(m, WAV_PLAY)
}

/// Carry and A after a call: whether it was refused, and why.
fn refusal(m: &Computer) -> Option<u8> {
    m.cpu.core.c.then_some(m.cpu.core.a)
}

fn sampling(m: &mut Computer) -> bool {
    m.load(SMP_CTL) & SAMPLE_BUSY != 0
}

/// Opens files until there is no handle left.
fn free_handles(m: &mut Computer) -> usize {
    put_path(m, "/");
    let [low, high] = PATH_AT.to_le_bytes();
    for (addr, value) in [(FILE_PATH, low), (FILE_PATH + 1, high), (FILE_MODE, 0)] {
        m.store(addr, value);
    }
    let mut n = 0;
    while n < 10 {
        m.store(FILE_CMD, F_OPEN);
        if m.load(FILE_ERR) != 0 {
            break;
        }
        n += 1;
    }
    m.store(FILE_CMD, F_CLOSE_ALL);
    n
}

/// A session whose root has a.wav, and whose stack is not at its top.
fn with_file(body: &[u8]) -> Session {
    let mut s = os(&[("a.wav", body)]);
    s.h.computer.cpu.core.s = 0xf0;
    s
}

/// Plays a.wav for about a second of `per_second` waves, and checks the rest of
/// the machine.
#[track_caller]
fn assert_plays(name: &str, body: &[u8], per_second: f64, plain: bool) {
    let mut s = with_file(body);
    let m = &mut s.h.computer;
    let r = record(m);
    let zero = m.cpu.core.memory[0x10..0x100].to_vec();
    let cycles = play(m, "a.wav");
    assert_eq!(refusal(m), None, "{name}");
    assert!(!plain || cycles <= 5000, "{name} took {cycles} cycles");
    assert!(
        m.cpu.core.memory[0x10..0x100] == zero,
        "{name} changed zero page"
    );
    assert_eq!(free_handles(m), HANDLES, "{name}");
    r.pass(m, HERTZ / 10);
    let got = r.pass(m, HERTZ * 8 / 10);
    let (n, want) = (waves(&got) as f64, per_second * 0.8);
    assert!((n - want).abs() <= 2.0, "{name}: {n} waves, want {want}");
    assert!(
        top(&got) > 14_000 && sampling(m),
        "{name}: peak {}",
        top(&got)
    );
    r.pass(m, HERTZ / 4);
    let quiet = r.pass(m, HERTZ / 10);
    assert!(!sampling(m) && top(&quiet) == 0, "{name} goes on");
}

#[test]
fn formats() {
    let file = |rate, bits, channels| WavFile {
        rate,
        bits,
        channels,
        ..WavFile::default()
    };
    let after = |before| WavFile {
        before,
        ..file(11025, 8, 1)
    };
    for (name, file) in [
        ("16-bit", file(44100, 16, 1)),
        ("16-bit stereo", file(44100, 16, 2)),
        ("8-bit 11025", file(11025, 8, 1)),
        ("8-bit stereo 22050", file(22050, 8, 2)),
        ("16-bit 4000", file(4000, 16, 1)),
        ("odd chunk", after(chunk("LIST", b"INFO!"))),
        ("even chunk", after(chunk("LIST", &[0; 254]))),
        ("long chunk", after(chunk("id3 ", &[0; 70001]))),
    ] {
        let plain = file.before.is_empty();
        let rate = file.rate;
        assert_plays(name, &file.tone(440.0, 1.0, rate).bytes(), 440.0, plain);
    }
}

fn mp3(name: &str) -> Vec<u8> {
    std::fs::read(repository().join("internal/sound/testdata").join(name)).unwrap()
}

/// The name does not say what is in the file.
#[test]
fn mp3_files() {
    for name in [
        "mono16000",
        "mono22050",
        "stereo44100",
        "mono48000",
        "vbr44100",
        "tags44100",
    ] {
        assert_plays(name, &mp3(&format!("{name}.mp3")), 1000.0, true);
    }
}

#[test]
fn refusals() {
    let plain = WavFile::default().tone(440.0, 1.0, 100);
    let whole = plain.bytes();
    let with = |change: fn(&mut WavFile)| {
        let mut file = plain.clone();
        change(&mut file);
        file.bytes()
    };
    let in_wav = WavFile {
        format: 0x55,
        data: mp3("mono44100.mp3"),
        ..WavFile::default()
    };
    let files = [
        (
            "text",
            b"just some notes, long enough to be a header\n".to_vec(),
        ),
        ("empty", Vec::new()),
        ("24-bit", with(|w| w.bits = 24)),
        ("12-bit", with(|w| w.bits = 12)),
        ("float", with(|w| (w.format, w.bits) = (3, 32))),
        ("3channels", with(|w| w.channels = 3)),
        ("48000", with(|w| w.rate = 48000)),
        ("44101", with(|w| w.rate = 44101)),
        ("3999", with(|w| w.rate = 3999)),
        ("109636", with(|w| w.rate = 65536 + 44100)),
        ("nodata", whole[..36].to_vec()),
        ("nofmt", [&whole[..12], &whole[36..]].concat()),
        ("notwave", [&whole[..8], b"AVI ", &whole[12..]].concat()),
        ("cut", whole[..30].to_vec()),
        ("tiny", mp3("mono44100.mp3")[..11].to_vec()),
        ("11025.mp3", mp3("mono11025.mp3")),
        ("layer2", mp3("layer2.mp3")),
        ("mp3inwav", in_wav.bytes()),
        ("dir/", Vec::new()),
    ];
    let mut s = os(&files.each_ref().map(|(name, body)| (*name, &body[..])));
    let m = &mut s.h.computer;
    m.cpu.core.s = 0xf0;
    let invalid = files[..18].iter().map(|(name, _)| (*name, 22));
    for (name, want) in invalid.chain([("none", 2), ("dir", 21), ("/dev/zero", 22)]) {
        // What played before plays on.
        m.store(SMP_CTL, SAMPLE_RUN | SAMPLE_STEREO);
        m.store(SMP_PER + 1, 0x12);
        play(m, name);
        assert_eq!(refusal(m), Some(want), "{name}");
        assert_eq!((m.load(SMP_CTL), m.load(SMP_PER + 1)), (5, 0x12), "{name}");
        assert_eq!(free_handles(m), HANDLES, "{name}");
    }
    let mut bare = Computer::new().unwrap();
    play(&mut bare, "a.wav");
    assert_eq!(refusal(&bare), Some(38));
}

#[test]
fn periods_follow_the_rate() {
    for rate in [4000, 8000, 11025, 22050, 44100] {
        let file = WavFile {
            rate,
            bits: 8,
            ..WavFile::default()
        };
        let mut s = with_file(&file.tone(440.0, 1.0, 100).bytes());
        let m = &mut s.h.computer;
        play(m, "a.wav");
        let got = f64::from(u16::from_le_bytes([m.load(SMP_PER), m.load(SMP_PER + 1)]));
        let want = HERTZ as f64 * 256.0 / f64::from(rate);
        assert!(
            (got / want - 1.0).abs() <= 0.0002,
            "{rate} Hz: {got}, want {want}"
        );
    }
}

#[test]
fn a_file_ends_with_its_data() {
    let file = |claim, after| WavFile {
        rate: 11025,
        bits: 8,
        claim,
        after,
        data: vec![0xc0; 1103], // 0.1 s
        ..WavFile::default()
    };
    for (name, file) in [
        (
            "a chunk after the data",
            file(0, chunk("LIST", &[0xff; 500])),
        ),
        ("a short file", file(100_000, Vec::new())),
        ("an endless header", file(-1104, Vec::new())), // $FFFFFFFF bytes
    ] {
        let mut s = with_file(&file.bytes());
        let m = &mut s.h.computer;
        let r = record(m);
        play(m, "a.wav");
        let got = r.pass(m, HERTZ / 10 - 2000);
        assert_eq!((top(&got), got.last()), (16384, Some(&16384)), "{name}");
        r.pass(m, 3000);
        assert_eq!(top(&r.pass(m, HERTZ / 10)), 0, "{name}");
        assert!(!sampling(m), "{name}");
    }
}

#[test]
fn stop_and_replace() {
    let long = WavFile::default().tone(440.0, 1.0, 44100).bytes();
    let short = WavFile {
        rate: 11025,
        bits: 8,
        ..WavFile::default()
    };
    let short = short.tone(1000.0, 0.5, 1103).bytes();
    let mut s = os(&[("long.wav", long), ("short.wav", short)]);
    let m = &mut s.h.computer;
    m.cpu.core.s = 0xf0;
    let r = record(m);
    call(m, WAV_STOP); // nothing plays
    play(m, "long.wav");
    r.pass(m, HERTZ / 10);
    play(m, "short.wav");
    let got = r.pass(m, HERTZ / 10 - 3000);
    assert!((95..=101).contains(&waves(&got)) && top(&got) <= 17000);
    play(m, "long.wav");
    r.pass(m, HERTZ / 10);
    for _ in 0..2 {
        call(m, WAV_STOP);
        r.pass(m, 100);
        let got = r.pass(m, HERTZ / 10);
        assert!(!sampling(m) && top(&got) == 0);
    }
}

/// Plays a.wav and goes on.
const PLAY: &str = ".include \"@INC@/kernal.asm\"\n* = $0A00\n  LDA #<name\n  STA TXTPTR\n  LDA #>name\n  STA TXTPTRH\n  JSR KWAVPLAY\n";
const NAME: &str = "  RTS\nname:\n  .text \"a.wav\"\n  .byte 0\n";

/// A program that computes all the time does not disturb the file.
#[test]
fn a_file_plays_beside_a_busy_program() {
    let work = "  LDY #4\nouter:\n  LDX #0\n  STX $40\n  STX $41\ninner:\n  INC $40\n  BNE inner\n  INC $41\n  BNE inner\n  DEY\n  BNE outer\n";
    let program = format!("{PLAY}{work}{NAME}").into_bytes();
    let file = WavFile {
        channels: 2,
        ..WavFile::default()
    };
    let file = file.tone(440.0, 1.0, 44100).bytes();
    let mut s = os(&[("a.wav", file), ("bin/busy.asm", program)]);
    let r = record(&mut s.h.computer);
    s.enter("busy");
    let got = r.take(&s.h.computer);
    let from = got.iter().position(|&v| v != 0).unwrap();
    let got = &got[from..];
    assert!(got.len() >= 44100, "{} samples", got.len());
    for (i, part) in got[..44000].chunks(1000).enumerate() {
        // About ten waves each.
        let (n, peak) = (waves(part), top(part));
        assert!(
            (9..=11).contains(&n) && peak >= 32000,
            "part {i}: {n} waves, peak {peak}"
        );
    }
}

/// An animation runs the same with a file playing as without.
#[test]
fn a_file_does_not_disturb_an_animation() {
    let work = "  LDA #$9A\n  STA TMRPER\n  LDA #$42\n  STA TMRPERH\n  LDA #TMRRUN\n  STA TMRCTL\n  LDA #50\n  STA $40\nframe:\n  STA TMRHALT\n  STA TMRSTAT\n  LDA $40\n  STA BITX\n  LDA #0\n  STA BITXH\n  LDY $40\n  LDA $40\n  JSR KHPLOT\n  DEC $40\n  BNE frame\n";
    let program = format!("{PLAY}{work}{NAME}").into_bytes();
    let file = WavFile {
        channels: 2,
        ..WavFile::default()
    };
    let file = file.tone(440.0, 1.0, 44100).bytes();
    let run = |body: &[u8]| {
        let frames = Rc::new(RefCell::new(Vec::new()));
        let log = frames.clone();
        let options = Options {
            frame: Some(Box::new(move |m: &Computer| {
                if m.cpu.core.memory[0x40] != 0 {
                    log.borrow_mut().push(m.cpu.core.cycles);
                }
            })),
            ..Options::default()
        };
        let files = [("a.wav", body), ("bin/anim.asm", &program[..])];
        let mut s = os_with(&files, options);
        s.poke(0x40, &[0]);
        let r = record(&mut s.h.computer);
        s.enter("anim");
        let frames: Vec<u64> = frames.take().into_iter().filter(|&at| at > 0).collect();
        let since: Vec<u64> = frames.iter().map(|at| at - frames[0]).collect();
        (since, s.bank(2).to_vec(), r.take(&s.h.computer))
    };
    let (with, page, heard) = run(&file);
    let (without, plain, _) = run(b"not a wav file");
    assert!(with.len() >= 50, "{} frames", with.len());
    assert_eq!(with, without);
    assert!(page == plain, "the pictures differ");
    assert!(top(&heard) >= 32000);
    assert!(run(&file).2 == heard, "two recordings differ");
}
