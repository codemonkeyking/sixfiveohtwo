use crate::table::{Mode, Row, lookup};
use crate::{Core, Error, Flat, MEMORY_SIZE};

fn operand_text(row: &Row<Flat>, operand: u16, pc: u16) -> String {
    match row.mode {
        Mode::Imp => String::new(),
        Mode::Acc => " A".into(),
        Mode::Imm => format!(" #${operand:02X}"),
        Mode::Zp => format!(" ${operand:02X}"),
        Mode::Zpx => format!(" ${operand:02X},X"),
        Mode::Zpy => format!(" ${operand:02X},Y"),
        Mode::Abs => format!(" ${operand:04X}"),
        Mode::Absx => format!(" ${operand:04X},X"),
        Mode::Absy => format!(" ${operand:04X},Y"),
        Mode::Indx => format!(" (${operand:02X},X)"),
        Mode::Indy => format!(" (${operand:02X}),Y"),
        Mode::Ind => format!(" (${operand:04X})"),
        Mode::Zpi => format!(" (${operand:02X})"),
        Mode::Absxi => format!(" (${operand:04X},X)"),
        // Only the 65C02 has it, and only NMOS code is listed.
        Mode::Zprel => format!(" ${operand:04X}"),
        Mode::Rel => {
            let offset = i16::from((operand as u8).cast_signed());
            let target = pc.wrapping_add(2).wrapping_add_signed(offset);
            format!(" ${target:04X}")
        }
    }
}

fn listing_line(addr: u16, copies: &[u8], text: &str) -> String {
    let bytes: Vec<String> = copies.iter().map(|b| format!("{b:02X}")).collect();
    format!("${addr:04X}: {:<10}{text}", bytes.join(" "))
}

fn in_range(addr: u16, start: u16, end: u16) -> bool {
    if start <= end {
        (start..=end).contains(&addr)
    } else {
        addr >= start || addr <= end
    }
}

impl Core {
    /// One line with A, N, Z, the program counter and the cycle total.
    pub fn format_state(&self) -> String {
        format!(
            "A=${:02X} N={} Z={} PC=${:04X} CYC={}",
            self.a,
            u8::from(self.n),
            u8::from(self.z),
            self.pc,
            self.cycles
        )
    }

    /// Lists main memory from `start` through `end`, around $FFFF when `end`
    /// is lower. Nothing is executed.
    pub fn disassemble(&self, start: u16, end: u16) -> Vec<String> {
        let mut lines = Vec::new();
        let mut addr = start;
        for _ in 0..MEMORY_SIZE {
            let byte = |i: u8| self.memory[usize::from(addr.wrapping_add(u16::from(i)))];
            let op = byte(0);
            let taken = match lookup::<Flat>(op) {
                None => {
                    lines.push(listing_line(addr, &[op], &format!(".BYTE ${op:02X}")));
                    1
                }
                Some(row) => {
                    let copies: Vec<u8> = (0..row.bytes).map(byte).collect();
                    let operand = copies[1..]
                        .iter()
                        .rev()
                        .fold(0, |word, &b| word << 8 | u16::from(b));
                    let text = format!("{}{}", row.mnemonic, operand_text(row, operand, addr));
                    lines.push(listing_line(addr, &copies, &text));
                    row.bytes
                }
            };
            addr = addr.wrapping_add(u16::from(taken));
            if addr == start || !in_range(addr, start, end) {
                break;
            }
        }
        lines
    }
}

/// Reads bytes such as `A9 $42, 0x10`.
pub fn parse_hex_bytes(line: &str) -> Result<Vec<u8>, Error> {
    line.trim()
        .split([' ', ',', '\t'])
        .filter(|token| !token.is_empty())
        .map(|token| {
            let text = token
                .strip_prefix('$')
                .or_else(|| token.strip_prefix("0x"))
                .or_else(|| token.strip_prefix("0X"))
                .unwrap_or(token);
            let digits =
                (1..=2).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_hexdigit());
            digits
                .then(|| u8::from_str_radix(text, 16).ok())
                .flatten()
                .ok_or_else(|| Error::InvalidByte(token.into()))
        })
        .collect()
}
