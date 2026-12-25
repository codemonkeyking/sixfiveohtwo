//! Loads, stores and register transfers.

use crate::Bus;
use crate::table::{Table, rows};

pub(crate) const fn add<B: Bus>(t: &mut Table<B>) {
    rows! { t, row,
        0xa9 2 2 "LDA" Imm "incomplete LDA #oper (A9 needs an operand byte)" => { read load_a }
        0xa5 2 3 "LDA" Zp "incomplete LDA zero page (A5 needs an operand byte)" => { read load_a }
        0xad 3 4 "LDA" Abs "incomplete LDA absolute (AD needs two operand bytes)" => { read load_a }
        0x85 2 3 "STA" Zp "incomplete STA zero page (85 needs an operand byte)" => { write a }
        0x8d 3 4 "STA" Abs "incomplete STA absolute (8D needs two operand bytes)" => { write a }
        0xa2 2 2 "LDX" Imm "incomplete LDX #oper (A2 needs an operand byte)" => { read load_x }
        0xa6 2 3 "LDX" Zp "incomplete LDX zero page (A6 needs an operand byte)" => { read load_x }
        0xae 3 4 "LDX" Abs "incomplete LDX absolute (AE needs two operand bytes)" => { read load_x }
        0xa0 2 2 "LDY" Imm "incomplete LDY #oper (A0 needs an operand byte)" => { read load_y }
        0xa4 2 3 "LDY" Zp "incomplete LDY zero page (A4 needs an operand byte)" => { read load_y }
        0xac 3 4 "LDY" Abs "incomplete LDY absolute (AC needs two operand bytes)" => { read load_y }
        0x86 2 3 "STX" Zp "incomplete STX zero page (86 needs an operand byte)" => { write x }
        0x8e 3 4 "STX" Abs "incomplete STX absolute (8E needs two operand bytes)" => { write x }
        0x84 2 3 "STY" Zp "incomplete STY zero page (84 needs an operand byte)" => { write y }
        0x8c 3 4 "STY" Abs "incomplete STY absolute (8C needs two operand bytes)" => { write y }
        0xb5 2 4 "LDA" Zpx "incomplete LDA zero page,X (B5 needs an operand byte)" => { read load_a }
        0x95 2 4 "STA" Zpx "incomplete STA zero page,X (95 needs an operand byte)" => { write a }
        0xb4 2 4 "LDY" Zpx "incomplete LDY zero page,X (B4 needs an operand byte)" => { read load_y }
        0x94 2 4 "STY" Zpx "incomplete STY zero page,X (94 needs an operand byte)" => { write y }
        0xb6 2 4 "LDX" Zpy "incomplete LDX zero page,Y (B6 needs an operand byte)" => { read load_x }
        0x96 2 4 "STX" Zpy "incomplete STX zero page,Y (96 needs an operand byte)" => { write x }
        0xbd 3 4 "LDA" Absx "incomplete LDA absolute,X (BD needs two operand bytes)" => { read load_a }
        0xb9 3 4 "LDA" Absy "incomplete LDA absolute,Y (B9 needs two operand bytes)" => { read load_a }
        0xbe 3 4 "LDX" Absy "incomplete LDX absolute,Y (BE needs two operand bytes)" => { read load_x }
        0xbc 3 4 "LDY" Absx "incomplete LDY absolute,X (BC needs two operand bytes)" => { read load_y }
        0x9d 3 5 "STA" Absx "incomplete STA absolute,X (9D needs two operand bytes)" => { write a }
        0x99 3 5 "STA" Absy "incomplete STA absolute,Y (99 needs two operand bytes)" => { write a }
        0xa1 2 6 "LDA" Indx "incomplete LDA (indirect,X) (A1 needs an operand byte)" => { read load_a }
        0x81 2 6 "STA" Indx "incomplete STA (indirect,X) (81 needs an operand byte)" => { write a }
        0xb1 2 5 "LDA" Indy "incomplete LDA (indirect),Y (B1 needs an operand byte)" => { read load_a }
        0x91 2 6 "STA" Indy "incomplete STA (indirect),Y (91 needs an operand byte)" => { write a }
        0x8a 1 2 "TXA" Imp "incomplete TXA" => { do |c, _| c.core.load_a(c.core.x) }
        0x98 1 2 "TYA" Imp "incomplete TYA" => { do |c, _| c.core.load_a(c.core.y) }
        0x9a 1 2 "TXS" Imp "incomplete TXS" => { do |c, _| c.core.s = c.core.x }
        0xa8 1 2 "TAY" Imp "incomplete TAY" => { do |c, _| c.core.load_y(c.core.a) }
        0xaa 1 2 "TAX" Imp "incomplete TAX" => { do |c, _| c.core.load_x(c.core.a) }
        0xba 1 2 "TSX" Imp "incomplete TSX" => { do |c, _| c.core.load_x(c.core.s) }
    }
}
