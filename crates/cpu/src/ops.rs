//! What the instruction families share.

use crate::table::Mode;
use crate::{Bus, Core, Cpu};

impl Core {
    pub(crate) fn set_nz(&mut self, value: u8) -> u8 {
        self.n = value & 0x80 != 0;
        self.z = value == 0;
        value
    }

    pub(crate) fn load_a(&mut self, value: u8) {
        self.a = self.set_nz(value);
    }

    pub(crate) fn load_x(&mut self, value: u8) {
        self.x = self.set_nz(value);
    }

    pub(crate) fn load_y(&mut self, value: u8) {
        self.y = self.set_nz(value);
    }

    pub(crate) fn pack_status(&self) -> u8 {
        0x30 | u8::from(self.c)
            | u8::from(self.z) << 1
            | u8::from(self.i) << 2
            | u8::from(self.d) << 3
            | u8::from(self.v) << 6
            | u8::from(self.n) << 7
    }

    pub(crate) fn unpack_status(&mut self, value: u8) {
        self.c = value & 0x01 != 0;
        self.z = value & 0x02 != 0;
        self.i = value & 0x04 != 0;
        self.d = value & 0x08 != 0;
        self.v = value & 0x40 != 0;
        self.n = value & 0x80 != 0;
    }

    /// Adds `value` and carry into A. With D set it follows NMOS 6502
    /// decimal mode (ADR 0057): A and C are BCD-corrected, Z comes from the
    /// binary sum, and N and V come from the intermediate result before the
    /// high-nibble fix.
    pub(crate) fn adc(&mut self, value: u8) {
        if self.d {
            self.decimal_adc(value);
        } else {
            self.binary_adc(value);
        }
    }

    fn binary_adc(&mut self, value: u8) {
        let sum = u16::from(self.a) + u16::from(value) + u16::from(self.c);
        let [result, carry] = sum.to_le_bytes();
        self.v = (self.a ^ result) & (value ^ result) & 0x80 != 0;
        self.c = carry != 0;
        self.load_a(result);
    }

    /// Follows sequences 1 and 2 of Bruce Clark's "Decimal Mode in NMOS 6500
    /// series" (6502.org, appendix A).
    fn decimal_adc(&mut self, value: u8) {
        let carry = i32::from(self.c);
        let mut lo = i32::from(self.a & 0x0f) + i32::from(value & 0x0f) + carry;
        if lo >= 0x0a {
            lo = ((lo + 0x06) & 0x0f) + 0x10;
        }
        let high = |b: u8| i32::from((b & 0xf0).cast_signed());
        let signed = high(self.a) + high(value) + lo;
        let mut full = i32::from(self.a & 0xf0) + i32::from(value & 0xf0) + lo;
        if full >= 0xa0 {
            full += 0x60;
        }
        self.z = self.a.wrapping_add(value).wrapping_add(u8::from(self.c)) == 0;
        self.n = signed & 0x80 != 0;
        self.v = !(-128..=127).contains(&signed);
        self.c = full >= 0x100;
        self.a = full as u8;
    }

    /// Subtracts `value` and the borrow (inverted carry) from A. With D set A
    /// is BCD-corrected while N, V, Z and C keep their binary values, as on
    /// NMOS.
    pub(crate) fn sbc(&mut self, value: u8) {
        let a = self.a;
        let borrow = i32::from(!self.c);
        self.binary_adc(!value);
        if !self.d {
            return;
        }
        let mut lo = i32::from(a & 0x0f) - i32::from(value & 0x0f) - borrow;
        if lo < 0 {
            lo = ((lo - 0x06) & 0x0f) - 0x10;
        }
        let mut full = i32::from(a & 0xf0) - i32::from(value & 0xf0) + lo;
        if full < 0 {
            full -= 0x60;
        }
        self.a = full as u8;
    }

    pub(crate) fn compare(&mut self, left: u8, value: u8) {
        self.c = left >= value;
        self.set_nz(left.wrapping_sub(value));
    }

    pub(crate) fn and(&mut self, value: u8) {
        self.load_a(self.a & value);
    }

    pub(crate) fn ora(&mut self, value: u8) {
        self.load_a(self.a | value);
    }

    pub(crate) fn eor(&mut self, value: u8) {
        self.load_a(self.a ^ value);
    }

    pub(crate) fn bit(&mut self, value: u8) {
        self.n = value & 0x80 != 0;
        self.v = value & 0x40 != 0;
        self.z = self.a & value == 0;
    }

