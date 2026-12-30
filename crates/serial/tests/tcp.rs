//! The line against sockets on this computer.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::time::{Duration, Instant};

use six_computer::serial::Line;
use six_serial::Wire;

/// A line that has called the test.
fn called() -> (Wire, TcpStream) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let line = Wire::open(&listener.local_addr().unwrap().to_string()).unwrap();
    let (stream, _) = listener.accept().unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    (line, stream)
}

fn until(mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < end, "it does not happen");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn take(line: &mut Wire, n: usize) -> Vec<u8> {
    (0..n).map(|_| line.receive(true).unwrap()).collect()
}

#[test]
fn bytes_go_both_ways() {
    let (mut line, mut peer) = called();
    assert!(line.connected() && line.has_room() && line.listens().is_none());
    assert_eq!(line.receive(false), None);
    peer.write_all(b"hello\0\xff").unwrap();
    assert_eq!(take(&mut line, 7), b"hello\0\xff");
    for b in *b"six" {
        line.send(b, false);
    }
    let mut got = [0; 3];
    peer.read_exact(&mut got).unwrap();
    assert_eq!(&got, b"six");
}

#[test]
fn a_hang_up_ends_the_wait_after_the_last_byte() {
    let (mut line, mut peer) = called();
    peer.write_all(b"ab").unwrap();
    peer.shutdown(Shutdown::Both).unwrap();
    assert_eq!(take(&mut line, 2), b"ab");
    assert_eq!((line.receive(true), line.receive(true)), (None, None));
    until(|| !line.connected());
    line.send(b'x', true); // nobody hears it
}

#[test]
fn callers_come_one_after_the_other() {
    let mut line = Wire::open(":0").unwrap();
    let address = line.listens().unwrap();
    assert!(address.ip().is_loopback() && !line.connected());
    for text in [b"one", b"two"] {
        let mut peer = TcpStream::connect(address).unwrap();
        peer.write_all(text).unwrap();
        // The wait is for the next caller too.
        assert_eq!(take(&mut line, 3), text);
        assert!(line.connected());
        line.send(b'!', true);
        let mut got = [0];
        peer.read_exact(&mut got).unwrap();
        assert_eq!(&got, b"!");
        drop(peer);
        assert_eq!(line.receive(true), None);
    }
}

#[test]
fn a_wait_can_be_stopped() {
    let (mut line, _peer) = called();
    let start = Instant::now();
    line.stop_when(move || start.elapsed() > Duration::from_millis(50));
    assert_eq!(line.receive(true), None);
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
fn a_full_queue_drops_or_waits() {
    let (mut line, mut peer) = called();
    // Nobody reads, so the queue and those of TCP fill up.
    let mut sent = 0_usize;
    until(|| {
        while line.has_room() {
            line.send(b'a', false);
            sent += 1;
        }
        std::thread::sleep(Duration::from_millis(20));
        !line.has_room()
    });
    line.send(b'b', false);
    let start = Instant::now();
    line.stop_when(move || start.elapsed() > Duration::from_millis(50));
    line.send(b'b', true);
    assert!(start.elapsed() > Duration::from_millis(50));
    let reader = std::thread::spawn(move || {
        let mut all = Vec::new();
        let _ = peer.read_to_end(&mut all);
        all
    });
    drop(line);
    // Room may have come up just for the last two.
    let all = reader.join().unwrap();
    assert!(
        (sent..=sent + 2).contains(&all.len()),
        "{} of {sent}",
        all.len()
    );
    assert!(all[..sent].iter().all(|&b| b == b'a'));
}

#[test]
fn a_fast_sender_waits_for_the_machine() {
    let (mut line, mut peer) = called();
    let n = 3 << 16;
    let writer = std::thread::spawn(move || {
        let bytes: Vec<u8> = (0..n).map(|i| i as u8).collect();
        peer.write_all(&bytes).unwrap();
    });
    std::thread::sleep(Duration::from_millis(50));
    let got = take(&mut line, n);
    assert!(got.iter().enumerate().all(|(i, &b)| b == i as u8));
    writer.join().unwrap();
}

#[test]
fn the_end_sends_what_is_left() {
    let (mut line, mut peer) = called();
    for b in *b"bye" {
        line.send(b, true);
    }
    drop(line);
    let mut all = Vec::new();
    peer.read_to_end(&mut all).unwrap();
    assert_eq!(all, b"bye");
}

#[test]
fn addresses_that_do_not_work() {
    for address in [":70000", ":x", "127.0.0.1:1", "nowhere"] {
        let err = Wire::open(address).err().unwrap();
        assert!(err.starts_with(&format!("{address}: ")), "{err}");
    }
    let taken = Wire::open(":0").unwrap();
    let port = taken.listens().unwrap().port();
    assert!(Wire::open(&format!(":{port}")).is_err());
}
