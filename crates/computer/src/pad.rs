//! The joystick and mouse port (ADR 0157). The window tells a `Pad` what is
//! held and where the pointer is; programs read it. Ones are pressed.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Load: the directions and fire that are held.
pub const JOY_STK: u16 = 0x08e0;
/// Load: those pressed since the last store here.
pub const JOY_HIT: u16 = 0x08e1;
/// Bit 0: the keys of the stick are not typed.
pub const JOY_CTL: u16 = 0x08e2;
/// Load: the buttons that are held, and bit 7 while the pointer is on the
/// picture.
pub const MOU_BTN: u16 = 0x08e4;
/// Load: the buttons pressed since the last store here.
pub const MOU_HIT: u16 = 0x08e5;
/// Hires column; a load captures the place for the four bytes after it.
pub const MOU_X: u16 = 0x08e6;
pub const MOU_X_H: u16 = 0x08e7;
/// Hires row.
pub const MOU_Y: u16 = 0x08e8;
/// Text column and row.
pub const MOU_COL: u16 = 0x08e9;
pub const MOU_ROW: u16 = 0x08ea;
pub const PAD_LAST: u16 = 0x08ef;

pub const JOY_UP: u8 = 0x01;
pub const JOY_DOWN: u8 = 0x02;
pub const JOY_LEFT: u8 = 0x04;
pub const JOY_RIGHT: u8 = 0x08;
pub const JOY_FIRE: u8 = 0x10;
pub const JOY_ONLY: u8 = 0x01;

pub const MOU_LEFT: u8 = 0x01;
pub const MOU_RIGHT: u8 = 0x02;
pub const MOU_MIDDLE: u8 = 0x04;
pub const MOU_ON: u8 = 0x80;

/// Switches that are held, and those pressed since they were acknowledged.
#[derive(Default)]
struct Switches {
    held: u8,
    hit: u8,
}

impl Switches {
    fn press(&mut self, bits: u8) {
        self.hit |= bits & !self.held;
        self.held |= bits;
    }
}

#[derive(Default)]
struct State {
    stick: Switches,
    buttons: Switches,
    only: bool,
    on_picture: bool,
    /// The place in the picture, from 0 to 1.
    at: (f64, f64),
}

/// What the operator holds. Clones share it, also between threads.
#[derive(Clone, Default)]
pub struct Pad(Arc<Mutex<State>>);

impl Pad {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn press_stick(&self, bits: u8) {
        self.state().stick.press(bits);
    }

    pub fn release_stick(&self, bits: u8) {
        self.state().stick.held &= !bits;
    }

    /// A button counts only if it goes down on the picture.
    pub fn press_button(&self, bits: u8) {
        let mut state = self.state();
        if state.on_picture {
            state.buttons.press(bits);
        }
    }

    pub fn release_button(&self, bits: u8) {
        self.state().buttons.held &= !bits;
    }

    /// Moves the pointer to a place in the picture, each part from 0 to 1, or
    /// off the picture.
    pub fn point(&self, at: Option<(f64, f64)>) {
        let mut state = self.state();
        state.on_picture = at.is_some();
        state.at = at.unwrap_or(state.at);
    }

    /// Releases all, when nobody would tell of a release.
    pub fn release(&self) {
        let mut state = self.state();
        (state.stick.held, state.buttons.held) = (0, 0);
        state.on_picture = false;
    }

    /// Whether the keys of the stick are not to be typed.
    pub fn only(&self) -> bool {
        self.state().only
    }
}

/// The registers.
#[derive(Default)]
pub(crate) struct Port {
    pub pad: Pad,
    /// `MOU_X_H` to `MOU_ROW`, as captured.
    place: [u8; 4],
}

impl Port {
    /// Captures the place, and gives the low byte of the column.
    fn capture(&mut self) -> u8 {
        let (x, y) = self.pad.state().at;
        // The last pixel ends at 1.
        let part = |at: f64, n: u16| ((at * f64::from(n)) as u16).min(n - 1);
        let [low, high] = part(x, 320).to_le_bytes();
        let [row, column, line] = [part(y, 200), part(x, 80), part(y, 24)].map(|n| n as u8);
        self.place = [high, row, column, line];
        low
    }

    pub fn load(&mut self, addr: u16) -> u8 {
        let state = self.pad.state();
        match addr {
            JOY_STK => state.stick.held,
            JOY_HIT => state.stick.hit,
            JOY_CTL => u8::from(state.only),
            MOU_BTN => state.buttons.held | if state.on_picture { MOU_ON } else { 0 },
            MOU_HIT => state.buttons.hit,
            MOU_X => {
                drop(state);
                self.capture()
            }
            MOU_X_H..=MOU_ROW => self.place[usize::from(addr - MOU_X_H)],
            _ => 0,
        }
    }

    pub fn store(&mut self, addr: u16, value: u8) {
        let mut state = self.pad.state();
        match addr {
            JOY_HIT => state.stick.hit = 0,
            JOY_CTL => state.only = value & JOY_ONLY != 0,
            MOU_HIT => state.buttons.hit = 0,
            _ => {}
        }
    }

    /// Forgets what a program left. What is held stays so.
    pub fn reset(&mut self) {
        let mut state = self.pad.state();
        (state.stick.hit, state.buttons.hit) = (0, 0);
        state.only = false;
    }
}
