//! The joystick and mouse port (ADR 0157, ADR 0188).
mod common;

use common::*;
use six_computer::Computer;
use six_computer::pad::*;

fn bytes<const N: usize>(m: &mut Computer, first: u16) -> [u8; N] {
    std::array::from_fn(|i| m.load(first + i as u16))
}

#[test]
fn the_stick_reads_what_is_held() {
    let mut m = machine();
    let pad = m.cpu.bus.pad();
    assert_eq!(bytes(&mut m, JOY_STK), [0; 16]);
    pad.press_stick(JOY_UP);
    pad.press_stick(JOY_RIGHT);
    assert_eq!(bytes(&mut m, JOY_STK), [0x09, 0x09]);
    pad.release_stick(JOY_UP);
    assert_eq!(bytes(&mut m, JOY_STK), [0x08, 0x09]);
}

#[test]
fn a_tap_waits_until_it_is_acknowledged() {
    let mut m = machine();
    let pad = m.cpu.bus.pad();
    pad.press_stick(JOY_FIRE);
    pad.release_stick(JOY_FIRE);
    assert_eq!(bytes(&mut m, JOY_STK), [0, JOY_FIRE]);
    m.store(JOY_HIT, 0xff);
    assert_eq!(bytes(&mut m, JOY_STK), [0, 0]);
    // What is held already is not pressed again.
    pad.press_stick(JOY_LEFT);
    m.store(JOY_HIT, 0);
    pad.press_stick(JOY_LEFT);
    assert_eq!(bytes(&mut m, JOY_STK), [JOY_LEFT, 0]);
}

#[test]
fn the_mouse_has_a_pixel_and_a_cell() {
    let mut m = machine();
    let pad = m.cpu.bus.pad();
    for (at, want) in [
        ((0.0, 0.0), [0, 0, 0, 0, 0]),
        ((0.5, 0.5), [160, 0, 100, 40, 12]),
        ((0.99999, 0.99999), [0x3f, 1, 199, 79, 23]),
        // Rounding must not leave the picture.
        ((1.0, 1.0), [0x3f, 1, 199, 79, 23]),
    ] {
        pad.point(Some(at));
        assert_eq!(m.load(MOU_BTN), MOU_ON);
        assert_eq!(bytes(&mut m, MOU_X), want, "{at:?}");
    }
    pad.point(None);
    assert_eq!(m.load(MOU_BTN), 0);
    assert_eq!(bytes(&mut m, MOU_X), [0x3f, 1, 199, 79, 23]);
}

#[test]
fn a_load_of_the_column_captures_the_place() {
    let mut m = machine();
    let pad = m.cpu.bus.pad();
    pad.point(Some((0.9, 0.5)));
    assert_eq!(m.load(MOU_X), 32);
    pad.point(Some((0.0, 0.0)));
    assert_eq!(bytes(&mut m, MOU_X_H), [1, 100, 72, 12]);
    assert_eq!(bytes(&mut m, MOU_X), [0; 5]);
}

#[test]
fn a_button_counts_only_on_the_picture() {
    let mut m = machine();
    let pad = m.cpu.bus.pad();
    pad.press_button(MOU_LEFT);
    assert_eq!(bytes(&mut m, MOU_BTN), [0, 0]);
    pad.point(Some((0.1, 0.1)));
    pad.press_button(MOU_LEFT);
    pad.press_button(MOU_RIGHT);
    // It is still held where the pointer leaves the picture.
    pad.point(None);
    pad.release_button(MOU_RIGHT);
    assert_eq!(bytes(&mut m, MOU_BTN), [0x01, 0x03]);
    m.store(MOU_HIT, 0);
    assert_eq!(bytes(&mut m, MOU_BTN), [0x01, 0x00]);
}

