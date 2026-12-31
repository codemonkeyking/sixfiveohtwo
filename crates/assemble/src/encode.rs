//! Values, operands and instructions.

use std::collections::{HashMap, HashSet};

use crate::opcodes::{self, cmos, find};
use crate::{Error, fail, scan};

/// The names of a source.
#[derive(Default)]
pub struct Labels {
    values: HashMap<Vec<u8>, i64>,
    /// Those that the operand of an instruction used above their definition,
    /// when they counted as a long address. They stay one everywhere, so that
    /// both passes agree on the length (ADR 0171).
    long: HashSet<Vec<u8>>,
    /// The source is for the 65C02.
    pub cmos: bool,
}

impl Labels {
    /// The value of a name that can be an address.
    pub fn address(&self, name: &[u8]) -> Option<u16> {
        u16::try_from(*self.values.get(name)?).ok()
    }

    pub fn has(&self, name: &[u8]) -> bool {
        self.values.contains_key(name)
    }

    /// All names and what they stand for.
    pub fn all(&self) -> HashMap<String, i64> {
        let text = |name: &[u8]| String::from_utf8_lossy(name).into_owned();
        let all = self.values.iter();
        all.map(|(name, &value)| (text(name), value)).collect()
    }

    /// A name has one value: with two, the passes would not agree.
    pub fn define(&mut self, name: &[u8], value: i64) -> Result<(), Error> {
        match self.values.insert(name.to_vec(), value) {
            Some(old) if old != value => Err(fail("defined twice: ", name)),
            _ => Ok(()),
        }
    }

    /// Notes the name in an address that has no value yet.
    pub fn note(&mut self, mnemonic: &[u8], operand: &[u8]) {
        let mnemonic = mnemonic.to_ascii_uppercase();
        if find(opcodes::REL, &mnemonic)
            .or(opcodes::grown(&mnemonic, self.cmos))
            .is_some()
        {
            return;
        }
        let squeezed = squeeze(operand);
        let (kind, expr) = classify(&squeezed);
        let name = base(expr);
        if matches!(kind, Operand::X | Operand::Y | Operand::Address)
            && matches!(parse_number(name), Ok(None))
            && !self.has(name)
        {
            self.long.insert(name.to_vec());
        }
    }
}

fn squeeze(operand: &[u8]) -> Vec<u8> {
    let mut squeezed = operand.to_vec();
    squeezed.retain(|b| !b.is_ascii_whitespace());
    squeezed
}

