//! What a run and its window share.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use six_cpu::Core;
use six_display::{Image, Sink};
use six_keyboard::{Device, Source, Try};
use six_window::{Painter, Picture, Screen};

const LATCH: usize = 0x27;

#[test]
fn keys_fill_the_latch() {
    let screen = Screen::new(|| {});
    let mut core = Core::default();
    let mut keys = Device::new(None);
    keys.set_source(screen.clone());
    for (key, latch) in [(0x31, 0xb1), (0x0d, 0x8d)] {
        core.memory[LATCH] = 0;
        screen.press(key);
        assert!(keys.fill(&mut core));
        assert_eq!(core.memory[LATCH], latch);
    }
    core.memory[LATCH] = 0;
    screen.close();
    assert!(!keys.fill(&mut core));
    assert_eq!(core.memory[LATCH], 0);
}

#[test]
fn keys_are_read_without_waiting() {
    let screen = Screen::new(|| {});
    assert_eq!(screen.try_read(), Try::Empty);
    screen.press(0x31);
    screen.close();
    screen.press(0x32);
    assert_eq!(screen.try_read(), Try::Key(0x31));
    assert_eq!(screen.try_read(), Try::Closed);
    assert_eq!(screen.read(), None);
}

#[test]
fn a_slow_program_gets_the_first_sixteen_keys() {
    let screen = Screen::new(|| {});
    assert_eq!((0..20).filter(|&key| screen.press(key)).count(), 16);
    screen.close();
    let keys: Vec<u8> = std::iter::from_fn(|| screen.read()).collect();
    assert_eq!(keys, (0..16).collect::<Vec<u8>>());
}

#[test]
fn a_reader_waits_for_a_key_or_the_end() {
    let screen = Screen::new(|| {});
    let reader = thread::spawn({
        let screen = screen.clone();
        move || (screen.read(), screen.read())
    });
    thread::sleep(Duration::from_millis(20));
    screen.press(0x41);
    thread::sleep(Duration::from_millis(20));
    assert!(!reader.is_finished());
    screen.close();
    assert_eq!(reader.join().unwrap(), (Some(0x41), None));
}

#[test]
fn ctrl_c_closes_unless_it_stops_a_program() {
    let screen = Screen::new(|| {});
    let runs = Arc::new(AtomicBool::new(true));
    screen.set_interrupt({
        let runs = runs.clone();
        move || runs.load(Ordering::SeqCst)
    });
    screen.ctrl_c();
    assert!(!screen.closed());
    runs.store(false, Ordering::SeqCst);
    screen.ctrl_c();
    assert!(screen.closed());

    let screen = Screen::new(|| {});
    screen.ctrl_c();
    assert!(screen.closed());
}

#[test]
fn the_window_is_woken_for_what_is_new() {
    let woken = Arc::new(AtomicUsize::new(0));
    let screen = Screen::new({
        let woken = woken.clone();
        move || {
            woken.fetch_add(1, Ordering::SeqCst);
        }
    });
    assert!(screen.picture().is_none());
    assert_eq!(screen.title(), "sixfiveohtwo");
    let mut painter = Painter(screen.clone());
    painter.paint(vec![Vec::new()]);
    assert_eq!(*screen.picture().unwrap(), Picture::Text(vec![Vec::new()]));
    let image = Image {
        width: 1,
        height: 1,
        rgba: vec![1, 2, 3, 255],
    };
    painter.paint_bitmap(image.clone());
    assert_eq!(*screen.picture().unwrap(), Picture::Bitmap(image));
    screen.set_program("hello");
    assert_eq!(screen.title(), "sixfiveohtwo - hello");
    screen.close();
    assert_eq!(woken.load(Ordering::SeqCst), 4);
}

/// A wait with a limit ends with the key, with the window, or with the limit.
#[test]
fn a_wait_with_a_limit() {
    let long = Duration::from_secs(60);
    let screen = Screen::new(|| {});
    assert_eq!(screen.read_for(Duration::ZERO), Try::Empty);
    assert!(screen.press(b'a'));
    assert_eq!(screen.read_for(Duration::ZERO), Try::Key(b'a'));
    let waits = |act: fn(&Screen)| {
        thread::scope(|scope| {
            let read = scope.spawn(|| screen.read_for(long));
            act(&screen);
            read.join().unwrap()
        })
    };
    assert_eq!(waits(|screen| assert!(screen.press(b'b'))), Try::Key(b'b'));
    assert_eq!(waits(|screen| screen.close()), Try::Closed);
}
