use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use six_computer::pad::Pad;
use six_display::{Cell, Image, Sink};
use six_keyboard::{Source, Try};

/// The keys that wait for a slow program. More are dropped.
const KEYS: usize = 16;

/// What the window shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Picture {
    Text(Vec<Vec<Cell>>),
    Bitmap(Image),
}

/// Asked at Ctrl+C: true if it stopped a program, and the window stays.
type Interrupt = Box<dyn Fn() -> bool + Send>;

#[derive(Default)]
struct State {
    picture: Option<Arc<Picture>>,
    title: String,
    keys: VecDeque<u8>,
    closed: bool,
}

/// What a run and its window share. The run paints and reads keys, and never
/// waits for the window to draw. Nothing here knows a real window.
pub struct Screen {
    state: Mutex<State>,
    keyed: Condvar,
    interrupt: Mutex<Option<Interrupt>>,
    pad: Mutex<Pad>,
    wake: Box<dyn Fn() + Send + Sync>,
}

impl State {
    /// Takes a key that is there.
    fn take(&mut self) -> Try {
        match self.keys.pop_front() {
            Some(key) => Try::Key(key),
            None if self.closed => Try::Closed,
            None => Try::Empty,
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Screen {
    /// `wake` is called when the picture or the title is new, or the screen
    /// closed.
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Screen {
            state: Mutex::default(),
            keyed: Condvar::new(),
            interrupt: Mutex::default(),
            pad: Mutex::default(),
            wake: Box::new(wake),
        })
    }

    fn show(&self, picture: Picture) {
        lock(&self.state).picture = Some(Arc::new(picture));
        (self.wake)();
    }

    /// The latest picture, if there is one yet.
    pub fn picture(&self) -> Option<Arc<Picture>> {
        lock(&self.state).picture.clone()
    }

    /// Names the loaded program in the title.
    pub fn set_program(&self, name: &str) {
        lock(&self.state).title = format!("{} - {name}", crate::TITLE);
        (self.wake)();
    }

    pub fn title(&self) -> String {
        let title = lock(&self.state).title.clone();
        if title.is_empty() {
            crate::TITLE.into()
        } else {
            title
        }
    }

    /// Queues a key for the program, and reports whether there was room.
    pub fn press(&self, key: u8) -> bool {
        let mut state = lock(&self.state);
        let takes = !state.closed && state.keys.len() < KEYS;
        if takes {
            state.keys.push_back(key);
            self.keyed.notify_all();
        }
        takes
    }

    /// Connects the joystick and the mouse to those of a machine.
    pub fn set_pad(&self, pad: Pad) {
        *lock(&self.pad) = pad;
    }

    pub fn pad(&self) -> Pad {
        lock(&self.pad).clone()
    }

    pub fn set_interrupt(&self, interrupt: impl Fn() -> bool + Send + 'static) {
        *lock(&self.interrupt) = Some(Box::new(interrupt));
    }

    /// Ctrl+C stops a program that runs, or else closes.
    pub fn ctrl_c(&self) {
        let stopped = lock(&self.interrupt).as_ref().is_some_and(|ask| ask());
        if !stopped {
            self.close();
        }
    }

    /// Ends the keys. Those that are queued can still be read.
    pub fn close(&self) {
        lock(&self.state).closed = true;
        self.keyed.notify_all();
        (self.wake)();
    }

    pub fn closed(&self) -> bool {
        lock(&self.state).closed
    }

    /// Waits for a key, but only so long.
    pub fn read_for(&self, most: Duration) -> Try {
        let nothing = |state: &mut State| state.keys.is_empty() && !state.closed;
        let woken = self
            .keyed
            .wait_timeout_while(lock(&self.state), most, nothing);
        let (mut state, _) = woken.unwrap_or_else(PoisonError::into_inner);
        state.take()
    }
}

impl Source for Screen {
    fn read(&self) -> Option<u8> {
        let mut state = lock(&self.state);
        loop {
            if let Some(key) = state.keys.pop_front() {
                return Some(key);
            }
            if state.closed {
                return None;
            }
            let woken = self.keyed.wait(state);
            state = woken.unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn try_read(&self) -> Try {
        lock(&self.state).take()
    }
}

/// Paints into a screen what the display device draws.
pub struct Painter(pub Arc<Screen>);

impl Sink for Painter {
    fn paint(&mut self, page: Vec<Vec<Cell>>) {
        self.0.show(Picture::Text(page));
    }

    fn paint_bitmap(&mut self, picture: Image) {
        self.0.show(Picture::Bitmap(picture));
    }
}
