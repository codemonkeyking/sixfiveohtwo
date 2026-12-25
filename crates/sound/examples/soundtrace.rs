//! The Rust side of `make parity` for sound (ADR 0136).
//! `internal/parity/soundtrace` does the same in Go, and compares the decoded
//! MP3 samples of the two; see `cputrace` for the rules.
//!
//! ```text
//! soundtrace [-block name] file.mp3 ...
//! soundtrace -pcm dir file.mp3 ...           write what the files decode to
//! ```

use std::cell::RefCell;
use std::fs::{self, File};
use std::io::{self, Cursor, Read};
use std::path::Path;
use std::process::ExitCode;
use std::rc::Rc;
use std::{env, mem};

use go65_sound::*;
use go65_trace::{FNV_BASIS, Line, Random, digest};

const PLAY_BLOCKS: usize = 48;
const PLAY_STEPS: u32 = 300;
const TIMELINE_BLOCKS: u32 = 20;
const TIMELINE_STEPS: u32 = 2000;
const DAMAGED_COPIES: u32 = 200;
const HEADERS: u32 = 5000;

const HZ: [u64; 6] = [1_023_000, 1000, 44100, 2_000_000, 10_000_000, 999_983];

#[derive(Clone, Default)]
struct Buffer(Rc<RefCell<Vec<u8>>>);

impl Output for Buffer {
    fn write_samples(&mut self, samples: &[i16]) -> io::Result<()> {
        let bytes = samples.iter().flat_map(|v| v.to_le_bytes());
        self.0.borrow_mut().extend(bytes);
        Ok(())
    }
}

impl Buffer {
    fn take(&self) -> String {
        let bytes = self.0.take();
        let digest = digest(FNV_BASIS, &bytes);
        format!("{} samples {digest:016X}", bytes.len() / 2)
    }
}

fn random_bytes(r: &mut Random, n: u64) -> Vec<u8> {
    (0..n).map(|_| (r.draw() >> 32) as u8).collect()
}

/// Stores, queues, resets and jumps at random, and calls `after` each step.
fn play(s: &mut Renderer, hz: u64, mut cycle: u64, r: &mut Random, after: &mut dyn FnMut(&str)) {
    for _ in 0..PLAY_STEPS {
        if r.below(100) == 0 {
            cycle -= cycle.min(r.below(hz));
        } else {
            cycle += r.below(hz / 50 + 2);
        }
        let v = r.draw();
        let what = match v % 100 {
            0..80 => {
                let (reg, mut value) = (((v >> 8) % 0x52) as u8, (v >> 16) as u8);
                if reg == REG_SAMPLE_COMMAND {
                    value = ((v >> 16) % 5) as u8;
                }
                s.store(cycle, reg, value);
                format!("store {reg:02X} {value:02X}")
            }
            80..88 => {
                let block = random_bytes(r, (v >> 8) % 900);
                s.queue(cycle, &block);
                format!("queue {}", block.len())
            }
            88..93 => {
                let data = random_bytes(r, (v >> 8) % 40000);
                let (len, size) = (data.len(), (v >> 32) % 40000);
                s.file(cycle, Box::new(Cursor::new(data)), size);
                format!("file {size} of {len}")
            }
            93..95 => {
                s.reset(cycle);
                "reset".into()
            }
            95 => {
                s.rebase(cycle);
                "rebase".into()
            }
            _ => {
                s.advance(cycle);
                "advance".into()
            }
        };
        after(&format!("{cycle} {what}"));
    }
}

fn timeline(r: &mut Random, line: Line) {
    let mut t = Timeline::default();
    let mut cycle = 0;
    for _ in 0..TIMELINE_STEPS {
        if r.below(50) == 0 {
            cycle -= u64::min(cycle, r.below(100_000));
        } else {
            cycle += r.below(2000);
        }
        let v = r.draw();
        let some = (v >> 8) % 3000;
        let what = match v % 8 {
            0 => {
                let gone = t.set(cycle, ((v >> 8) % 8) as u8, (v >> 16) as u16);
                format!("set {gone}")
            }
            1 | 2 => format!("add {}", t.add(cycle, some)),
            3 if (v >> 8).is_multiple_of(4) => {
                t.clear(cycle);
                "clear".into()
            }
            4 => {
                t.file(cycle, some);
                "file".into()
            }
            _ => String::new(),
        };
        let (left, busy, playing) = (t.left(cycle), t.busy(cycle), t.playing(cycle));
        line(&format!("{cycle} {what}: {left} {busy} {playing}"));
    }
}

type InMemory = Wav<Cursor<Vec<u8>>>;

