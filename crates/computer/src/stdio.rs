//! The standard-I/O port (ADR 0068) lets the OS redirect kernal character
//! output and key input to host files. CHROUT, COUT, and RDKEY test `STD_STAT`
//! with BIT: bit 7 means output goes to `STD_PUT`, bit 6 means input comes from
//! `STD_GET`. Bit 0 is the hold bit, which a program sets to reach the real
//! screen and keyboard while a redirect is on.

/// Read: status; store: bit 0 sets hold.
pub const STD_STAT: u16 = 0x08a0;
/// Store: append a byte to the output file.
pub const STD_PUT: u16 = 0x08a1;
/// Read: next byte of the input file.
pub const STD_GET: u16 = 0x08a2;

/// Output is redirected and hold is off.
pub const STD_OUT: u8 = 0x80;
/// Input is redirected and hold is off.
pub const STD_IN: u8 = 0x40;
pub const STD_HOLD: u8 = 0x01;

/// The host side of the port, served by the mounted root.
pub trait StdIo {
    /// Whether output and input are redirected.
    fn redirects(&self) -> (bool, bool);
    /// Appends one output byte; the host turns Return into LF.
    fn put(&mut self, b: u8);
    /// The next input byte, LF as Return and $04 at the end.
    fn get(&mut self) -> u8;
}

#[derive(Default)]
pub(crate) struct Port {
    pub host: Option<Box<dyn StdIo>>,
    pub hold: bool,
}

impl Port {
    pub fn set_hold(&mut self, on: bool) {
        self.hold = on && self.host.is_some();
    }

    pub fn status(&self) -> u8 {
        let Some(host) = &self.host else { return 0 };
        if self.hold {
            return STD_HOLD;
        }
        let (output, input) = host.redirects();
        (if output { STD_OUT } else { 0 }) | (if input { STD_IN } else { 0 })
    }

    pub fn load(&mut self, addr: u16) -> u8 {
        match (addr, &mut self.host) {
            (STD_STAT, _) => self.status(),
            (STD_GET, Some(host)) => host.get(),
            _ => 0,
        }
    }

    pub fn store(&mut self, addr: u16, value: u8) {
        match (addr, &mut self.host) {
            (STD_STAT, _) => self.set_hold(value & STD_HOLD != 0),
            (STD_PUT, Some(host)) => host.put(value),
            _ => {}
        }
    }
}
