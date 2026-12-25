//! Arithmetic, logic, comparisons, shifts and counting.

use crate::Bus;
use crate::table::{Table, rows};

pub(crate) const fn add<B: Bus>(t: &mut Table<B>) {
    rows! { t, row,
        0x01 2 6 "ORA" Indx "incomplete ORA (indirect,X) (01 needs an operand byte)" => { read ora }
        0x05 2 3 "ORA" Zp "incomplete ORA zero page (05 needs an operand byte)" => { read ora }
        0x06 2 5 "ASL" Zp "incomplete ASL zero page (06 needs an operand byte)" => { modify asl }
        0x09 2 2 "ORA" Imm "incomplete ORA #oper (09 needs an operand byte)" => { read ora }
        0x0a 1 2 "ASL" Acc "incomplete ASL A" => { accumulator asl }
        0x0d 3 4 "ORA" Abs "incomplete ORA absolute (0D needs two operand bytes)" => { read ora }
        0x0e 3 6 "ASL" Abs "incomplete ASL absolute (0E needs two operand bytes)" => { modify asl }
        0x11 2 5 "ORA" Indy "incomplete ORA (indirect),Y (11 needs an operand byte)" => { read ora }
        0x15 2 4 "ORA" Zpx "incomplete ORA zero page,X (15 needs an operand byte)" => { read ora }
        0x16 2 6 "ASL" Zpx "incomplete ASL zero page,X (16 needs an operand byte)" => { modify asl }
        0x19 3 4 "ORA" Absy "incomplete ORA absolute,Y (19 needs two operand bytes)" => { read ora }
        0x1d 3 4 "ORA" Absx "incomplete ORA absolute,X (1D needs two operand bytes)" => { read ora }
        0x1e 3 7 "ASL" Absx "incomplete ASL absolute,X (1E needs two operand bytes)" => { modify asl }
        0x21 2 6 "AND" Indx "incomplete AND (indirect,X) (21 needs an operand byte)" => { read and }
        0x24 2 3 "BIT" Zp "incomplete BIT zero page (24 needs an operand byte)" => { read bit }
        0x25 2 3 "AND" Zp "incomplete AND zero page (25 needs an operand byte)" => { read and }
        0x26 2 5 "ROL" Zp "incomplete ROL zero page (26 needs an operand byte)" => { modify rol }
        0x29 2 2 "AND" Imm "incomplete AND #oper (29 needs an operand byte)" => { read and }
        0x2a 1 2 "ROL" Acc "incomplete ROL A" => { accumulator rol }
        0x2c 3 4 "BIT" Abs "incomplete BIT absolute (2C needs two operand bytes)" => { read bit }
        0x2d 3 4 "AND" Abs "incomplete AND absolute (2D needs two operand bytes)" => { read and }
        0x2e 3 6 "ROL" Abs "incomplete ROL absolute (2E needs two operand bytes)" => { modify rol }
        0x31 2 5 "AND" Indy "incomplete AND (indirect),Y (31 needs an operand byte)" => { read and }
        0x35 2 4 "AND" Zpx "incomplete AND zero page,X (35 needs an operand byte)" => { read and }
        0x36 2 6 "ROL" Zpx "incomplete ROL zero page,X (36 needs an operand byte)" => { modify rol }
        0x39 3 4 "AND" Absy "incomplete AND absolute,Y (39 needs two operand bytes)" => { read and }
        0x3d 3 4 "AND" Absx "incomplete AND absolute,X (3D needs two operand bytes)" => { read and }
        0x3e 3 7 "ROL" Absx "incomplete ROL absolute,X (3E needs two operand bytes)" => { modify rol }
        0x41 2 6 "EOR" Indx "incomplete EOR (indirect,X) (41 needs an operand byte)" => { read eor }
        0x45 2 3 "EOR" Zp "incomplete EOR zero page (45 needs an operand byte)" => { read eor }
        0x46 2 5 "LSR" Zp "incomplete LSR zero page (46 needs an operand byte)" => { modify lsr }
        0x49 2 2 "EOR" Imm "incomplete EOR #oper (49 needs an operand byte)" => { read eor }
        0x4a 1 2 "LSR" Acc "incomplete LSR A" => { accumulator lsr }
        0x4d 3 4 "EOR" Abs "incomplete EOR absolute (4D needs two operand bytes)" => { read eor }
        0x4e 3 6 "LSR" Abs "incomplete LSR absolute (4E needs two operand bytes)" => { modify lsr }
        0x51 2 5 "EOR" Indy "incomplete EOR (indirect),Y (51 needs an operand byte)" => { read eor }
        0x55 2 4 "EOR" Zpx "incomplete EOR zero page,X (55 needs an operand byte)" => { read eor }
        0x56 2 6 "LSR" Zpx "incomplete LSR zero page,X (56 needs an operand byte)" => { modify lsr }
        0x59 3 4 "EOR" Absy "incomplete EOR absolute,Y (59 needs two operand bytes)" => { read eor }
        0x5d 3 4 "EOR" Absx "incomplete EOR absolute,X (5D needs two operand bytes)" => { read eor }
        0x5e 3 7 "LSR" Absx "incomplete LSR absolute,X (5E needs two operand bytes)" => { modify lsr }
        0x61 2 6 "ADC" Indx "incomplete ADC (indirect,X) (61 needs an operand byte)" => { read adc }
        0x65 2 3 "ADC" Zp "incomplete ADC zero page (65 needs an operand byte)" => { read adc }
        0x66 2 5 "ROR" Zp "incomplete ROR zero page (66 needs an operand byte)" => { modify ror }
        0x69 2 2 "ADC" Imm "incomplete ADC #oper (69 needs an operand byte)" => { read adc }
        0x6a 1 2 "ROR" Acc "incomplete ROR A" => { accumulator ror }
        0x6d 3 4 "ADC" Abs "incomplete ADC absolute (6D needs two operand bytes)" => { read adc }
        0x6e 3 6 "ROR" Abs "incomplete ROR absolute (6E needs two operand bytes)" => { modify ror }
        0x71 2 5 "ADC" Indy "incomplete ADC (indirect),Y (71 needs an operand byte)" => { read adc }
        0x75 2 4 "ADC" Zpx "incomplete ADC zero page,X (75 needs an operand byte)" => { read adc }
        0x76 2 6 "ROR" Zpx "incomplete ROR zero page,X (76 needs an operand byte)" => { modify ror }
        0x79 3 4 "ADC" Absy "incomplete ADC absolute,Y (79 needs two operand bytes)" => { read adc }
        0x7d 3 4 "ADC" Absx "incomplete ADC absolute,X (7D needs two operand bytes)" => { read adc }
        0x7e 3 7 "ROR" Absx "incomplete ROR absolute,X (7E needs two operand bytes)" => { modify ror }
        0x88 1 2 "DEY" Imp "incomplete DEY" => { do |c, _| c.core.load_y(c.core.y.wrapping_sub(1)) }
        0xc0 2 2 "CPY" Imm "incomplete CPY #oper (C0 needs an operand byte)" => { compare y }
        0xc1 2 6 "CMP" Indx "incomplete CMP (indirect,X) (C1 needs an operand byte)" => { compare a }
        0xc4 2 3 "CPY" Zp "incomplete CPY zero page (C4 needs an operand byte)" => { compare y }
        0xc5 2 3 "CMP" Zp "incomplete CMP zero page (C5 needs an operand byte)" => { compare a }
        0xc6 2 5 "DEC" Zp "incomplete DEC zero page (C6 needs an operand byte)" => { modify dec }
        0xc8 1 2 "INY" Imp "incomplete INY" => { do |c, _| c.core.load_y(c.core.y.wrapping_add(1)) }
        0xc9 2 2 "CMP" Imm "incomplete CMP #oper (C9 needs an operand byte)" => { compare a }
        0xca 1 2 "DEX" Imp "incomplete DEX" => { do |c, _| c.core.load_x(c.core.x.wrapping_sub(1)) }
        0xcc 3 4 "CPY" Abs "incomplete CPY absolute (CC needs two operand bytes)" => { compare y }
        0xcd 3 4 "CMP" Abs "incomplete CMP absolute (CD needs two operand bytes)" => { compare a }
        0xce 3 6 "DEC" Abs "incomplete DEC absolute (CE needs two operand bytes)" => { modify dec }
        0xd1 2 5 "CMP" Indy "incomplete CMP (indirect),Y (D1 needs an operand byte)" => { compare a }
        0xd5 2 4 "CMP" Zpx "incomplete CMP zero page,X (D5 needs an operand byte)" => { compare a }
        0xd6 2 6 "DEC" Zpx "incomplete DEC zero page,X (D6 needs an operand byte)" => { modify dec }
        0xd9 3 4 "CMP" Absy "incomplete CMP absolute,Y (D9 needs two operand bytes)" => { compare a }
        0xdd 3 4 "CMP" Absx "incomplete CMP absolute,X (DD needs two operand bytes)" => { compare a }
        0xde 3 7 "DEC" Absx "incomplete DEC absolute,X (DE needs two operand bytes)" => { modify dec }
        0xe0 2 2 "CPX" Imm "incomplete CPX #oper (E0 needs an operand byte)" => { compare x }
        0xe1 2 6 "SBC" Indx "incomplete SBC (indirect,X) (E1 needs an operand byte)" => { read sbc }
        0xe4 2 3 "CPX" Zp "incomplete CPX zero page (E4 needs an operand byte)" => { compare x }
        0xe5 2 3 "SBC" Zp "incomplete SBC zero page (E5 needs an operand byte)" => { read sbc }
        0xe6 2 5 "INC" Zp "incomplete INC zero page (E6 needs an operand byte)" => { modify inc }
        0xe8 1 2 "INX" Imp "incomplete INX" => { do |c, _| c.core.load_x(c.core.x.wrapping_add(1)) }
        0xe9 2 2 "SBC" Imm "incomplete SBC #oper (E9 needs an operand byte)" => { read sbc }
        0xec 3 4 "CPX" Abs "incomplete CPX absolute (EC needs two operand bytes)" => { compare x }
        0xed 3 4 "SBC" Abs "incomplete SBC absolute (ED needs two operand bytes)" => { read sbc }
        0xee 3 6 "INC" Abs "incomplete INC absolute (EE needs two operand bytes)" => { modify inc }
        0xf1 2 5 "SBC" Indy "incomplete SBC (indirect),Y (F1 needs an operand byte)" => { read sbc }
        0xf5 2 4 "SBC" Zpx "incomplete SBC zero page,X (F5 needs an operand byte)" => { read sbc }
        0xf6 2 6 "INC" Zpx "incomplete INC zero page,X (F6 needs an operand byte)" => { modify inc }
        0xf9 3 4 "SBC" Absy "incomplete SBC absolute,Y (F9 needs two operand bytes)" => { read sbc }
        0xfd 3 4 "SBC" Absx "incomplete SBC absolute,X (FD needs two operand bytes)" => { read sbc }
        0xfe 3 7 "INC" Absx "incomplete INC absolute,X (FE needs two operand bytes)" => { modify inc }
    }
}
