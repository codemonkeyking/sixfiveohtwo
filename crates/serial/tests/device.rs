//! The line to a serial device (ADR 0201). A pair of sockets stands for the
//! device, as nothing here depends on what is behind the bytes.
#![cfg(unix)]

use std::fs;
use std::io::{Read, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::thread;
use std::time::{Duration, Instant};

use six_computer::serial::Line;
use six_serial::Wire;

fn device() -> (Wire, UnixStream) {
    let (ours, theirs) = UnixStream::pair().unwrap();
    theirs
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    (Wire::over(ours.try_clone().unwrap(), ours), theirs)
}

fn until(mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < end, "it does not happen");
        thread::yield_now();
    }
}

#[test]
fn every_byte_goes_both_ways() {
    let (mut line, mut device) = device();
    assert!(line.connected() && line.has_room() && line.listens().is_none());
    let all: Vec<u8> = (0..=255).collect();
    device.write_all(&all).unwrap();
    for &b in &all {
        assert_eq!(line.receive(true), Some(b));
        line.send(b, true);
    }
    let mut got = [0; 256];
    device.read_exact(&mut got).unwrap();
    assert_eq!(got[..], all);
}

#[test]
fn an_unplugged_device_hangs_up_after_its_last_byte() {
    let (mut line, mut device) = device();
    device.write_all(b"A").unwrap();
    device.shutdown(Shutdown::Both).unwrap();
    until(|| !line.connected());
    assert_eq!(line.receive(false), Some(b'A'));
    assert_eq!((line.receive(true), line.receive(true)), (None, None));
    line.send(b'x', true); // nobody hears it
}

#[test]
fn a_full_queue_waits_until_the_device_reads() {
    let (mut line, mut device) = device();
    let n = 1 << 20;
    let reader = thread::spawn(move || {
        let mut all = vec![0; n];
        device.read_exact(&mut all).unwrap();
        all
    });
    (0..n).for_each(|i| line.send(i as u8, true));
    let all = reader.join().unwrap();
    assert!(all.iter().enumerate().all(|(i, &b)| b == i as u8));
}

#[test]
fn a_full_queue_drops_what_does_not_wait() {
    let (mut line, _device) = device();
    until(|| {
        line.send(b'a', false);
        !line.has_room()
    });
    let start = Instant::now();
    line.stop_when(move || start.elapsed() > Duration::from_millis(50));
    line.send(b'b', false);
    line.send(b'b', true);
    assert!(start.elapsed() > Duration::from_millis(50));
}

#[test]
fn the_end_waits_for_what_was_sent() {
    let (mut line, mut device) = device();
    let n = 60_000;
    (0..n).for_each(|_| line.send(b'z', true));
    let reader = thread::spawn(move || {
        let mut all = vec![0; n];
        device.read_exact(&mut all).map(|()| all)
    });
    drop(line);
    assert_eq!(reader.join().unwrap().unwrap(), vec![b'z'; n]);
}

#[test]
fn a_path_that_is_not_there() {
    let err = Wire::device("/dev/cu.none").err().unwrap();
    assert!(err.starts_with("/dev/cu.none: "), "{err}");
}

#[test]
fn an_ordinary_file_is_refused_and_left_alone() {
    let path = std::env::temp_dir().join(format!("six-serial-{}", std::process::id()));
    fs::write(&path, "text").unwrap();
    let name = path.to_str().unwrap();
    let err = Wire::device(name).err().unwrap();
    let text = fs::read(&path).unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(err, format!("{name}: not a serial device"));
    assert_eq!(text, b"text");
}
