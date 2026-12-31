//! What a 65C02 has beyond the NMOS processor, or does in another way: WDC's
//! W65C02S without `WAI` and `STP`. Its cycles are those of
//! github.com/SingleStepTests/65x02, `wdc65c02/v1`.

use crate::table::{Mode, Table, rows};
use crate::{Bus, Core, Cpu};

/// The opcodes that take the place of an NMOS row: decimal flags and a cycle
/// for them in `ADC` and `SBC`, shifts that are faster within a page, and a
/// `JMP` through any address.
const REPLACED: [u8; 21] = [
    0x61, 0x65, 0x69, 0x6d, 0x71, 0x75, 0x79, 0x7d, // ADC
    0xe1, 0xe5, 0xe9, 0xed, 0xf1, 0xf5, 0xf9, 0xfd, // SBC
    0x1e, 0x3e, 0x5e, 0x7e, 0x6c,
];

pub(crate) const fn add<B: Bus>(t: &mut Table<B>) {
    let mut i = 0;
    while i < REPLACED.len() {
        t.remove(REPLACED[i]);
        i += 1;
    }

    rows! { t, row,
        0x02 2 2 "NOP" Imm "incomplete NOP (02 needs an operand byte)" => { do |_, _| {} }
        0x03 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x04 2 5 "TSB" Zp "incomplete TSB zero page (04 needs an operand byte)" => { modify tsb }
        0x07 2 5 "RMB0" Zp "incomplete RMB0 zero page (07 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v & !0x01) }
        0x0b 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x0c 3 6 "TSB" Abs "incomplete TSB absolute (0C needs two operand bytes)" => { modify tsb }
        0x12 2 5 "ORA" Zpi "incomplete ORA (zero page) (12 needs an operand byte)" => { read ora }
        0x13 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x14 2 5 "TRB" Zp "incomplete TRB zero page (14 needs an operand byte)" => { modify trb }
        0x17 2 5 "RMB1" Zp "incomplete RMB1 zero page (17 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v & !0x02) }
        0x1a 1 2 "INC" Acc "incomplete INC A" => { accumulator inc }
        0x1b 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x1c 3 6 "TRB" Abs "incomplete TRB absolute (1C needs two operand bytes)" => { modify trb }
        0x1e 3 6 "ASL" Absx "incomplete ASL absolute,X (1E needs two operand bytes)" => { do |c, o| shift(c, o, Core::asl) }
        0x22 2 2 "NOP" Imm "incomplete NOP (22 needs an operand byte)" => { do |_, _| {} }
        0x23 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x27 2 5 "RMB2" Zp "incomplete RMB2 zero page (27 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v & !0x04) }
        0x2b 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x32 2 5 "AND" Zpi "incomplete AND (zero page) (32 needs an operand byte)" => { read and }
        0x33 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x34 2 4 "BIT" Zpx "incomplete BIT zero page,X (34 needs an operand byte)" => { read bit }
        0x37 2 5 "RMB3" Zp "incomplete RMB3 zero page (37 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v & !0x08) }
        0x3a 1 2 "DEC" Acc "incomplete DEC A" => { accumulator dec }
        0x3b 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x3c 3 4 "BIT" Absx "incomplete BIT absolute,X (3C needs two operand bytes)" => { read bit }
        0x3e 3 6 "ROL" Absx "incomplete ROL absolute,X (3E needs two operand bytes)" => { do |c, o| shift(c, o, Core::rol) }
        0x42 2 2 "NOP" Imm "incomplete NOP (42 needs an operand byte)" => { do |_, _| {} }
        0x43 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x44 2 3 "NOP" Imm "incomplete NOP (44 needs an operand byte)" => { do |_, _| {} }
        0x47 2 5 "RMB4" Zp "incomplete RMB4 zero page (47 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v & !0x10) }
        0x4b 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x52 2 5 "EOR" Zpi "incomplete EOR (zero page) (52 needs an operand byte)" => { read eor }
        0x53 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x54 2 4 "NOP" Imm "incomplete NOP (54 needs an operand byte)" => { do |_, _| {} }
        0x57 2 5 "RMB5" Zp "incomplete RMB5 zero page (57 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v & !0x20) }
        0x5a 1 3 "PHY" Imp "incomplete PHY" => { do |c, _| c.push(c.core.y) }
        0x5b 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x5c 3 8 "NOP" Abs "incomplete NOP (5C needs two operand bytes)" => { do |_, _| {} }
        0x5e 3 6 "LSR" Absx "incomplete LSR absolute,X (5E needs two operand bytes)" => { do |c, o| shift(c, o, Core::lsr) }
        0x61 2 6 "ADC" Indx "incomplete ADC (indirect,X) (61 needs an operand byte)" => { read adc_cmos }
        0x62 2 2 "NOP" Imm "incomplete NOP (62 needs an operand byte)" => { do |_, _| {} }
        0x63 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x64 2 3 "STZ" Zp "incomplete STZ zero page (64 needs an operand byte)" => { do |c, o| clear(c, o, Mode::Zp) }
        0x65 2 3 "ADC" Zp "incomplete ADC zero page (65 needs an operand byte)" => { read adc_cmos }
        0x67 2 5 "RMB6" Zp "incomplete RMB6 zero page (67 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v & !0x40) }
        0x69 2 2 "ADC" Imm "incomplete ADC #oper (69 needs an operand byte)" => { read adc_cmos }
        0x6b 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x6d 3 4 "ADC" Abs "incomplete ADC absolute (6D needs two operand bytes)" => { read adc_cmos }
        0x71 2 5 "ADC" Indy "incomplete ADC (indirect),Y (71 needs an operand byte)" => { read adc_cmos }
        0x72 2 5 "ADC" Zpi "incomplete ADC (zero page) (72 needs an operand byte)" => { read adc_cmos }
        0x73 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x74 2 4 "STZ" Zpx "incomplete STZ zero page,X (74 needs an operand byte)" => { do |c, o| clear(c, o, Mode::Zpx) }
        0x75 2 4 "ADC" Zpx "incomplete ADC zero page,X (75 needs an operand byte)" => { read adc_cmos }
        0x77 2 5 "RMB7" Zp "incomplete RMB7 zero page (77 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v & !0x80) }
        0x79 3 4 "ADC" Absy "incomplete ADC absolute,Y (79 needs two operand bytes)" => { read adc_cmos }
        0x7a 1 4 "PLY" Imp "incomplete PLY" => { do ply }
        0x7b 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x7d 3 4 "ADC" Absx "incomplete ADC absolute,X (7D needs two operand bytes)" => { read adc_cmos }
        0x7e 3 6 "ROR" Absx "incomplete ROR absolute,X (7E needs two operand bytes)" => { do |c, o| shift(c, o, Core::ror) }
        0x82 2 2 "NOP" Imm "incomplete NOP (82 needs an operand byte)" => { do |_, _| {} }
        0x83 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x87 2 5 "SMB0" Zp "incomplete SMB0 zero page (87 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v | 0x01) }
        0x89 2 2 "BIT" Imm "incomplete BIT #oper (89 needs an operand byte)" => { do |c, o| c.core.z = c.core.a & o as u8 == 0 }
        0x8b 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x92 2 5 "STA" Zpi "incomplete STA (zero page) (92 needs an operand byte)" => { write a }
        0x93 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x97 2 5 "SMB1" Zp "incomplete SMB1 zero page (97 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v | 0x02) }
        0x9b 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0x9c 3 4 "STZ" Abs "incomplete STZ absolute (9C needs two operand bytes)" => { do |c, o| clear(c, o, Mode::Abs) }
        0x9e 3 5 "STZ" Absx "incomplete STZ absolute,X (9E needs two operand bytes)" => { do |c, o| clear(c, o, Mode::Absx) }
        0xa3 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0xa7 2 5 "SMB2" Zp "incomplete SMB2 zero page (A7 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v | 0x04) }
        0xab 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0xb2 2 5 "LDA" Zpi "incomplete LDA (zero page) (B2 needs an operand byte)" => { read load_a }
        0xb3 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0xb7 2 5 "SMB3" Zp "incomplete SMB3 zero page (B7 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v | 0x08) }
        0xbb 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0xc2 2 2 "NOP" Imm "incomplete NOP (C2 needs an operand byte)" => { do |_, _| {} }
        0xc3 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0xc7 2 5 "SMB4" Zp "incomplete SMB4 zero page (C7 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v | 0x10) }
        0xd2 2 5 "CMP" Zpi "incomplete CMP (zero page) (D2 needs an operand byte)" => { compare a }
        0xd3 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0xd4 2 4 "NOP" Imm "incomplete NOP (D4 needs an operand byte)" => { do |_, _| {} }
        0xd7 2 5 "SMB5" Zp "incomplete SMB5 zero page (D7 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v | 0x20) }
        0xda 1 3 "PHX" Imp "incomplete PHX" => { do |c, _| c.push(c.core.x) }
        0xdc 3 4 "NOP" Abs "incomplete NOP (DC needs two operand bytes)" => { do |_, _| {} }
        0xe1 2 6 "SBC" Indx "incomplete SBC (indirect,X) (E1 needs an operand byte)" => { read sbc_cmos }
        0xe2 2 2 "NOP" Imm "incomplete NOP (E2 needs an operand byte)" => { do |_, _| {} }
        0xe3 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0xe5 2 3 "SBC" Zp "incomplete SBC zero page (E5 needs an operand byte)" => { read sbc_cmos }
        0xe7 2 5 "SMB6" Zp "incomplete SMB6 zero page (E7 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v | 0x40) }
        0xe9 2 2 "SBC" Imm "incomplete SBC #oper (E9 needs an operand byte)" => { read sbc_cmos }
        0xeb 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0xed 3 4 "SBC" Abs "incomplete SBC absolute (ED needs two operand bytes)" => { read sbc_cmos }
        0xf1 2 5 "SBC" Indy "incomplete SBC (indirect),Y (F1 needs an operand byte)" => { read sbc_cmos }
        0xf2 2 5 "SBC" Zpi "incomplete SBC (zero page) (F2 needs an operand byte)" => { read sbc_cmos }
        0xf3 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0xf4 2 4 "NOP" Imm "incomplete NOP (F4 needs an operand byte)" => { do |_, _| {} }
        0xf5 2 4 "SBC" Zpx "incomplete SBC zero page,X (F5 needs an operand byte)" => { read sbc_cmos }
        0xf7 2 5 "SMB7" Zp "incomplete SMB7 zero page (F7 needs an operand byte)" => { do |c, o| c.modify(o, Mode::Zp, |_, v| v | 0x80) }
        0xf9 3 4 "SBC" Absy "incomplete SBC absolute,Y (F9 needs two operand bytes)" => { read sbc_cmos }
        0xfa 1 4 "PLX" Imp "incomplete PLX" => { do plx }
        0xfb 1 1 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
        0xfc 3 4 "NOP" Abs "incomplete NOP (FC needs two operand bytes)" => { do |_, _| {} }
        0xfd 3 4 "SBC" Absx "incomplete SBC absolute,X (FD needs two operand bytes)" => { read sbc_cmos }
    }

    rows! { t, flow,
        0x0f 3 5 "BBR0" Zprel "incomplete BBR0 (0F needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x01, false) }
        0x1f 3 5 "BBR1" Zprel "incomplete BBR1 (1F needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x02, false) }
        0x2f 3 5 "BBR2" Zprel "incomplete BBR2 (2F needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x04, false) }
        0x3f 3 5 "BBR3" Zprel "incomplete BBR3 (3F needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x08, false) }
        0x4f 3 5 "BBR4" Zprel "incomplete BBR4 (4F needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x10, false) }
        0x5f 3 5 "BBR5" Zprel "incomplete BBR5 (5F needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x20, false) }
        0x6c 3 6 "JMP" Ind "incomplete JMP indirect (6C needs two operand bytes)" => { do |c, o| c.core.pc = c.word(o) }
        0x6f 3 5 "BBR6" Zprel "incomplete BBR6 (6F needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x40, false) }
        0x7c 3 6 "JMP" Absxi "incomplete JMP (absolute,X) (7C needs two operand bytes)" => { do |c, o| c.core.pc = c.word(o.wrapping_add(u16::from(c.core.x))) }
        0x7f 3 5 "BBR7" Zprel "incomplete BBR7 (7F needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x80, false) }
        0x80 2 2 "BRA" Rel "incomplete BRA (80 needs an operand byte)" => { do |c, o| c.core.branch(o, true) }
        0x8f 3 5 "BBS0" Zprel "incomplete BBS0 (8F needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x01, true) }
        0x9f 3 5 "BBS1" Zprel "incomplete BBS1 (9F needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x02, true) }
        0xaf 3 5 "BBS2" Zprel "incomplete BBS2 (AF needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x04, true) }
        0xbf 3 5 "BBS3" Zprel "incomplete BBS3 (BF needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x08, true) }
        0xcf 3 5 "BBS4" Zprel "incomplete BBS4 (CF needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x10, true) }
        0xdf 3 5 "BBS5" Zprel "incomplete BBS5 (DF needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x20, true) }
        0xef 3 5 "BBS6" Zprel "incomplete BBS6 (EF needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x40, true) }
        0xff 3 5 "BBS7" Zprel "incomplete BBS7 (FF needs two operand bytes)" => { do |c, o| branch_on_bit(c, o, 0x80, true) }
    }
}