    pub(crate) fn asl(&mut self, value: u8) -> u8 {
        self.c = value & 0x80 != 0;
        self.set_nz(value << 1)
    }

    pub(crate) fn lsr(&mut self, value: u8) -> u8 {
        self.c = value & 0x01 != 0;
        self.set_nz(value >> 1)
    }

    pub(crate) fn rol(&mut self, value: u8) -> u8 {
        let carry_in = u8::from(self.c);
        self.c = value & 0x80 != 0;
        self.set_nz(value << 1 | carry_in)
    }

    pub(crate) fn ror(&mut self, value: u8) -> u8 {
        let carry_in = u8::from(self.c) << 7;
        self.c = value & 0x01 != 0;
        self.set_nz(value >> 1 | carry_in)
    }

    pub(crate) fn inc(&mut self, value: u8) -> u8 {
        self.set_nz(value.wrapping_add(1))
    }

    pub(crate) fn dec(&mut self, value: u8) -> u8 {
        self.set_nz(value.wrapping_sub(1))
    }

    pub(crate) fn branch(&mut self, operand: u16, taken: bool) {
        let next = self.pc.wrapping_add(2);
        self.pc = next;
        if !taken {
            return;
        }
        let offset = (operand as u8).cast_signed();
        self.pc = next.wrapping_add_signed(i16::from(offset));
        self.add_cycles(1);
        if next >> 8 != self.pc >> 8 {
            self.add_cycles(1);
        }
    }

    /// Adds `index` to `base`, and a cycle for a page cross when `extra`.
    fn indexed(&mut self, base: u16, index: u8, extra: bool) -> u16 {
        let addr = base.wrapping_add(u16::from(index));
        if extra && base >> 8 != addr >> 8 {
            self.add_cycles(1);
        }
        addr
    }
}

impl<B: Bus> Cpu<B> {
    fn word_zero_page(&mut self, addr: u8) -> u16 {
        let lo = self.load(u16::from(addr));
        let hi = self.load(u16::from(addr.wrapping_add(1)));
        u16::from_le_bytes([lo, hi])
    }

    pub(crate) fn word(&mut self, addr: u16) -> u16 {
        let lo = self.load(addr);
        let hi = self.load(addr.wrapping_add(1));
        u16::from_le_bytes([lo, hi])
    }

    /// Reads a word whose high byte comes from the same page, as JMP
    /// indirect does on NMOS.
    pub(crate) fn word_same_page(&mut self, addr: u16) -> u16 {
        let [low, page] = addr.to_le_bytes();
        let lo = self.load(addr);
        let hi = self.load(u16::from_le_bytes([low.wrapping_add(1), page]));
        u16::from_le_bytes([lo, hi])
    }

    /// The address an operand names. `extra` adds the cycle that an indexed
    /// read takes across a page.
    pub(crate) fn address(&mut self, operand: u16, mode: Mode, extra: bool) -> u16 {
        let zp = operand as u8;
        let (x, y) = (self.core.x, self.core.y);
        match mode {
            Mode::Zp => u16::from(zp),
            Mode::Zpx => u16::from(zp.wrapping_add(x)),
            Mode::Zpy => u16::from(zp.wrapping_add(y)),
            Mode::Absx => self.core.indexed(operand, x, extra),
            Mode::Absy => self.core.indexed(operand, y, extra),
            Mode::Zpi => self.word_zero_page(zp),
            Mode::Indx => self.word_zero_page(zp.wrapping_add(x)),
            Mode::Indy => {
                let base = self.word_zero_page(zp);
                self.core.indexed(base, self.core.y, extra)
            }
            Mode::Abs
            | Mode::Imp
            | Mode::Acc
            | Mode::Imm
            | Mode::Ind
            | Mode::Absxi
            | Mode::Rel
            | Mode::Zprel => operand,
        }
    }

    /// The value an instruction reads.
    pub(crate) fn read(&mut self, operand: u16, mode: Mode) -> u8 {
        if mode == Mode::Imm {
            return operand as u8;
        }
        let addr = self.address(operand, mode, true);
        self.load(addr)
    }

    pub(crate) fn modify(&mut self, operand: u16, mode: Mode, change: fn(&mut Core, u8) -> u8) {
        let addr = self.address(operand, mode, false);
        let value = self.load(addr);
        let result = change(&mut self.core, value);
        self.store(addr, result);
    }
}
