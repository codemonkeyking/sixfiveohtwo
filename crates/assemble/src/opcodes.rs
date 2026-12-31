//! The opcode of each mnemonic in each addressing mode, as in
//! `examples/src/asm/optab.c`.

pub type Table = &'static [(&'static str, u8)];

pub const IMPLIED: Table = &[
    ("BRK", 0x00),
    ("CLC", 0x18),
    ("CLD", 0xd8),
    ("CLI", 0x58),
    ("CLV", 0xb8),
    ("DEX", 0xca),
    ("DEY", 0x88),
    ("INX", 0xe8),
    ("INY", 0xc8),
    ("NOP", 0xea),
    ("PHA", 0x48),
    ("PHP", 0x08),
    ("PLA", 0x68),
    ("PLP", 0x28),
    ("RTI", 0x40),
    ("RTS", 0x60),
    ("SEC", 0x38),
    ("SED", 0xf8),
    ("SEI", 0x78),
    ("TAX", 0xaa),
    ("TAY", 0xa8),
    ("TSX", 0xba),
    ("TXA", 0x8a),
    ("TXS", 0x9a),
    ("TYA", 0x98),
];

pub const ACC: Table = &[("ASL", 0x0a), ("LSR", 0x4a), ("ROL", 0x2a), ("ROR", 0x6a)];

pub const IMM: Table = &[
    ("ADC", 0x69),
    ("AND", 0x29),
    ("CMP", 0xc9),
    ("CPX", 0xe0),
    ("CPY", 0xc0),
    ("EOR", 0x49),
    ("LDA", 0xa9),
    ("LDX", 0xa2),
    ("LDY", 0xa0),
    ("ORA", 0x09),
    ("SBC", 0xe9),
];

pub const ZP: Table = &[
    ("ADC", 0x65),
    ("AND", 0x25),
    ("ASL", 0x06),
    ("BIT", 0x24),
    ("CMP", 0xc5),
    ("CPX", 0xe4),
    ("CPY", 0xc4),
    ("DEC", 0xc6),
    ("EOR", 0x45),
    ("INC", 0xe6),
    ("LDA", 0xa5),
    ("LDX", 0xa6),
    ("LDY", 0xa4),
    ("LSR", 0x46),
    ("ORA", 0x05),
    ("ROL", 0x26),
    ("ROR", 0x66),
    ("SBC", 0xe5),
    ("STA", 0x85),
    ("STX", 0x86),
    ("STY", 0x84),
];

pub const ZPX: Table = &[
    ("ADC", 0x75),
    ("AND", 0x35),
    ("ASL", 0x16),
    ("CMP", 0xd5),
    ("DEC", 0xd6),
    ("EOR", 0x55),
    ("INC", 0xf6),
    ("LDA", 0xb5),
    ("LDY", 0xb4),
    ("LSR", 0x56),
    ("ORA", 0x15),
    ("ROL", 0x36),
    ("ROR", 0x76),
    ("SBC", 0xf5),
    ("STA", 0x95),
    ("STY", 0x94),
];

pub const ZPY: Table = &[("LDX", 0xb6), ("STX", 0x96)];

pub const ABS: Table = &[
    ("ADC", 0x6d),
    ("AND", 0x2d),
    ("ASL", 0x0e),
    ("BIT", 0x2c),
    ("CMP", 0xcd),
    ("CPX", 0xec),
    ("CPY", 0xcc),
    ("DEC", 0xce),
    ("EOR", 0x4d),
    ("INC", 0xee),
    ("JMP", 0x4c),
    ("JSR", 0x20),
    ("LDA", 0xad),
    ("LDX", 0xae),
    ("LDY", 0xac),
    ("LSR", 0x4e),
    ("ORA", 0x0d),
    ("ROL", 0x2e),
    ("ROR", 0x6e),
    ("SBC", 0xed),
    ("STA", 0x8d),
    ("STX", 0x8e),
    ("STY", 0x8c),
];

pub const ABSX: Table = &[
    ("ADC", 0x7d),
    ("AND", 0x3d),
    ("ASL", 0x1e),
    ("CMP", 0xdd),
    ("DEC", 0xde),
    ("EOR", 0x5d),
    ("INC", 0xfe),
    ("LDA", 0xbd),
    ("LDY", 0xbc),
    ("LSR", 0x5e),
    ("ORA", 0x1d),
    ("ROL", 0x3e),
    ("ROR", 0x7e),
    ("SBC", 0xfd),
    ("STA", 0x9d),
];

pub const ABSY: Table = &[
    ("ADC", 0x79),
    ("AND", 0x39),
    ("CMP", 0xd9),
    ("EOR", 0x59),
    ("LDA", 0xb9),
    ("LDX", 0xbe),
    ("ORA", 0x19),
    ("SBC", 0xf9),
    ("STA", 0x99),
];

pub const INDX: Table = &[
    ("ADC", 0x61),
    ("AND", 0x21),
    ("CMP", 0xc1),
    ("EOR", 0x41),
    ("LDA", 0xa1),
    ("ORA", 0x01),
    ("SBC", 0xe1),
    ("STA", 0x81),
];

