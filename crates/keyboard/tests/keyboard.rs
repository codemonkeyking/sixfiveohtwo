use std::io::Cursor;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use go65_cpu::Core;
use go65_keyboard::{Device, Source, Try};

/// A window that gives what the test sends.
struct Window(Mutex<Receiver<u8>>);

impl Source for Window {
    fn read(&self) -> Option<u8> {
        self.0.lock().unwrap().recv().ok()
    }

    fn try_read(&self) -> Try {
        match self.0.lock().unwrap().try_recv() {
            Ok(key) => Try::Key(key),
            Err(TryRecvError::Empty) => Try::Empty,
            Err(TryRecvError::Disconnected) => Try::Closed,
        }
    }
}

fn device(input: Option<&str>) -> Device {
    Device::new(input.map(|text| Box::new(Cursor::new(text.to_owned().into_bytes())) as _))
}

fn with_window(input: Option<&str>) -> (Device, Sender<u8>) {
    let (keys, window) = channel();
    let mut d = device(input);
    d.set_source(Arc::new(Window(Mutex::new(window))));
    (d, keys)
}

/// Fills the latch, and returns what is in it.
fn fill(d: &mut Device) -> (bool, u8) {
    let mut core = Core::new();
    let ok = d.fill(&mut core);
    (ok, core.memory[0x27])
}

#[test]
fn input_fills_the_latch_without_line_ends() {
    let mut d = device(Some("\r\n1\na"));
    assert_eq!(fill(&mut d), (true, 0xb1));
    assert_eq!(fill(&mut d), (true, 0xe1));
    assert_eq!(fill(&mut d), (false, 0)); // the end
    assert_eq!(fill(&mut device(Some("\x03a"))), (false, 0));
    assert_eq!(fill(&mut device(None)), (false, 0));
}

#[test]
fn a_window_alone_fills_the_latch() {
    let (mut d, keys) = with_window(None);
    for key in [b'1', 3] {
        keys.send(key).unwrap();
    }
    assert_eq!(fill(&mut d), (true, 0xb1));
    assert_eq!(fill(&mut d), (false, 0)); // Ctrl+C
    drop(keys);
    assert_eq!(fill(&mut d), (false, 0)); // closed
}

#[test]
fn the_read_that_lost_the_race_keeps_its_key() {
    let (mut d, keys) = with_window(Some("1"));
    assert_eq!(fill(&mut d), (true, 0xb1));
    let sender = thread::spawn(move || {
        thread::sleep(Duration::from_millis(20));
        keys.send(b'a').unwrap();
        keys
    });
    assert_eq!(fill(&mut d), (true, 0xe1));
    // Input is at its end now, so the window goes on alone.
    let keys = sender.join().unwrap();
    keys.send(b'b').unwrap();
    assert_eq!(fill(&mut d), (true, 0xe2));
    keys.send(3).unwrap();
    assert_eq!(fill(&mut d), (false, 0));
}

#[test]
fn a_window_key_wins_over_input_that_waits() {
    let (mut d, keys) = with_window(Some(""));
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(20));
        keys.send(b'a').unwrap();
    });
    assert_eq!(fill(&mut d), (true, 0xe1));
    assert_eq!(fill(&mut d), (false, 0)); // the window closed
}

#[test]
fn a_try_does_not_wait() {
    let mut core = Core::new();
    assert_eq!(device(None).try_fill(&mut core), Try::Empty);
    let (d, keys) = with_window(None);
    assert_eq!(d.try_fill(&mut core), Try::Empty);
    keys.send(3).unwrap();
    assert_eq!(d.try_fill(&mut core), Try::Closed);
    assert_eq!(core.memory[0x27], 0);
    keys.send(b'1').unwrap();
    assert_eq!(d.try_fill(&mut core), Try::Key(b'1'));
    assert_eq!(core.memory[0x27], 0xb1);
    drop(keys);
    assert_eq!(d.try_fill(&mut core), Try::Closed);
}
