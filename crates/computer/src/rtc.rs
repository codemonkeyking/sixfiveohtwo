//! The real-time clock (ADR 0075) gives programs the host's local date and
//! time. A store to `RTC_SNAP` captures the time once; loads of the other
//! registers return that capture, so the fields always agree. All fields are
//! binary. Before the first capture every register reads $00.

use jiff::ZonedDateTime;

/// Store: capture; load: $00.
pub const RTC_SNAP: u16 = 0x08b0;
pub const RTC_YEAR_L: u16 = 0x08b1;
pub const RTC_YEAR_H: u16 = 0x08b2;
/// 1-12.
pub const RTC_MONTH: u16 = 0x08b3;
/// 1-31.
pub const RTC_DAY: u16 = 0x08b4;
/// 0-23.
pub const RTC_HOUR: u16 = 0x08b5;
/// 0-59, as the seconds.
pub const RTC_MIN: u16 = 0x08b6;
pub const RTC_SEC: u16 = 0x08b7;
pub const RTC_LAST: u16 = RTC_SEC;

/// A date and time of day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl LocalTime {
    /// The host's time in its time zone.
    pub fn now() -> Self {
        let now = ZonedDateTime::now();
        // Each is in its range, which is never below zero from here on.
        LocalTime {
            year: now.year() as u16,
            month: now.month() as u8,
            day: now.day() as u8,
            hour: now.hour() as u8,
            minute: now.minute() as u8,
            second: now.second() as u8,
        }
    }
}

pub(crate) struct Clock {
    pub now: Box<dyn FnMut() -> LocalTime>,
    regs: [u8; (RTC_LAST - RTC_SNAP + 1) as usize],
}

impl Clock {
    pub fn new() -> Self {
        Clock {
            now: Box::new(LocalTime::now),
            regs: Default::default(),
        }
    }

    pub fn load(&self, addr: u16) -> u8 {
        self.regs[usize::from(addr - RTC_SNAP)]
    }

    pub fn store(&mut self, addr: u16) {
        if addr == RTC_SNAP {
            let t = (self.now)();
            let [low, high] = t.year.to_le_bytes();
            self.regs = [0, low, high, t.month, t.day, t.hour, t.minute, t.second];
        }
    }
}
