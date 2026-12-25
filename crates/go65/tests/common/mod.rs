//! Runs of the program in the test's own process.
#![allow(dead_code)]

use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use go65::{Launch, Movie, System};
use go65_computer::Computer;
use go65_display::Image;
use go65_sound::{Output, RATE};
use go65_testroot::{Root, repository};

pub const RATE_: usize = RATE as usize;
/// Puts an A in light gray on black.
pub const PRINT_A: &str = "* = $A000\nLDA #$17\nSTA $26\nLDA #$41\nJSR $FFD2\nRTS\n";
/// Sounds the period 2325 for a tenth of a second, and leaves it on.
pub const TONE: &str = "* = $A000\n  LDA #$15\n  STA $0902\n  LDA #$09\n  STA $0903\n  LDA #$41\n  STA $0900\n  LDA #6\n  JSR $FCA8\n";

/// A picture's corner, its height, and the samples before it.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub at: usize,
    pub corner: [u8; 4],
    pub height: usize,
}

/// What a recorder got.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Film {
    pub samples: Vec<i16>,
    pub shows: Vec<Shown>,
    pub finished: bool,
    pub gone: bool,
    /// How `finish` fails.
    pub failure: Option<String>,
}

struct Recorder(Rc<RefCell<Film>>);

impl Output for Recorder {
    fn write_samples(&mut self, samples: &[i16]) -> std::io::Result<()> {
        self.0.borrow_mut().samples.extend(samples);
        Ok(())
    }
}

impl Movie for Recorder {
    fn show(&mut self, picture: &Image) {
        let mut film = self.0.borrow_mut();
        let shown = Shown {
            at: film.samples.len(),
            corner: picture.pixel(0, 0),
            height: picture.height,
        };
        film.shows.push(shown);
    }

    fn finish(self: Box<Self>) -> Result<(), String> {
        self.0.borrow_mut().finished = true;
        self.0.borrow().failure.clone().map_or(Ok(()), Err)
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.0.borrow_mut().gone = true;
    }
}

/// What is around the program.
#[derive(Default)]
pub struct World {
    pub input: Vec<u8>,
    pub in_tty: bool,
    pub out_tty: bool,
    pub env: Vec<(&'static str, OsString)>,
    pub out: Rc<RefCell<Vec<u8>>>,
    pub film: Rc<RefCell<Film>>,
    /// The program slept.
    pub slept: Rc<Cell<bool>>,
}

impl World {
    pub fn typing(input: &str) -> Self {
        World {
            input: input.into(),
            ..World::default()
        }
    }

    pub fn system(&self) -> System {
        let mut env = self.env.clone();
        env.push(("GO65_INCLUDE", repository().join("include").into()));
        let (film, slept) = (self.film.clone(), self.slept.clone());
        System {
            input: Box::new(Cursor::new(self.input.clone())),
            in_tty: self.in_tty,
            out: self.out.clone(),
            out_tty: self.out_tty,
            env: Box::new(move |name| {
                let found = env.iter().find(|(key, _)| *key == name);
                found.map(|(_, value)| value.clone())
            }),
            sleep: Box::new(move |_| slept.set(true)),
            create_movie: Box::new(move |_| Ok(Box::new(Recorder(film)))),
        }
    }

    pub fn run(&self, args: &[&str]) -> Result<Computer, String> {
        parse(args).unwrap().unwrap().run(self.system())
    }

    pub fn output(&self) -> String {
        String::from_utf8_lossy(&self.out.borrow()).into_owned()
    }
}

/// `Launch::parse` of these arguments, without what it prints.
pub fn parse(args: &[&str]) -> Result<Option<Launch>, String> {
    parse_to(args, &mut Vec::new())
}

pub fn parse_to(args: &[&str], out: &mut Vec<u8>) -> Result<Option<Launch>, String> {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    Launch::parse(&args, out)
}

/// A directory with p.asm in it.
pub fn program(source: &str) -> Root {
    Root::new(&[("p.asm", source)])
}

pub fn text(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// The path of a file in the directory, as an argument.
pub fn at(root: &Root, name: &str) -> String {
    text(&root.join(name)).to_owned()
}

pub fn wav(path: impl Into<PathBuf>) -> Vec<i16> {
    let body = std::fs::read(path.into()).unwrap();
    let samples = body[44..].as_chunks().0.iter();
    samples.map(|&b| i16::from_le_bytes(b)).collect()
}

/// How many samples hold sound. An edge of a wave can average to 0, so a lone
/// silent sample counts too.
pub fn loud(s: &[i16]) -> usize {
    let between = |i: usize| i > 0 && i + 1 < s.len() && s[i - 1] != 0 && s[i + 1] != 0;
    (0..s.len()).filter(|&i| s[i] != 0 || between(i)).count()
}

/// Checks that `n` samples are so many tenths of a second, within 10 ms.
#[track_caller]
pub fn tenths(n: usize, want: usize) {
    let off = n.abs_diff(want * RATE_ / 10);
    assert!(off < RATE_ / 100, "{n} loud samples, want {want} tenths");
}