#[test]
fn the_rest_of_the_slot_is_read_only_or_free() {
    let mut m = machine();
    for addr in JOY_STK..=PAD_LAST {
        m.store(addr, 0xff);
    }
    let mut want = [0; 16];
    want[usize::from(JOY_CTL - JOY_STK)] = JOY_ONLY;
    want[usize::from(MOU_CTL - JOY_STK)] = MOU_TYPED;
    assert_eq!(bytes(&mut m, JOY_STK), want);
    assert!(m.cpu.bus.pad().only());
}

#[test]
fn a_reset_forgets_what_was_pressed_but_not_what_is_held() {
    let mut m = machine();
    let pad = m.cpu.bus.pad();
    pad.point(Some((0.0, 0.0)));
    pad.press_stick(JOY_DOWN);
    pad.press_button(MOU_MIDDLE);
    m.store(JOY_CTL, JOY_ONLY);
    m.cpu.bus.reset_pad();
    assert_eq!(bytes(&mut m, JOY_STK), [JOY_DOWN, 0, 0]);
    assert_eq!(bytes(&mut m, MOU_BTN), [MOU_ON | MOU_MIDDLE, 0]);
    assert!(!pad.only());
    pad.release();
    assert_eq!(bytes(&mut m, JOY_STK), [0; 6]);
}

#[test]
fn the_wheel_counts_whole_rows_on_the_picture() {
    let mut m = Computer::new();
    let pad = m.cpu.bus.pad();
    pad.turn(2.0);
    assert_eq!(m.load(MOU_WHL), 0, "off the picture");
    pad.point(Some((0.5, 0.5)));
    for (rows, want) in [(1.0, 1), (0.5, 1), (0.5, 2), (-3.25, 0xff), (-0.75, 0xfe)] {
        pad.turn(rows);
        assert_eq!(m.load(MOU_WHL), want, "{rows}");
    }
    m.store(MOU_WHL, 9);
    assert_eq!(m.load(MOU_WHL), 0);
    pad.turn(1000.0);
    assert_eq!(m.load(MOU_WHL), 127);
    pad.turn(-1000.0);
    assert_eq!(m.load(MOU_WHL), 0x80);
    m.cpu.bus.reset_pad();
    assert_eq!(m.load(MOU_WHL), 0);
}

/// One key until the program has looked, however much the wheel turns.
#[test]
fn the_mouse_can_be_typed() {
    let mut m = Computer::new();
    let pad = m.cpu.bus.pad();
    pad.point(Some((0.5, 0.5)));
    assert!(!pad.press_button(MOU_LEFT) && !pad.turn(1.0));
    m.store(MOU_CTL, MOU_TYPED);
    assert_eq!(m.load(MOU_CTL), MOU_TYPED);
    assert!(!pad.press_button(MOU_LEFT), "it is held");
    pad.release_button(MOU_LEFT);
    assert!(pad.press_button(MOU_LEFT) && !pad.turn(1.0));
    m.store(MOU_HIT, 0);
    assert!(!pad.turn(0.5) && pad.turn(0.5) && !pad.turn(1.0));
    m.store(MOU_WHL, 0);
    assert!(pad.turn(1.0));
    // A key that found no room is not on its way.
    pad.not_typed();
    assert!(pad.turn(1.0));
    m.cpu.bus.reset_pad();
    assert!(!pad.turn(1.0));
    assert_eq!(m.load(MOU_CTL), 0);
}

#[test]
fn a_gamepad_and_the_keys_are_one_stick() {
    let mut m = Computer::new();
    let pad = m.cpu.bus.pad();
    pad.hold(JOY_LEFT | JOY_FIRE);
    pad.press_stick(JOY_LEFT);
    assert_eq!(m.load(JOY_STK), JOY_LEFT | JOY_FIRE);
    m.store(JOY_HIT, 0);
    pad.hold(JOY_UP);
    assert_eq!(
        (m.load(JOY_STK), m.load(JOY_HIT)),
        (JOY_LEFT | JOY_UP, JOY_UP)
    );
    // The window loses the focus: the gamepad still tells of its releases.
    pad.release();
    assert_eq!(m.load(JOY_STK), JOY_UP);
    pad.hold(0);
    assert_eq!(m.load(JOY_STK), 0);
}