pub const INDY: Table = &[
    ("ADC", 0x71),
    ("AND", 0x31),
    ("CMP", 0xd1),
    ("EOR", 0x51),
    ("LDA", 0xb1),
    ("ORA", 0x11),
    ("SBC", 0xf1),
    ("STA", 0x91),
];

pub const REL: Table = &[
    ("BCC", 0x90),
    ("BCS", 0xb0),
    ("BEQ", 0xf0),
    ("BMI", 0x30),
    ("BNE", 0xd0),
    ("BPL", 0x10),
    ("BVC", 0x50),
    ("BVS", 0x70),
];

/// What the 65C02 has beyond these tables, which `asm` does not know.
pub mod cmos {
    use super::Table;

    pub const IMPLIED: Table = &[
        ("PHX", 0xda),
        ("PHY", 0x5a),
        ("PLX", 0xfa),
        ("PLY", 0x7a),
        ("STP", 0xdb),
        ("WAI", 0xcb),
    ];
    pub const ACC: Table = &[("DEC", 0x3a), ("INC", 0x1a)];
    pub const IMM: Table = &[("BIT", 0x89)];
    pub const ZP: Table = &[("STZ", 0x64), ("TRB", 0x14), ("TSB", 0x04)];
    pub const ZPX: Table = &[("BIT", 0x34), ("STZ", 0x74)];
    pub const ABS: Table = &[("STZ", 0x9c), ("TRB", 0x1c), ("TSB", 0x0c)];
    pub const ABSX: Table = &[("BIT", 0x3c), ("STZ", 0x9e)];
    pub const INDIRECT: Table = &[
        ("ADC", 0x72),
        ("AND", 0x32),
        ("CMP", 0xd2),
        ("EOR", 0x52),
        ("LDA", 0xb2),
        ("ORA", 0x12),
        ("SBC", 0xf2),
        ("STA", 0x92),
    ];
    pub const REL: Table = &[("BRA", 0x80)];

    /// The opcode of `RMB0` to `BBS7`, and whether it branches.
    pub fn bit(name: &[u8]) -> Option<(u8, bool)> {
        let (name, &[digit @ b'0'..=b'7']) = name.split_at_checked(3)? else {
            return None;
        };
        let (op, branches) = match name {
            b"RMB" => (0x07, false),
            b"SMB" => (0x87, false),
            b"BBR" => (0x0f, true),
            b"BBS" => (0x8f, true),
            _ => return None,
        };
        Some((op + ((digit - b'0') << 4), branches))
    }
}

/// The opcode of the branch that `JEQ` and its like stand for (ADR 0172), and
/// `JRA` for the 65C02.
pub fn grown(name: &[u8], with_cmos: bool) -> Option<u8> {
    let rest = name.strip_prefix(b"J")?;
    let name = [b"B", rest].concat();
    find(REL, &name).or_else(|| find(cmos::REL, &name).filter(|_| with_cmos))
}

/// The opcode of an upper-case mnemonic.
pub fn find(table: Table, name: &[u8]) -> Option<u8> {
    let row = table.iter().find(|row| row.0.as_bytes() == name);
    row.map(|row| row.1)
}

/// Whether `name` is an instruction, in either case. Any other name can stand
/// before an = (ADR 0124).
pub fn is_mnemonic(name: &[u8], with_cmos: bool) -> bool {
    let name = name.to_ascii_uppercase();
    let more = [cmos::IMPLIED, cmos::ABS, cmos::REL];
    if with_cmos
        && (cmos::bit(&name).is_some() || more.iter().any(|table| find(table, &name).is_some()))
    {
        return true;
    }
    let tables = [IMPLIED, IMM, ABS, REL];
    tables.iter().any(|table| find(table, &name).is_some()) || grown(&name, with_cmos).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::fs;

    /// The assembler in the machine has the same mnemonics, and in every mode
    /// the same opcode or none (ADR 0096).
    #[test]
    fn optab_of_the_machine_is_the_same() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../examples/src/asm/optab.c"
        );
        let text = fs::read_to_string(path).unwrap();
        let between = |from: &str, to: &str| {
            let rest = text.split_once(from).unwrap().1;
            rest.split_once(to).unwrap().0
        };
        let names = between("mnames[] = \"", "\"");
        let mut values = Vec::new();
        for part in between("optab[] = {", "\n};").split("*/") {
            let part = part.split("/*").next().unwrap();
            for field in part.split([',', ' ', '\n']).filter(|f| !f.is_empty()) {
                values.push(field.parse::<u8>().unwrap());
            }
        }
        let tables = [
            IMPLIED, ACC, IMM, ZP, ZPX, ZPY, ABS, ABSX, ABSY, INDX, INDY, REL,
        ];
        let known: BTreeSet<&str> = tables.iter().flat_map(|t| t.iter().map(|r| r.0)).collect();
        assert_eq!(names.len(), known.len() * 3);
        assert_eq!(values.len(), known.len() * tables.len());
        for (name, row) in names.as_bytes().chunks(3).zip(values.chunks(tables.len())) {
            let want = tables.map(|table| find(table, name).unwrap_or(255));
            assert_eq!(row, want, "{}", String::from_utf8_lossy(name));
        }
    }
}
