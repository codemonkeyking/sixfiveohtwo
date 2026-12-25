use std::cell::Cell;
use std::rc::Rc;
use std::thread;
use std::time::Duration;

use go65_clock::{Clock, DEFAULT_HZ, InvalidRate, MAX_LAG};

const MS: Duration = Duration::from_millis(1);

/// A 1 MHz clock whose host is behind by `lag`, and the last time it slept.
fn lagging(lag: Duration) -> (Clock, Rc<Cell<Duration>>) {
    let slept = Rc::new(Cell::new(Duration::ZERO));
    let seen = Rc::clone(&slept);
    let mut c = Clock::with_sleep(move |d| seen.set(d));
    c.set_hz(1_000_000).unwrap();
    c.start(0);
    thread::sleep(lag);
    (c, slept)
}

#[test]
fn the_rate_can_be_set_above_zero() {
    let mut c = Clock::default();
    assert_eq!((c.hz(), DEFAULT_HZ), (1_023_000, 1_023_000));
    c.set_hz(1000).unwrap();
    for hz in [0, -5] {
        assert_eq!(c.set_hz(hz), Err(InvalidRate(hz)));
    }
    assert_eq!(c.hz(), 1000);
    assert_eq!(InvalidRate(0).to_string(), "invalid clock rate: 0");
}

#[test]
fn sync_sleeps_the_time_that_is_left() {
    let (mut c, slept) = lagging(Duration::ZERO);
    c.sync(20_000);
    assert!(slept.get() > 10 * MS && slept.get() <= 20 * MS);
}

#[test]
fn sync_really_sleeps_by_default() {
    let mut c = Clock::new();
    c.set_hz(1_000_000).unwrap();
    c.start(5);
    let start = std::time::Instant::now();
    c.sync(5005);
    assert!(start.elapsed() > 4 * MS);
}

#[test]
fn a_short_lag_is_kept_and_made_good() {
    let (mut c, slept) = lagging(MAX_LAG / 2);
    c.sync(1000);
    assert_eq!(slept.get(), Duration::ZERO);
    // A frame that is half as long still does not wait.
    c.sync(1000 + (MAX_LAG / 4).as_micros() as u64);
    assert_eq!(slept.get(), Duration::ZERO);
}

// The speaker keeps 200 ms in reserve. A stall that uses up most of it has to
// be made good, or the next one breaks the sound.
#[test]
fn a_lag_the_speaker_covers_is_made_good() {
    let (mut c, slept) = lagging(150 * MS);
    c.sync(1000);
    c.sync(101_000);
    assert_eq!(slept.get(), Duration::ZERO);
}

#[test]
fn a_long_lag_is_dropped() {
    let (mut c, slept) = lagging(2 * MAX_LAG);
    c.sync(1000);
    assert_eq!(slept.get(), Duration::ZERO);
    c.sync(21_000);
    assert!(slept.get() > 5 * MS && slept.get() <= 20 * MS);
}

#[test]
fn cycles_that_go_back_start_again_from_there() {
    let (mut c, slept) = lagging(Duration::ZERO);
    c.start(1_000_000);
    c.sync(500);
    assert_eq!(slept.get(), Duration::ZERO);
    c.sync(20_500);
    assert!(slept.get() > 10 * MS && slept.get() <= 20 * MS);
}