/// A number, or `None` for any other text. One over 16 bits is an error.
fn parse_number(text: &[u8]) -> Result<Option<i64>, Error> {
    let (digits, radix) = match text.strip_prefix(b"$") {
        Some(digits) => (digits, 16),
        None => (text, 10),
    };
    let mut value = (!digits.is_empty()).then_some(0);
    for &b in digits {
        let digit = char::from(b).to_digit(radix).map(i64::from);
        let next = value.zip(digit).map(|(v, d)| v * i64::from(radix) + d);
        value = next.map(|v| v.min(0x1_0000));
    }
    match value {
        Some(0x1_0000) => Err(fail("value does not fit 16 bits: ", text)),
        value => Ok(value),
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
        Some(plus @ 1..) => match parse_number(&raw[plus + 1..])? {
            Some(extra) => (&raw[..plus], extra),
            None => return Err(fail("invalid offset: ", raw)),
        },
        _ => (raw, 0),
    };
    let Some(value) = parse_number(base)?.or_else(|| labels.values.get(base).copied()) else {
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
    parse_value(text, labels)?.ok_or_else(|| {
        if text.is_empty() {
            fail("missing value", text)
        } else {
            fail("undefined label: ", text)
        }
    })
}

/// A value that must fit a byte.
pub fn byte(text: &[u8], labels: &Labels) -> Result<u8, Error> {
    u8::try_from(value(text, labels)?).map_err(|_| fail("value does not fit a byte: ", text))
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

/// A value without `<`, `>` and `+offset`.
fn base(text: &[u8]) -> &[u8] {
    let text = scan::trim(text);
    let text = text
        .strip_prefix(b"<")
        .or(text.strip_prefix(b">"))
        .unwrap_or(text);
    let end = text.iter().position(|&b| b == b'+').unwrap_or(text.len());
    &text[..end]
}

/// The name in a value.
pub fn name_in(text: &[u8]) -> Option<&[u8]> {
    let name = base(text);
    let first = name.first()?;
    (first.is_ascii_alphabetic() || *first == b'_').then_some(name)
}

/// Whether a value depends on a name.
pub fn has_name(text: &[u8]) -> bool {
    matches!(parse_number(base(text)), Ok(None))
}

/// The name in the operand of an instruction, but for a branch.
pub fn name_used(mnemonic: &[u8], operand: &[u8]) -> Option<Vec<u8>> {
    if find(opcodes::REL, &mnemonic.to_ascii_uppercase()).is_some() {
        return None;
    }
    name_in(classify(&squeeze(operand)).1).map(<[u8]>::to_vec)
}

/// The opcode and the target of a branch with a J (ADR 0172).
pub fn grown(mnemonic: &[u8], operand: &[u8], cmos: bool) -> Result<Option<(u8, Vec<u8>)>, Error> {
    let Some(op) = opcodes::grown(&mnemonic.to_ascii_uppercase(), cmos) else {
        return Ok(None);
    };
    let target = squeeze(operand);
    match classify(&target).0 {
        Operand::Accumulator | Operand::Address => Ok(Some((op, target))),
        _ => Err(fail("unknown mnemonic: ", mnemonic)),
    }
}

/// How far a branch at `pc` has to go, if its two bytes can.
pub fn reach(pc: u16, target: i64) -> Option<u8> {
    let offset = (target as u16).wrapping_sub(pc.wrapping_add(2));
    i8::try_from(offset.cast_signed())
        .ok()
        .map(i8::cast_unsigned)
}

/// The offset of a branch whose next instruction is at `from`.
fn offset(target: &[u8], labels: &Labels, from: u16) -> Result<u8, Error> {
    let offset = i8::try_from(value(target, labels)? - i64::from(from));
    let offset = offset.map_err(|_| fail("branch out of range: ", target))?;
    Ok(offset.cast_unsigned())
}

/// Encodes `RMB0 zp` and `BBR0 zp,label` and their like, or gives `None` when
/// the operand is not one of theirs.
fn encode_bit(
    op: u8,
    branches: bool,
    operand: &[u8],
    labels: &Labels,
    pc: u16,
    resolve: bool,
) -> Result<Option<Vec<u8>>, Error> {
    let mut parts = operand.split(|&b| b == b',');
    let (addr, target) = (parts.next().unwrap_or_default(), parts.next());
    if addr.is_empty() || target.is_some() != branches || parts.next().is_some() {
        return Ok(None);
    }
    if !resolve {
        return Ok(Some(vec![0; 2 + usize::from(branches)]));
    }
    let mut bytes = vec![op, byte(addr, labels)?];
    if let Some(target) = target {
        bytes.push(offset(target, labels, pc.wrapping_add(3))?);
    }
    Ok(Some(bytes))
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
    if !opcodes::is_mnemonic(&name, labels.cmos) {
        return Err(unknown());
    }
    let squeezed = squeeze(operand);
    let (kind, expr) = if operand.is_empty() {
        (Operand::Implied, &b""[..])
    } else {
        classify(&squeezed)
    };

    if let Some((op, branches)) = cmos::bit(&name).filter(|_| labels.cmos) {
        return encode_bit(op, branches, &squeezed, labels, pc, resolve)?.ok_or_else(unknown);
    }

    let either = |table, more| {
        let more = || find(more, &name).filter(|_| labels.cmos);
        find(table, &name).or_else(more)
    };
    if let Some(op) = either(opcodes::REL, cmos::REL) {
        // `BNE A` goes to a label with that name.
        if !matches!(
            kind,
            Operand::Implied | Operand::Accumulator | Operand::Address
        ) {
            return Err(unknown());
        }
        if !resolve {
            return Ok(vec![0; 2]);
        }
        return Ok(vec![op, offset(&squeezed, labels, pc.wrapping_add(2))?]);
    }

    // The low byte of the value, and the high byte after an absolute opcode.
    let short = |op: u8| -> Result<Vec<u8>, Error> {
        if !resolve {
            return Ok(vec![0; 2]);
        }
        Ok(vec![op, byte(expr, labels)?])
    };
    let long = |op: u8| -> Result<Vec<u8>, Error> {
        if !resolve {
            return Ok(vec![0; 3]);
        }
        let [lo, hi, ..] = value(expr, labels)?.to_le_bytes();
        Ok(vec![op, lo, hi])
    };
    let (zero_page, absolute) = match kind {
        Operand::Implied => {
            return either(opcodes::IMPLIED, cmos::IMPLIED)
                .map(|op| vec![op])
                .ok_or_else(unknown);
        }
        Operand::Accumulator => {
            return either(opcodes::ACC, cmos::ACC)
                .map(|op| vec![op])
                .ok_or_else(unknown);
        }
        Operand::Immediate => return short(either(opcodes::IMM, cmos::IMM).ok_or_else(unknown)?),
        Operand::IndirectX if name == b"JMP" && labels.cmos => return long(0x7c),
        Operand::IndirectX => return short(either(opcodes::INDX, &[]).ok_or_else(unknown)?),
        Operand::IndirectY => return short(either(opcodes::INDY, &[]).ok_or_else(unknown)?),
        Operand::Indirect if name == b"JMP" => return long(0x6c),
        Operand::Indirect => return short(either(&[], cmos::INDIRECT).ok_or_else(unknown)?),
        Operand::X => (
            either(opcodes::ZPX, cmos::ZPX),
            either(opcodes::ABSX, cmos::ABSX),
        ),
        Operand::Y => (either(opcodes::ZPY, &[]), either(opcodes::ABSY, &[])),
        Operand::Address => (
            either(opcodes::ZP, cmos::ZP),
            either(opcodes::ABS, cmos::ABS),
        ),
    };
    // A name that is not known yet counts as a long address.
    let known = if resolve {
        value(expr, labels)?
    } else {
        parse_value(expr, labels)?.unwrap_or(-1)
    };
    let fits = (0..=0xff).contains(&known);
    let long_name = labels.long.contains(base(expr));
    match (zero_page, absolute) {
        (Some(op), _) if fits && !long_name => short(op),
        (Some(_), None) if fits && resolve => Err(fail("must be defined above: ", base(expr))),
        (_, Some(op)) => long(op),
        (_, None) if resolve => Err(unknown()),
        (_, None) => long(0),
    }
}
