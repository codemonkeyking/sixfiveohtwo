//! Keys from a window, from standard input, or from whichever comes first. It is
//! the Rust version of the Go package `internal/keyboard`.

use std::io::{BufRead, BufReader, Read};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use go65_computer::fill_key;
use go65_cpu::Core;

const CTRL_C: u8 = 3;

/// What a read that does not wait finds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Try {
    Key(u8),
    /// No key yet.
    Empty,
    /// There will be no more keys.
    Closed,
}

/// Where keys come from besides standard input: a window.
pub trait Source: Send + Sync {
    /// Waits for a key. `None` means there will be no more.
    fn read(&self) -> Option<u8>;
    fn try_read(&self) -> Try;
}

type Input = Arc<Mutex<BufReader<Box<dyn Read + Send>>>>;

enum Event {
    Window(Option<u8>),
    Input(Option<u8>),
}

pub struct Device {
    input: Option<Input>,
    source: Option<Arc<dyn Source>>,
    events: (Sender<Event>, Receiver<Event>),
    // Reads that are under way, when there are both sources.
    window_waits: bool,
    input_waits: bool,
    /// Standard input reached its end.
    input_done: bool,
}

impl Device {
    pub fn new(input: Option<Box<dyn Read + Send>>) -> Self {
        Device {
            input: input.map(|input| Arc::new(Mutex::new(BufReader::new(input)))),
            source: None,
            events: channel(),
            window_waits: false,
            input_waits: false,
            input_done: false,
        }
    }

    pub fn set_source(&mut self, source: Arc<dyn Source>) {
        self.source = Some(source);
    }

    /// The next key of standard input, without line ends. Ctrl+C is an end.
    pub fn read(&self) -> Option<u8> {
        self.input.as_ref().and_then(read_input)
    }

    /// Waits for a key and puts it into the latch. It reports false at the end
    /// of the keys or for Ctrl+C.
    pub fn fill(&mut self, core: &mut Core) -> bool {
        let key = match (&self.source, &self.input) {
            (None, _) => self.read(),
            (Some(source), input) if input.is_none() || self.input_done => source.read(),
            _ => self.first(),
        };
        fill_key(core, key.filter(|&key| key != CTRL_C))
    }

    /// Waits for the first key of either source. A read that lost the race
    /// keeps running, and its key is for a later fill, not dropped.
    fn first(&mut self) -> Option<u8> {
        if let Some(source) = self.source.clone()
            && !self.window_waits
        {
            self.window_waits = true;
            let events = self.events.0.clone();
            // The device may be gone when the key comes.
            thread::spawn(move || events.send(Event::Window(source.read())).ok());
        }
        if let Some(input) = self.input.clone()
            && !self.input_waits
        {
            self.input_waits = true;
            let events = self.events.0.clone();
            thread::spawn(move || events.send(Event::Input(read_input(&input))).ok());
        }
        loop {
            match self.events.1.recv().ok()? {
                Event::Window(key) => {
                    self.window_waits = false;
                    return key;
                }
                Event::Input(key) => {
                    self.input_waits = false;
                    if key.is_some() {
                        return key;
                    }
                    self.input_done = true;
                }
            }
        }
    }

    /// Puts a key that the window has into the latch, and says what it found.
    /// Ctrl+C closes.
    pub fn try_fill(&self, core: &mut Core) -> Try {
        let Some(source) = &self.source else {
            return Try::Empty;
        };
        match source.try_read() {
            Try::Key(CTRL_C) => Try::Closed,
            Try::Key(key) => {
                fill_key(core, Some(key));
                Try::Key(key)
            }
            other => other,
        }
    }
}

fn read_input(input: &Input) -> Option<u8> {
    let mut input = input.lock().unwrap_or_else(PoisonError::into_inner);
    loop {
        let key = *input.fill_buf().ok()?.first()?;
        input.consume(1);
        match key {
            b'\n' | b'\r' => {}
            CTRL_C => return None,
            key => return Some(key),
        }
    }
}
