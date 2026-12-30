use six_dcc::{Fault, Packet, STOP, TURNOUTS, format, parse, read, turnout};

fn thrown(number: u16) -> Packet {
    Packet::Turnout {
        number,
        closed: false,
        on: true,
    }
}

#[test]
fn turnouts_worked_out_by_hand() {
    // Decoder 1, its first pair: 10_000001, then 1_111_1_00_R.
    assert_eq!(turnout(1, false, true), Some([0x81, 0xf8, 0x79]));
    assert_eq!(turnout(1, true, true), Some([0x81, 0xf9, 0x78]));
    assert_eq!(turnout(1, false, false), Some([0x81, 0xf0, 0x71]));
    // Decoder 3, its last pair.
    assert_eq!(turnout(12, false, true), Some([0x83, 0xfe, 0x7d]));
    // Decoder 64 has only a bit in the second byte, where it is 0: 1_110_1_00_0.
    assert_eq!(turnout(253, false, true), Some([0x80, 0xe8, 0x68]));
    // Decoder 510, the last pair.
    assert_eq!(turnout(2040, true, true), Some([0xbe, 0x8f, 0x31]));
}

#[test]
fn every_turnout_is_read_as_it_was_built() {
    for number in 1..=TURNOUTS {
        for (closed, on) in [(false, false), (false, true), (true, false), (true, true)] {
            let packet = turnout(number, closed, on).unwrap();
            let same = Packet::Turnout { number, closed, on };
            assert_eq!(read(&packet), Ok(same), "{packet:02x?}");
        }
    }
    assert_eq!(
        (turnout(0, true, true), turnout(2041, true, true)),
        (None, None)
    );
}

#[test]
fn packets_for_all() {
    assert_eq!(read(&[0xff, 0x00, 0xff]), Ok(Packet::Idle));
    assert_eq!(read(&STOP), Ok(Packet::Stop));
    // The same with a direction, and a stop that is not at once.
    assert_eq!(read(&[0x00, 0x41, 0x41]), Ok(Packet::Stop));
    assert_eq!(read(&[0x00, 0x70, 0x70]), Ok(Packet::Other));
    // A reset, and the address of all turnouts.
    assert_eq!(read(&[0x00, 0x00, 0x00]), Ok(Packet::Other));
    assert_eq!(read(&[0xbf, 0x88, 0x37]), Ok(Packet::Other));
}

#[test]
fn packets_for_others() {
    // Engine 3 at a speed, engine 1234 with 128 steps, and a signal.
    for packet in [
        &[0x03, 0x74, 0x77][..],
        &[0xc4, 0xd2, 0x3f, 0x90, 0xb9],
        &[0x81, 0x71, 0x02, 0xf2],
        &[0x80, 0xf8, 0x78],
    ] {
        assert_eq!(read(packet), Ok(Packet::Other), "{packet:02x?}");
    }
}

#[test]
fn packets_with_a_fault() {
    assert_eq!(read(&[0x81, 0xf8, 0x78]), Err(Fault::Check(1)));
    assert_eq!(read(&[0x81, 0x81]), Err(Fault::Length(2)));
    assert_eq!(read(&[0; 7]), Err(Fault::Length(7)));
    assert_eq!(read(&[]), Err(Fault::Length(0)));
}

#[test]
fn lines_of_text() {
    assert_eq!(parse("81 F8 79"), Ok(vec![0x81, 0xf8, 0x79]));
    assert_eq!(
        parse("  81\tf8 79 # 1 thrown\r"),
        Ok(vec![0x81, 0xf8, 0x79])
    );
    assert_eq!(parse("# nothing"), Ok(vec![]));
    assert_eq!(parse("81 G8"), Err("G8".into()));
    assert_eq!(parse("81 +8"), Err("+8".into()));
    assert_eq!(parse("81F8"), Err("81F8".into()));
    let packet = turnout(1, false, true).unwrap();
    assert_eq!(format(&packet), "81 F8 79\n");
    assert_eq!(read(&parse(&format(&packet)).unwrap()), Ok(thrown(1)));
}
