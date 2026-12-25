mod common;

use common::{CD, RUN_8, RUN_16};
use go65_sound::*;

/// 100 cycles a sample.
const HUNDRED: u16 = 100 * PERIOD_ONE as u16;

/// Checks what is left at a cycle.
#[track_caller]
fn at(line: &mut Timeline, cycle: u64, left: u64, busy: bool) {
    assert_eq!(
        (line.left(cycle), line.busy(cycle)),
        (left, busy),
        "cycle {cycle}"
    );
}

fn timeline(control: u8, period: u16, bytes: u64) -> Timeline {
    let mut l = Timeline::default();
    l.set(0, control, period);
    l.add(0, bytes);
    l
}

#[test]
fn a_sample_is_over_each_period() {
    for (control, size) in [(RUN_8, 1), (RUN_16, 2), (RUN_8 | SAMPLE_STEREO, 2), (CD, 4)] {
        let l = &mut timeline(control, HUNDRED, 10 * size);
        at(l, 0, 10 * size, true);
        at(l, 99, 10 * size, true);
        at(l, 100, 9 * size, true);
        at(l, 999, size, true);
        at(l, 1000, 0, false);
        at(l, 5000, 0, false);
    }
}

#[test]
fn parts_of_a_cycle_count() {
    let l = &mut timeline(RUN_8, 0x5cc8, 1000); // 92.78125 cycles
    at(l, 92_682, 2, true);
    at(l, 92_781, 1, true);
    at(l, 92_782, 0, false);
    // Looking often changes nothing.
    let l = &mut timeline(RUN_8, 0x5cc8, 1000);
    assert!((0..92_782).all(|cycle| l.busy(cycle)));
    at(l, 92_782, 0, false);
}

#[test]
fn it_holds() {
    let l = &mut timeline(RUN_8, HUNDRED, 10);
    l.set(250, 0, HUNDRED);
    at(l, 9000, 8, true);
    l.set(9000, RUN_8, HUNDRED);
    at(l, 9049, 8, true); // half of the third sample was heard
    at(l, 9050, 7, true);
    l.set(9050, RUN_8, 0);
    at(l, 20000, 7, true);
    l.set(20000, RUN_8, HUNDRED / 10);
    at(l, 20070, 0, false);
}

#[test]
fn a_new_period_keeps_the_place_in_the_sample() {
    let l = &mut timeline(RUN_8, HUNDRED, 10);
    l.set(150, RUN_8, 2 * HUNDRED);
    at(l, 299, 9, true);
    at(l, 300, 8, true);
    // A period shorter than what was heard ends the sample at once.
    l.set(450, RUN_8, HUNDRED);
    at(l, 451, 7, true);
}

#[test]
fn a_late_block_starts_when_it_comes_and_one_in_time_leaves_no_gap() {
    let l = &mut timeline(RUN_8, HUNDRED, 10);
    l.add(11_037, 2);
    at(l, 11_136, 2, true);
    at(l, 11_137, 1, true);
    at(l, 11_237, 0, false);
    let l = &mut timeline(RUN_8, HUNDRED, 2);
    l.add(199, 2);
    at(l, 399, 1, true);
    at(l, 400, 0, false);
}

#[test]
fn a_split_sample_is_joined() {
    let l = &mut timeline(CD, HUNDRED, 6);
    at(l, 99, 6, true);
    at(l, 100, 2, false); // half a sample waits for the rest
    l.add(500, 2);
    at(l, 599, 4, true);
    at(l, 600, 0, false);
}

#[test]
fn a_file_is_not_the_program_s() {
    let l = &mut timeline(RUN_8, HUNDRED, 50);
    l.file(130, 7);
    assert!(l.playing(130));
    at(l, 130, 0, true);
    at(l, 829, 0, true);
    at(l, 830, 0, false);
    assert!(!l.playing(830));
    l.add(900, 1);
    at(l, 999, 1, true);
    // An odd byte at the end of a file is dropped with it.
    let l = &mut timeline(RUN_16, HUNDRED, 0);
    l.file(0, 5);
    at(l, 200, 0, false);
    l.add(300, 2);
    at(l, 399, 2, true);
    l.clear(399);
    at(l, 399, 0, false);
    // An empty file is over at once.
    l.file(400, 0);
    at(l, 400, 0, false);
    assert!(!l.playing(400));
}

#[test]
fn a_cycle_that_goes_back_passes_no_time() {
    let l = &mut timeline(RUN_8, HUNDRED, 10);
    at(l, 1_000_050, 0, false);
    l.add(1_000_050, 10);
    at(l, 1_000_100, 10, true);
    at(l, 20, 10, true); // the monitor restored the operator's count
    at(l, 69, 10, true);
    at(l, 70, 9, true);
}

#[test]
fn registers_power_on_within_their_masks() {
    for (reg, value) in (0..).zip(power_on()) {
        assert_eq!(value & !mask(reg), 0, "register {reg:02X}");
    }
    for (reg, want) in [
        (0x05, 0xff),
        (0x06, 0),
        (0x25, 0xff),
        (0x2f, 0),
        (0x30, 0x0f),
    ] {
        assert_eq!(mask(reg), want, "register {reg:02X}");
    }
    for (reg, want) in [
        (0x35, 0xff),
        (0x36, 0),
        (0x40, 7),
        (0x41, 0x0f),
        (0x42, 0xff),
    ] {
        assert_eq!(mask(reg), want, "register {reg:02X}");
    }
    for (reg, want) in [(0x49, 0), (0x4a, 0), (0x4b, 0xff), (0x4f, 0xff), (0x50, 0)] {
        assert_eq!(mask(reg), want, "register {reg:02X}");
    }
}
