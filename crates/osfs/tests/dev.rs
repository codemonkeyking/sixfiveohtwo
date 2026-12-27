//! The devices in /dev.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::*;
use six_computer::rtc::LocalTime;
use six_computer::serial::Line;
use six_osfs::Errno::*;
use six_osfs::*;

const DEVICES: [&str; 9] = [
    "stdin", "stdout", "stderr", "null", "zero", "tty", "rtc", "random", "serial",
];

/// Records the screen and each wait, and has keys and random numbers that count
/// up.
#[derive(Default)]
struct Session {
    screen: Vec<u8>,
    keys: Vec<u8>,
    waits: Vec<bool>,
    random: u8,
}

impl Console for Session {
    fn screen(&mut self, b: u8) {
        self.screen.push(b);
    }

    fn key(&mut self, wait: bool) -> Option<u8> {
        self.waits.push(wait);
        (!self.keys.is_empty()).then(|| self.keys.remove(0))
    }

    fn random(&mut self) -> Option<u8> {
        self.random += 1;
        Some(self.random)
    }
}

fn typed(keys: &str) -> Session {
    Session {
        keys: keys.into(),
        ..Session::default()
    }
}

#[test]
fn dev_lists_the_streams() {
    let (mut f, _root) = mount_empty();
    assert_eq!(names(&mut f, "/dev"), DEVICES);
    assert!(
        list(&mut f, "/dev")
            .iter()
            .all(|entry| !entry.dir && entry.size == 0)
    );
    assert!(try_open(&mut f, "/dev", MODE_READ).unwrap().dir);
}

#[test]
fn modes() {
    let (mut f, _root) = mount_empty();
    let both = Some(EACCES);
    for (path, read, write) in [
        ("/dev/stdin", None, both),
        ("/dev/stdout", both, None),
        ("/dev/stderr", both, None),
        ("/dev/missing", Some(ENOENT), both),
        ("/dev/null/x", Some(ENOENT), both),
        ("/dev/null", None, None),
        ("/dev/zero", None, None),
        ("/dev/tty", None, None),
        ("/dev/rtc", None, both),
        ("/dev/random", None, both),
        ("/dev/image", None, both),
        ("/dev/serial", Some(EIO), Some(EIO)), // no line
        ("/dev", None, Some(EISDIR)),
    ] {
        assert_eq!(try_open(&mut f, path, MODE_READ).err(), read, "{path}");
        assert_eq!(try_open(&mut f, path, MODE_WRITE).err(), write, "{path}");
        assert_eq!(try_open(&mut f, path, MODE_APPEND).err(), write, "{path}");
    }
    assert_eq!(try_open(&mut f, "/dev/stdout", 9), Err(EINVAL));
}

#[test]
fn dev_cannot_change() {
    let (mut f, _root) = mount_empty();
    assert_eq!(f.mkdir(b"/dev"), Err(EEXIST));
    assert_eq!(f.mkdir(b"/dev/x"), Err(EACCES));
    assert_eq!(f.remove(b"/dev/stdout"), Err(EACCES));
    assert_eq!(f.remove(b"/dev"), Err(EISDIR));
}

#[test]
fn stdout_follows_a_redirect_and_the_others_do_not() {
    // A directory of the host with the name does not count.
    let (mut f, root) = mount(&[("dev/stdout", "host")]);
    let mut session = Session::default();
    let stdout = open(&mut f, "/dev/stdout", MODE_WRITE);
    f.write(stdout, b"a\r", &mut session).unwrap();
    assert_eq!(session.screen, b"a\r");
    f.write(stdout, b"dropped", &mut NoConsole).unwrap();
    f.redirect_out(b"out.txt", false).unwrap();
    f.write(stdout, b"hi\r", &mut session).unwrap();
    for path in ["/dev/stderr", "/dev/tty"] {
        let h = open(&mut f, path, MODE_WRITE);
        f.write(h, b"!", &mut session).unwrap();
    }
    f.stage_done();
    assert_eq!(root.read("out.txt"), "hi\n");
    assert_eq!(root.read("dev/stdout"), "host");
    assert_eq!(session.screen, b"a\r!!");
}

#[test]
fn stdin_reads_the_redirected_input() {
    let (mut f, _root) = mount(&[("in.txt", "ab\ncd")]);
    let h = open(&mut f, "/dev/stdin", MODE_READ);
    assert_eq!(read(&mut f, h, 16), b"");
    f.redirect_in(b"in.txt").unwrap();
    assert_eq!(read(&mut f, h, 16), b"ab\rcd");
    assert_eq!(read(&mut f, h, 16), b"");
}

#[test]
fn redirects_to_devices() {
    let (mut f, _root) = mount(&[("in.txt", "x")]);
    for (path, input, output) in [
        ("/dev/stdin", None, Some(EACCES)),
        ("/dev/stdout", Some(EACCES), None),
        ("/dev/stderr", Some(EACCES), None),
        ("/dev/missing", Some(ENOENT), Some(ENOENT)),
        ("/dev/zero", Some(EACCES), Some(EACCES)),
        ("/dev/tty", Some(EACCES), Some(EACCES)),
        ("/dev/rtc", Some(EACCES), Some(EACCES)),
        ("/dev/random", Some(EACCES), Some(EACCES)),
    ] {
        assert_eq!(f.redirect_in(path.as_bytes()).err(), input, "< {path}");
        assert_eq!(
            f.redirect_out(path.as_bytes(), false).err(),
            output,
            "> {path}"
        );
    }
    assert_eq!(f.redirects(), (false, false));
}