fn clear<B: Bus>(c: &mut Cpu<B>, operand: u16, mode: Mode) {
    let addr = c.address(operand, mode, false);
    c.store(addr, 0);
}

/// A shift with abs,X, which takes the seventh cycle only across a page.
fn shift<B: Bus>(c: &mut Cpu<B>, operand: u16, change: fn(&mut Core, u8) -> u8) {
    let addr = c.address(operand, Mode::Absx, true);
    c.modify(addr, Mode::Abs, change);
}

fn plx<B: Bus>(c: &mut Cpu<B>, _: u16) {
    let value = c.pull();
    c.core.load_x(value);
}

fn ply<B: Bus>(c: &mut Cpu<B>, _: u16) {
    let value = c.pull();
    c.core.load_y(value);
}

/// `BBR` and `BBS`: the operand is a zero page address and then an offset,
/// which counts from behind the third byte.
fn branch_on_bit<B: Bus>(c: &mut Cpu<B>, operand: u16, bit: u8, set: bool) {
    let [addr, offset] = operand.to_le_bytes();
    let value = c.load(u16::from(addr));
    c.core.pc = c.core.pc.wrapping_add(1);
    c.core.branch(u16::from(offset), (value & bit != 0) == set);
}

impl Core {
    fn trb(&mut self, value: u8) -> u8 {
        self.z = self.a & value == 0;
        value & !self.a
    }

    fn tsb(&mut self, value: u8) -> u8 {
        self.z = self.a & value == 0;
        value | self.a
    }

    /// In decimal mode A, C and V are as on NMOS, but N and Z come from A.
    fn adc_cmos(&mut self, value: u8) {
        self.adc(value);
        if self.d {
            self.set_nz(self.a);
            self.add_cycles(1);
        }
    }

    /// Follows sequence 4 of Bruce Clark's "Decimal Mode in NMOS 6500 series",
    /// which differs from NMOS only for digits above 9.
    fn sbc_cmos(&mut self, value: u8) {
        let (a, borrow) = (self.a, i32::from(!self.c));
        self.sbc(value);
        if !self.d {
            return;
        }
        let low = i32::from(a & 0x0f) - i32::from(value & 0x0f) - borrow;
        let mut full = i32::from(a) - i32::from(value) - borrow;
        if full < 0 {
            full -= 0x60;
        }
        if low < 0 {
            full -= 0x06;
        }
        self.load_a(full as u8);
        self.add_cycles(1);
    }
}
