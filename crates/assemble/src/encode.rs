//! Values, operands and instructions.

use std::collections::HashMap;

use crate::opcodes::{self, find};
use crate::{Error, fail, scan};

pub type Labels = HashMap<Vec<u8>, i64>;

fn parse_number(text: &[u8]) -> Option<i64> {
    let text = str::from_utf8(text).ok()?;
    match text.strip_prefix('$') {
        Some(digits) => i32::from_str_radix(digits, 16).ok().map(i64::from),
        None if text.bytes().all(|b| b.is_ascii_digit()) => text.parse().ok(),
        None => None,
    }
}

/// A number or name with an optional `<`, `>` and `+offset`, or `None` when
/// the name is not known.
pub fn parse_value(text: &[u8], labels: &Labels) -> Result<Option<i64>, Error> {
    let raw = scan::trim(text);
    let (part, raw) = match raw {
        [part @ (b'<' | b'>'), rest @ ..] => (*part, rest),
        _ => (0, raw),
    };
    let (base, extra) = match raw.iter().position(|&b| b == b'+') {
        Some(plus @ 1..) => match parse_number(&raw[plus + 1..]) {
            Some(extra) => (&raw[..plus], extra),
            None => return Err(fail("invalid offset: ", raw)),
        },
        _ => (raw, 0),
    };
    let Some(value) = parse_number(base).or_else(|| labels.get(base).copied()) else {
        return Ok(None);
    };
    let value = value.wrapping_add(extra) & 0xffff;
    Ok(Some(match part {
        b'<' => value & 0xff,
        b'>' => value >> 8,
        _ => value,
    }))
}

pub fn value(text: &[u8], labels: &Labels) -> Result<i64, Error> {
    parse_value(text, labels)?.ok_or_else(|| fail("undefined label: ", text))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Operand {
    Implied,
    Accumulator,
    Immediate,
    IndirectY,
    IndirectX,
    Indirect,
    X,
    Y,
    Address,
}

/// The kind of an operand without its spaces, and the expression in it.
fn classify(text: &[u8]) -> (Operand, &[u8]) {
    let inside = |end| {
        let inner = scan::suffix(text.strip_prefix(b"(")?, end)?;
        (!inner.is_empty()).then_some(inner)
    };
    let indexed = |end| scan::suffix(text, end).filter(|rest| !rest.is_empty());
    if text == b"A" {
        (Operand::Accumulator, b"")
    } else if let Some(rest) = text.strip_prefix(b"#") {
        (Operand::Immediate, rest)
    } else if let Some(inner) = inside("),Y") {
        (Operand::IndirectY, inner)
    } else if let Some(inner) = inside(",X)") {
        (Operand::IndirectX, inner)
    } else if let Some(inner) = inside(")") {
        (Operand::Indirect, inner)
    } else if let Some(rest) = indexed(",X") {
        (Operand::X, rest)
    } else if let Some(rest) = indexed(",Y") {
        (Operand::Y, rest)
    } else {
        (Operand::Address, text)
    }
}

/// The name in a value, without `<`, `>` and `+offset`.
pub fn name_in(text: &[u8]) -> Option<&[u8]> {
    let text = scan::trim(text);
    let text = text
        .strip_prefix(b"<")
        .or(text.strip_prefix(b">"))
        .unwrap_or(text);
    let end = text.iter().position(|&b| b == b'+').unwrap_or(text.len());
    let name = &text[..end];
    let first = name.first()?;
    (first.is_ascii_alphabetic() || *first == b'_').then_some(name)
}

/// The name in the operand of an instruction, but for a branch.
pub fn name_used(mnemonic: &[u8], operand: &[u8]) -> Option<Vec<u8>> {
    if find(opcodes::REL, &mnemonic.to_ascii_uppercase()).is_some() {
        return None;
    }
    let mut squeezed = operand.to_vec();
    squeezed.retain(|b| !b.is_ascii_whitespace());
    name_in(classify(&squeezed).1).map(<[u8]>::to_vec)
}

/// Encodes an instruction. Without `resolve` only the length counts: names
/// may still be unknown, and the bytes are zero.
pub fn encode(
    mnemonic: &[u8],
    operand: &[u8],
    labels: &Labels,
    pc: u16,
    resolve: bool,
) -> Result<Vec<u8>, Error> {
    let name = mnemonic.to_ascii_uppercase();
    let unknown = || fail("unknown mnemonic: ", mnemonic);
    let squeezed: Vec<u8> = operand
        .iter()
        .copied()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    let (kind, expr) = if operand.is_empty() {
        (Operand::Implied, &b""[..])
    } else {
        classify(&squeezed)
    };

    if let Some(op) = find(opcodes::REL, &name) {
        if !resolve {
            return Ok(vec![0; 2]);
        }
        let target = value(if expr.is_empty() { operand } else { expr }, labels)?;
        let offset = target - i64::from(pc.wrapping_add(2));
        return match i8::try_from(offset) {
            Ok(offset) => Ok(vec![op, offset.cast_unsigned()]),
            Err(_) => Err(fail("branch out of range: ", operand)),
        };
    }

    // The low byte of the value, and the high byte after an absolute opcode.
    let short = |op: u8| -> Result<Vec<u8>, Error> {
        if !resolve {
            return Ok(vec![0; 2]);
        }
        Ok(vec![op, value(expr, labels)? as u8])
    };
    let long = |op: u8| -> Result<Vec<u8>, Error> {
        if !resolve {
            return Ok(vec![0; 3]);
        }
        let [lo, hi, ..] = value(expr, labels)?.to_le_bytes();
        Ok(vec![op, lo, hi])
    };
    // Modes that an instruction does not have give opcode $00 here.
    let or_zero = |table| find(table, &name).unwrap_or(0);
    let (zero_page, absolute) = match kind {
        Operand::Implied => {
            return find(opcodes::IMPLIED, &name)
                .map(|op| vec![op])
                .ok_or_else(unknown);
        }
        Operand::Accumulator => {
            return find(opcodes::ACC, &name)
                .map(|op| vec![op])
                .ok_or_else(unknown);
        }
        Operand::Immediate => return short(find(opcodes::IMM, &name).ok_or_else(unknown)?),
        Operand::IndirectX => return short(or_zero(opcodes::INDX)),
        Operand::IndirectY => return short(or_zero(opcodes::INDY)),
        Operand::Indirect if name == b"JMP" => return long(0x6c),
        Operand::Indirect => return Err(unknown()),
        Operand::X => (find(opcodes::ZPX, &name), Some(or_zero(opcodes::ABSX))),
        Operand::Y => (find(opcodes::ZPY, &name), Some(or_zero(opcodes::ABSY))),
        Operand::Address => (find(opcodes::ZP, &name), find(opcodes::ABS, &name)),
    };
    // A name that is not known yet counts as a long address.
    let known = if resolve {
        value(expr, labels)?
    } else {
        match parse_number(expr) {
            Some(number) => number,
            None => parse_value(expr, labels).ok().flatten().unwrap_or(-1),
        }
    };
    match (zero_page, absolute) {
        (Some(op), _) if (0..=0xff).contains(&known) => short(op),
        (_, Some(op)) => long(op),
        (_, None) if resolve => Err(unknown()),
        (_, None) => long(0),
    }
}