#[test]
fn null_and_zero() {
    let (mut f, _root) = mount_empty();
    let mut session = Session::default();
    for path in ["/dev/null", "/dev/zero"] {
        let h = open(&mut f, path, MODE_WRITE);
        f.write(h, b"gone", &mut session).unwrap();
    }
    assert_eq!(session.screen, b"");
    let null = open(&mut f, "/dev/null", MODE_READ);
    assert_eq!(read(&mut f, null, 8), b"");
    let zero = open(&mut f, "/dev/zero", MODE_READ);
    assert_eq!(read(&mut f, zero, 16), [0; 16]);
}

#[test]
fn redirects_to_null() {
    let (mut f, root) = mount(&[("in.txt", "abc")]);
    let mut session = Session::default();
    f.redirect_in(b"in.txt").unwrap();
    f.redirect_in(b"/dev/null").unwrap();
    assert_eq!(f.get(), 4);
    f.redirect_out(b"/dev/null", false).unwrap();
    f.put(b'x');
    let h = open(&mut f, "/dev/stdout", MODE_WRITE);
    f.write(h, b"y", &mut session).unwrap();
    try_open(&mut f, "in.txt", MODE_READ).unwrap();
    f.stage_done();
    assert_eq!(session.screen, b"");
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
}

#[test]
fn the_clock_is_text_from_the_time_of_the_open() {
    let (mut f, _root) = mount_empty();
    let time = LocalTime {
        year: 2026,
        month: 12,
        day: 22,
        hour: 7,
        minute: 5,
        second: 9,
    };
    let h = open(&mut f, "/dev/rtc", MODE_READ);
    assert_eq!(read(&mut f, h, 32).len(), 20);
    f.now = Box::new(move || time);
    let h = open(&mut f, "/dev/rtc", MODE_READ);
    assert_eq!(read(&mut f, h, 11), b"2026-12-22 ");
    assert_eq!(read(&mut f, h, 32), b"07:05:09\n");
    assert_eq!(read(&mut f, h, 32), b"");
}

#[test]
fn random_numbers_come_from_the_console() {
    let (mut f, _root) = mount_empty();
    let h = open(&mut f, "/dev/random", MODE_READ);
    assert_eq!(f.read(h, &mut [0; 4], &mut NoConsole), Err(EIO));
    assert_eq!(read_with(&mut f, h, 3, &mut Session::default()), [1, 2, 3]);
}

#[test]
fn tty_waits_for_the_first_key_only() {
    let (mut f, _root) = mount(&[("in.txt", "file\n")]);
    f.redirect_in(b"in.txt").unwrap();
    let h = open(&mut f, "/dev/tty", MODE_READ);
    let mut session = typed("a\r");
    assert_eq!(read_with(&mut f, h, 8, &mut session), b"a\r");
    assert_eq!(session.waits, [true, false, false]);
    assert_eq!(read_with(&mut f, h, 2, &mut typed("abc")), b"ab");
    assert_eq!(read_with(&mut f, h, 4, &mut typed("")), b"");
    assert_eq!(read(&mut f, h, 4), b"");
}

/// A line whose other side has sent some bytes and hung up.
struct Wire {
    coming: Vec<u8>,
    sent: Rc<RefCell<Vec<u8>>>,
    waits: Rc<RefCell<Vec<bool>>>,
}

impl Line for Wire {
    fn send(&mut self, b: u8, wait: bool) {
        assert!(wait, "a byte may be lost");
        self.sent.borrow_mut().push(b);
    }

    fn receive(&mut self, wait: bool) -> Option<u8> {
        self.waits.borrow_mut().push(wait);
        (!self.coming.is_empty()).then(|| self.coming.remove(0))
    }

    fn connected(&mut self) -> bool {
        false
    }

    fn has_room(&mut self) -> bool {
        true
    }
}

#[test]
fn serial_is_a_file_and_a_redirect() {
    let (mut f, _root) = mount_empty();
    for output in [false, true] {
        let got = if output {
            f.redirect_out(b"/dev/serial", false)
        } else {
            f.redirect_in(b"/dev/serial")
        };
        assert_eq!(got, Err(EIO), "no line");
    }
    let (sent, waits) = <(Rc<RefCell<Vec<u8>>>, Rc<RefCell<Vec<bool>>>)>::default();
    f.serial.attach(Some(Box::new(Wire {
        coming: b"a\nb\rc\nd".to_vec(),
        sent: sent.clone(),
        waits: waits.clone(),
    })));
    // A file has the bytes as they are.
    let h = open(&mut f, "/dev/serial", MODE_READ);
    let mut buf = [0; 4];
    assert_eq!(f.read(h, &mut buf, &mut NoConsole), Ok(4));
    assert_eq!(
        (&buf, &waits.borrow()[..]),
        (b"a\nb\r", &[true, false, false, false][..])
    );
    f.close(h).unwrap();
    let h = open(&mut f, "/dev/serial", MODE_WRITE);
    f.write(h, b"x\r\n", &mut NoConsole).unwrap();
    f.close(h).unwrap();
    // A redirect has text.
    f.redirect_in(b"/dev/serial").unwrap();
    f.redirect_out(b"/dev/serial", false).unwrap();
    assert_eq!(f.redirects(), (true, true));
    assert_eq!([(); 4].map(|()| f.get()), *b"c\rd\x04");
    f.put(b'y');
    f.put(b'\r');
    f.stage_done();
    assert_eq!(*sent.borrow(), b"x\r\ny\n");
}
