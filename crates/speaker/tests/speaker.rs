//! The queue, with an output that takes samples when the test says so.
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::io::{self, Write};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, channel};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use go65_sound::{Output, RATE};
use go65_speaker::{Feed, HOLD, LEAD, QUEUE, Speaker};

const TONE: i16 = 0x0102;
const SOON: Duration = Duration::from_millis(20);
const NEVER: Duration = Duration::from_secs(60);

#[derive(Clone, Default)]
struct Fake {
    feed: Rc<RefCell<Option<Feed>>>,
    opens: Rc<Cell<usize>>,
    closed: Rc<Cell<bool>>,
    fails: bool,
    warning: Rc<RefCell<Vec<u8>>>,
}

struct Playing(Rc<Cell<bool>>);

impl Drop for Playing {
    fn drop(&mut self) {
        self.0.set(true);
    }
}

struct Warning(Rc<RefCell<Vec<u8>>>);

impl Write for Warning {
    fn write(&mut self, text: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().write(text)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Fake {
    fn speaker(&self, stall: Duration) -> Speaker {
        let fake = self.clone();
        let open = move |feed| {
            fake.opens.set(fake.opens.get() + 1);
            *fake.feed.borrow_mut() = Some(feed);
            if fake.fails {
                return Err("no card".to_owned());
            }
            Ok(Box::new(Playing(fake.closed.clone())) as Box<dyn Any>)
        };
        Speaker::with_output(Warning(self.warning.clone()), stall, Box::new(open))
    }

    fn pull(&self, n: usize) -> Vec<i16> {
        let mut out = vec![0; n];
        self.feed.borrow().as_ref().unwrap().read(&mut out);
        out
    }

    fn warnings(&self) -> Vec<String> {
        let text = String::from_utf8(self.warning.borrow().clone()).unwrap();
        text.lines().map(str::to_owned).collect()
    }
}

fn write(speaker: &mut Speaker, sample: i16, n: usize) {
    speaker.write_samples(&vec![sample; n]).unwrap();
}

/// Writes on another thread, which gives its feed.
fn writer(
    write: impl FnOnce(Speaker) + Send + 'static,
    stall: Duration,
) -> (JoinHandle<()>, Receiver<Feed>) {
    let (sender, feed) = channel();
    let thread = thread::spawn(move || {
        let open = Box::new(move |feed| {
            sender.send(feed).unwrap();
            Ok(Box::new(()) as Box<dyn Any>)
        });
        write(Speaker::with_output(io::sink(), stall, open));
    });
    (thread, feed)
}

#[test]
fn silence_never_opens_the_output() {
    let fake = Fake::default();
    let mut speaker = fake.speaker(SOON);
    write(&mut speaker, 0, 100_000);
    drop(speaker);
    assert_eq!(fake.opens.get(), 0);
}

#[test]
fn the_first_tone_opens_it_and_plays_after_a_lead() {
    let fake = Fake::default();
    let mut speaker = fake.speaker(SOON);
    write(&mut speaker, TONE, 2);
    write(&mut speaker, TONE, 1);
    let want = [vec![0; LEAD], vec![TONE; 3], vec![0]].concat();
    assert_eq!(fake.pull(LEAD + 4), want);
    assert_eq!(fake.opens.get(), 1);
}

#[test]
fn silence_is_kept_only_briefly_after_a_tone() {
    let (thread, feed) = writer(
        |mut speaker| {
            write(&mut speaker, TONE, 1);
            (0..100).for_each(|_| write(&mut speaker, 0, HOLD));
        },
        NEVER,
    );
    let feed = feed.recv().unwrap();
    let mut pulled = 0;
    while !thread.is_finished() {
        let n = feed.waiting();
        feed.read(&mut vec![0; n]);
        pulled += n;
    }
    assert!(pulled <= LEAD + 1 + HOLD, "{pulled}");
}

#[test]
fn a_full_queue_blocks_the_writer() {
    let (thread, feed) = writer(|mut speaker| write(&mut speaker, TONE, 4 * QUEUE), NEVER);
    let feed = feed.recv().unwrap();
    thread::sleep(SOON);
    assert!(!thread.is_finished());
    let mut pulled = 0;
    while !thread.is_finished() {
        let n = feed.waiting();
        assert!(n <= QUEUE, "{n} samples wait");
        feed.read(&mut vec![0; n]);
        pulled += n;
    }
    assert_eq!(pulled, LEAD + 4 * QUEUE);
}

#[test]
fn the_end_waits_for_what_is_queued() {
    let (thread, feed) = writer(|mut speaker| write(&mut speaker, TONE, 10), NEVER);
    let feed = feed.recv().unwrap();
    thread::sleep(SOON);
    assert!(!thread.is_finished());
    feed.read(&mut vec![0; LEAD + 10]);
    thread.join().unwrap();

    let fake = Fake::default();
    let mut speaker = fake.speaker(SOON);
    write(&mut speaker, TONE, 1);
    assert!(!fake.closed.get());
    fake.pull(LEAD + 1);
    drop(speaker);
    assert!(fake.closed.get());
    assert!(fake.warnings().is_empty());
}

#[test]
fn an_output_that_fails_warns_once() {
    let fake = Fake {
        fails: true,
        ..Fake::default()
    };
    let mut speaker = fake.speaker(SOON);
    (0..3).for_each(|_| write(&mut speaker, TONE, 10));
    drop(speaker);
    assert_eq!(fake.opens.get(), 1);
    assert_eq!(fake.warnings(), ["go65: no sound: no card"]);
}

#[test]
fn an_output_that_stops_warns_once_and_blocks_no_more() {
    let fake = Fake::default();
    let mut speaker = fake.speaker(SOON);
    (0..2).for_each(|_| write(&mut speaker, TONE, 4 * QUEUE));
    drop(speaker);
    assert_eq!(
        fake.warnings(),
        ["go65: no sound: the device stopped taking samples"]
    );
}

/// A steady tone reaches the output unbroken. A frame is written 60 times a
/// second, and one a second is 50 ms late, as when the computer is busy. The
/// output takes 70 ms at once, which is more than those we know.
#[test]
fn a_steady_tone_has_no_gaps() {
    const REQUEST: usize = 3072;
    let rate = RATE as usize;
    let frame = rate / 60;
    let fake = Fake::default();
    let mut speaker = fake.speaker(SOON);
    let (mut written, mut heard) = (0, Vec::new());
    for now in 0..60 * rate {
        let late = if written % 60 == 30 { rate / 20 } else { 0 };
        if now >= written * frame + late {
            write(&mut speaker, TONE, frame);
            written += 1;
        }
        if now % REQUEST == 0 {
            heard.extend(fake.pull(REQUEST));
        }
    }
    let first = heard.iter().position(|&s| s != 0).unwrap();
    assert!(heard[first..].iter().all(|&s| s == TONE));
    assert_eq!(speaker.gaps(), 0);
}

#[test]
fn only_a_break_in_a_sound_is_a_gap() {
    let fake = Fake::default();
    let mut speaker = fake.speaker(SOON);
    let empty = || fake.pull(LEAD + 100);
    write(&mut speaker, TONE, 10);
    empty();
    // Late, so a gap, and then the end.
    speaker.write_samples(&[TONE, TONE, 0]).unwrap();
    empty();
    write(&mut speaker, 0, 10);
    empty();
    write(&mut speaker, TONE, 10);
    assert_eq!(speaker.gaps(), 1);
}

#[test]
fn a_sound_after_a_thin_silence_gets_its_lead() {
    let fake = Fake::default();
    let mut speaker = fake.speaker(SOON);
    write(&mut speaker, TONE, 10);
    write(&mut speaker, 0, 100);
    // Ten silent samples are left.
    fake.pull(LEAD + 10 + 90);
    write(&mut speaker, TONE, 10);
    let got = fake.pull(LEAD + 10);
    assert_eq!(got.iter().position(|&s| s == TONE), Some(LEAD));
    assert_eq!(speaker.gaps(), 0);
}