/// A `.wav` file in memory that outlives its renderer.
#[derive(Clone)]
struct Shared(Rc<RefCell<Option<InMemory>>>);

impl Output for Shared {
    fn write_samples(&mut self, samples: &[i16]) -> io::Result<()> {
        let mut wav = self.0.borrow_mut();
        wav.as_mut().map_or(Ok(()), |w| w.write_samples(samples))
    }
}

fn wav(r: &mut Random, line: Line) {
    let w = Wav::new(Cursor::new(Vec::new())).expect("memory");
    let shared = Shared(Rc::new(RefCell::new(Some(w))));
    let mut s = Renderer::new(HZ[0], 0, vec![Box::new(shared.clone())]);
    play(&mut s, HZ[0], 0, r, &mut |_| {});
    let w = mem::take(&mut *shared.0.borrow_mut());
    let b = w
        .expect("still open")
        .finish()
        .expect("memory")
        .into_inner();
    let digest = digest(FNV_BASIS, &b);
    line(&format!("{} bytes {digest:016X} true", b.len()));
}

fn scan(data: &[u8]) -> String {
    match Mp3::open(Cursor::new(data)) {
        Ok(m) => format!("{} Hz {} bytes", m.rate(), m.size()),
        Err(err) => err.to_string(),
    }
}

fn scans(data: &[u8], r: &mut Random, line: Line) {
    line(&scan(data));
    let data = &data[..data.len().min(20000)];
    for _ in 0..DAMAGED_COPIES {
        let mut copy = data.to_vec();
        for _ in 0..=r.below(4) {
            let at = r.below(copy.len() as u64) as usize;
            copy[at] = (r.draw() >> 32) as u8;
        }
        let from = (r.below(20) * r.below(2)) as usize;
        let to = copy.len() - r.below(500) as usize;
        line(&scan(&copy[from..to]));
    }
}

fn header_scans(r: &mut Random, line: Line) {
    for _ in 0..HEADERS {
        let v = r.draw();
        let mut data = vec![0; ((v >> 24) % 3) as usize];
        let mut frame = vec![0xff, 0xe0 | v as u8, (v >> 8) as u8, (v >> 16) as u8];
        frame.resize(4 + ((v >> 32) % 1500) as usize, 0);
        data.extend(frame.repeat(3));
        line(&scan(&data));
    }
}

fn write_pcm(dir: &Path, path: &str) -> io::Result<()> {
    let Ok(mut m) = Mp3::open(File::open(path)?) else {
        return Ok(()); // refused, which the blocks compare
    };
    let mut pcm = Vec::new();
    m.read_to_end(&mut pcm)?;
    let name = Path::new(path).file_name().unwrap_or_default();
    fs::write(dir.join(name).with_extension("mp3.pcm"), pcm)
}

fn start() -> Result<(), String> {
    let (mut only, mut pcm) = (None, None);
    let mut args = env::args().skip(1).peekable();
    while let Some(option) = args.next_if(|arg| arg.starts_with('-')) {
        let value = args.next().ok_or(format!("{option}: value missing"))?;
        match option.as_str() {
            "-block" => only = Some(value).filter(|name| !name.is_empty()),
            "-pcm" => pcm = Some(value),
            _ => return Err(format!("unknown option {option}")),
        }
    }
    if let Some(dir) = pcm {
        return args
            .try_for_each(|path| write_pcm(Path::new(&dir), &path))
            .map_err(|err| err.to_string());
    }
    let traced = go65_trace::run(only, |t| {
        for i in 0..PLAY_BLOCKS {
            t.block(&format!("play {i}"), |r, line| {
                let hz = HZ[i % HZ.len()];
                let start = r.below(1_000_000);
                let out = Buffer::default();
                let mut s = Renderer::new(hz, start, vec![Box::new(out.clone())]);
                play(&mut s, hz, start, r, &mut |step| {
                    line(&format!("{step}: {}", out.take()));
                });
            })?;
        }
        for i in 0..TIMELINE_BLOCKS {
            t.block(&format!("timeline {i}"), timeline)?;
        }
        for i in 0..3 {
            t.block(&format!("wav {i}"), wav)?;
        }
        for path in args {
            t.block(&format!("scan {path}"), |r, line| match fs::read(&path) {
                Ok(data) => scans(&data, r, line),
                Err(err) => line(&err.to_string()),
            })?;
        }
        t.block("headers", header_scans)
    });
    traced.map_err(|err| err.to_string())
}

fn main() -> ExitCode {
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("soundtrace: {err}");
            ExitCode::FAILURE
        }
    }
}
