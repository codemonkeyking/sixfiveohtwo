//! Runs of the program in the test's own process.
#![allow(dead_code)]

use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::io::Cursor;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use six::{Launch, Movie, System};
use six_computer::Computer;
use six_computer::pad::JOY_FIRE;
use six_display::Image;
use six_sound::{Output, RATE};
use six_testroot::{Root, repository};
use six_window::{Picture, Screen};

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

/// A window that nobody sees, whose operator types.
#[derive(Default)]
pub struct Desk {
    /// Typed as fast as the program reads. A Ctrl+C is pressed when a bitmap is
    /// shown, and `CLOSE` closes the window then.
    pub keys: String,
    pub pictures: Arc<Mutex<Vec<Arc<Picture>>>>,
    pub titles: Arc<Mutex<Vec<String>>>,
    /// How long a run may take, `PATIENCE` if it is not set. Then the operator
    /// closes the window, and the test fails.
    pub patience: Option<Duration>,
    late: Arc<AtomicBool>,
}

/// Far more than any run needs, also on a busy machine.
const PATIENCE: Duration = Duration::from_secs(60);

pub const CLOSE: char = '\u{4}';
/// Holds the space bar down when a bitmap is shown, until it is gone.
pub const FIRE: char = '\u{6}';

impl Desk {
    pub fn typing(keys: &str) -> Self {
        Desk {
            keys: keys.into(),
            ..Desk::default()
        }
    }

    fn open(&self) -> Arc<Screen> {
        let shared: Arc<OnceLock<Arc<Screen>>> = Arc::default();
        let (pictures, titles) = (self.pictures.clone(), self.titles.clone());
        let watched = shared.clone();
        let screen = Screen::new(move || {
            let Some(screen) = watched.get() else { return };
            let mut pictures = pictures.lock().unwrap();
            if let Some(picture) = screen.picture()
                && pictures
                    .last()
                    .is_none_or(|last| !Arc::ptr_eq(last, &picture))
            {
                pictures.push(picture);
            }
            let mut titles = titles.lock().unwrap();
            if titles.last() != Some(&screen.title()) {
                titles.push(screen.title());
            }
        });
        shared.get_or_init(|| screen.clone());
        let (patience, late) = (self.patience.unwrap_or(PATIENCE), self.late.clone());
        let window = screen.clone();
        thread::spawn(move || {
            thread::sleep(patience);
            late.store(true, Ordering::Relaxed);
            // The first may stop a program, and the shell goes on to read.
            for _ in 0..100 {
                window.ctrl_c();
                window.close();
                thread::sleep(Duration::from_millis(10));
            }
        });
        let (keys, window) = (self.keys.clone(), screen.clone());
        thread::spawn(move || {
            for key in keys.chars() {
                let bitmap = || matches!(window.picture().as_deref(), Some(Picture::Bitmap(_)));
                let command = matches!(key, '\u{3}' | CLOSE | FIRE);
                while command && !bitmap() && !window.closed() {
                    thread::sleep(Duration::from_millis(1));
                }
                match key {
                    '\u{3}' => window.ctrl_c(),
                    CLOSE => window.close(),
                    FIRE => {
                        window.pad().press_stick(JOY_FIRE);
                        // A frame of the program would take the next key.
                        while bitmap() && !window.closed() {
                            thread::sleep(Duration::from_millis(1));
                        }
                    }
                    key => {
                        while !window.press(key as u8) && !window.closed() {
                            thread::sleep(Duration::from_millis(1));
                        }
                    }
                }
            }
        });
        screen
    }

    /// The text pages that were painted, without trailing spaces.
    pub fn pages(&self) -> Vec<Vec<String>> {
        let pictures = self.pictures.lock().unwrap();
        let pages = pictures.iter().filter_map(|picture| match &**picture {
            Picture::Text(page) => Some(page),
            Picture::Bitmap(_) => None,
        });
        let row = |row: &Vec<six_display::Cell>| {
            let text: String = row.iter().map(|cell| char::from(cell.ch)).collect();
            text.trim_end().to_owned()
        };
        pages.map(|page| page.iter().map(row).collect()).collect()
    }
}

/// Keeps what is played.
#[derive(Default)]
pub struct Heard {
    pub samples: Vec<i16>,
    pub opened: usize,
    pub closed: bool,
}

struct Speaker(Rc<RefCell<Heard>>);

impl Output for Speaker {
    fn write_samples(&mut self, samples: &[i16]) -> std::io::Result<()> {
        self.0.borrow_mut().samples.extend(samples);
        Ok(())
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        self.0.borrow_mut().closed = true;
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
    /// The display, if there is one.
    pub desk: Option<Rc<Desk>>,
    pub heard: Rc<RefCell<Heard>>,
    /// The terminal was made raw.
    pub raw: Rc<Cell<bool>>,
    /// The port for an editor, if the test has opened it already.
    pub listener: Rc<Cell<Option<TcpListener>>>,
}

impl World {
    pub fn typing(input: &str) -> Self {
        World {
            input: input.into(),
            ..World::default()
        }
    }

    /// A display with an operator who types.
    pub fn windowed(keys: &str) -> Self {
        World {
            desk: Some(Rc::new(Desk::typing(keys))),
            ..World::default()
        }
    }

    pub fn desk(&self) -> &Desk {
        self.desk.as_ref().unwrap()
    }

    pub fn system(&self) -> System {
        let (desk, heard, raw) = (self.desk.clone(), self.heard.clone(), self.raw.clone());
        let mut env = self.env.clone();
        env.push(("SIX_INCLUDE", repository().join("include").into()));
        let (film, slept) = (self.film.clone(), self.slept.clone());
        let listener = self.listener.clone();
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
            raw: Box::new(move || {
                raw.set(true);
                Box::new(())
            }),
            open_window: Box::new(move || desk.map(|desk| desk.open())),
            open_speaker: Box::new(move || {
                heard.borrow_mut().opened += 1;
                Box::new(Speaker(heard))
            }),
            listen: Box::new(move |port| listener.take().map_or_else(|| six_dap::listen(port), Ok)),
        }
    }

    pub fn run(&self, args: &[&str]) -> Result<Computer, String> {
        let ran = parse(args).unwrap().unwrap().run(self.system());
        let late = |desk: &Rc<Desk>| desk.late.load(Ordering::Relaxed);
        assert!(!self.desk.as_ref().is_some_and(late), "the run did not end");
        ran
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
