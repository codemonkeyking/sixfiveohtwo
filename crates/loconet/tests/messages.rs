//! Messages worked out by hand, and a few as a real railroad sends them.

use six_loconet::{Message, Reader, TURNOUTS, stop, turnout};

/// What the reader makes of these bytes; `None` is an error.
fn read(bytes: &[u8]) -> Vec<Option<Message>> {
    let mut reader = Reader::default();
    let all = bytes.iter().filter_map(|&b| reader.take(b));
    all.map(Result::ok).collect()
}

fn moved(number: u16, closed: bool, on: bool) -> Option<Message> {
    Some(Message::Turnout { number, closed, on })
}

#[test]
fn power_and_stop() {
    let got = read(&[0x83, 0x7c, 0x82, 0x7d, 0x85, 0x7a]);
    let want = [Message::Power(true), Message::Power(false), Message::Stop];
    assert_eq!(got, want.map(Some));
}

#[test]
fn a_throttle_closes_and_throws_turnout_1() {
    let bytes = [
        0xb0, 0x00, 0x30, 0x7f, 0xb0, 0x00, 0x20, 0x6f, // closed, and its output off
        0xb0, 0x00, 0x10, 0x5f, 0xb0, 0x00, 0x00, 0x4f,
    ];
    let want = [(true, true), (true, false), (false, true), (false, false)];
    assert_eq!(read(&bytes), want.map(|(closed, on)| moved(1, closed, on)));
}

#[test]
fn all_turnouts_there_and_back() {
    for number in 1..=TURNOUTS {
        for (closed, on) in [(false, false), (false, true), (true, false), (true, true)] {
            let bytes = turnout(number, closed, on).unwrap();
            assert_eq!(read(&bytes), [moved(number, closed, on)]);
        }
    }
    assert_eq!(turnout(12, false, true), Some([0xb0, 0x0b, 0x10, 0x54]));
    assert_eq!(
        (turnout(0, true, true), turnout(TURNOUTS + 1, true, true)),
        (None, None)
    );
    assert_eq!(read(&stop()), [Some(Message::Stop)]);
}

#[test]
fn a_turnout_that_answers_a_question() {
    // What is turnout 1? Closed. The next answer is to no question.
    let bytes = [0xbc, 0x00, 0x00, 0x43, 0xb4, 0x3c, 0x30, 0x47];
    let other = Some(Message::Other);
    assert_eq!(read(&bytes), [other, moved(1, true, true)]);
    assert_eq!(read(&bytes[4..]), [other]);
    // An answer to something else.
    assert_eq!(read(&[0xb4, 0x3b, 0x00, 0x70]), [other]);
}

#[test]
fn a_turnout_that_reports_its_outputs() {
    // Closed is on, thrown is on, neither is, and the form for contacts.
    let report = |b: u8| [0xb1, 0x0b, b, !(0xb1 ^ 0x0b ^ b)];
    assert_eq!(read(&report(0x20)), [moved(12, true, true)]);
    assert_eq!(read(&report(0x10)), [moved(12, false, true)]);
    for b in [0x00, 0x30, 0x50, 0x70] {
        assert_eq!(read(&report(b)), [Some(Message::Other)], "{b:02X}");
    }
}

#[test]
fn slot_data_has_the_power() {
    let older = |slot: u8, track: u8| {
        let mut m = vec![
            0xe7, 0x0e, slot, 0x33, 0x40, 0, 0x10, track, 0, 0x42, 0x08, 0x61, 0x52,
        ];
        m.push(m.iter().fold(0xff, |sum, b| sum ^ b));
        m
    };
    let newer = |slot: u8, track: u8| {
        let mut m = vec![0; 20];
        m[..8].copy_from_slice(&[0xe6, 0x15, 0, slot, 0x03, 0x08, 0, track]);
        m.push(m.iter().fold(0xff, |sum, b| sum ^ b));
        m
    };
    for (track, on) in [(0x47, true), (0x46, false)] {
        assert_eq!(read(&older(13, track)), [Some(Message::Power(on))]);
        assert_eq!(read(&newer(13, track)), [Some(Message::Power(on))]);
    }
    // These slots are no engines: they have the clock and settings.
    for slot in [0, 0x78, 0x7b, 0x7f] {
        assert_eq!(read(&older(slot, 0x47)), [Some(Message::Other)]);
        assert_eq!(read(&newer(slot, 0x47)), [Some(Message::Other)]);
    }
}

#[test]
fn others_are_good_messages() {
    let speed = [0xd5, 0x00, 0x0d, 0x61, 0x0b, 0x4d];
    let sensor = [0xb2, 0x02, 0x70, 0x3f];
    assert_eq!(
        read(&[&speed[..], &sensor].concat()),
        [Some(Message::Other); 2]
    );
}

#[test]
fn errors_and_what_comes_after_them() {
    let on = Some(Message::Power(true));
    // The middle of a message, a wrong last byte, and one that is cut off.
    assert_eq!(read(&[0x12, 0x34, 0x83, 0x7c]), [None, on]);
    assert_eq!(read(&[0xb0, 0x0b, 0x10, 0x55, 0x83, 0x7c]), [None, on]);
    assert_eq!(read(&[0xb0, 0x0b, 0x83, 0x7c]), [None, on]);
    // A length that no message has.
    for length in [0, 1, 2] {
        assert_eq!(read(&[0xe7, length, 0x83, 0x7c]), [None, on]);
    }
}

#[test]
fn the_bytes_of_the_last_message() {
    let mut reader = Reader::default();
    let bytes = turnout(12, true, true).unwrap();
    assert!(
        bytes
            .iter()
            .filter_map(|&b| reader.take(b))
            .all(|m| m.is_ok())
    );
    assert_eq!(reader.bytes(), bytes);
}
