//! Prints the intermediate form between the halves of the mini-C compiler. What
//! records there are, and what each holds, is read from the source of the compiler.

use std::fmt::Write;

const SOURCE: &str = include_str!("../../../examples/src/mcc/ir.c");

/// The first record of `ir.c`: the numbers before it are of types and operators.
const FIRST: &str = "END";

/// The names, numbers and shapes that ir.c defines.
fn definitions() -> Vec<(&'static str, u8, &'static str)> {
    let mut all = Vec::new();
    for line in SOURCE.lines() {
        let Some(rest) = line.strip_prefix("#define IR_") else {
            continue;
        };
        let (name, rest) = rest.split_once(' ').unwrap();
        let mut words = rest.split_whitespace();
        let number = words.next().unwrap().parse().unwrap();
        let shape = rest.split('"').nth(1).unwrap_or_default();
        all.push((name, number, shape));
    }
    all
}

/// The records in the order of their numbers, each with its shape.
fn records() -> Vec<(&'static str, &'static str)> {
    let mut all: Vec<_> = definitions()
        .into_iter()
        .skip_while(|d| d.0 != FIRST)
        .filter(|d| d.0 != "LAST")
        .collect();
    all.sort_by_key(|d| d.1);
    for (i, record) in all.iter().enumerate() {
        assert_eq!(usize::from(record.1), i, "the number of {}", record.0);
    }
    all.into_iter().map(|d| (d.0, d.2)).collect()
}

/// The names of all records, without IR_.
pub fn record_names() -> Vec<&'static str> {
    records().into_iter().map(|r| r.0).collect()
}

fn operator(number: u8) -> &'static str {
    let mut all = definitions().into_iter().skip_while(|d| d.0 != "MUL");
    all.nth(usize::from(number)).map_or("?", |d| d.0)
}

struct Reader<'a> {
    bytes: &'a [u8],
    pointer: usize,
}

impl Reader<'_> {
    fn byte(&mut self) -> Result<u8, String> {
        let (&first, rest) = self.bytes.split_first().ok_or("the form is cut off")?;
        self.bytes = rest;
        Ok(first)
    }

    fn number(&mut self, size: usize) -> Result<u32, String> {
        let mut v = 0;
        for i in 0..size {
            v |= u32::from(self.byte()?) << (8 * i);
        }
        Ok(v)
    }

    /// The name of a type and the bytes of its values.
    fn kind(&mut self) -> Result<(String, usize), String> {
        let (name, size) = match self.byte()? {
            0 => ("int", 2),
            1 => ("char", 1),
            2 => ("void", 0),
            3 => ("uint", 2),
            4 => ("schar", 1),
            5 => ("long", 4),
            6 => ("ulong", 4),
            7 => ("pointer", self.pointer),
            8 => return Ok((format!("block{}", self.number(2)?), 0)),
            t => return Err(format!("unknown type {t}")),
        };
        Ok((name.to_string(), size))
    }

    fn operand(&mut self, shape: char, size: &mut usize) -> Result<String, String> {
        Ok(match shape {
            'b' => self.byte()?.to_string(),
            'o' => operator(self.byte()?).to_string(),
            'w' => self.number(2)?.to_string(),
            't' => {
                let (name, bytes) = self.kind()?;
                *size = bytes;
                name
            }
            'v' => self.number(*size)?.to_string(),
            's' => {
                let mut text = Vec::new();
                loop {
                    match self.byte()? {
                        0 => break,
                        c => text.push(c),
                    }
                }
                format!("{:?}", String::from_utf8_lossy(&text))
            }
            'd' => {
                let mut row = Vec::new();
                for _ in 0..self.byte()? {
                    row.push(self.byte()?.to_string());
                }
                row.join(" ")
            }
            'c' => {
                let mut cases = Vec::new();
                for _ in 0..self.byte()? {
                    cases.push(format!("{}:{}", self.number(2)?, self.number(2)?));
                }
                cases.join(" ")
            }
            _ => return Err(format!("unknown shape {shape}")),
        })
    }
}

/// An .ir file as text, with a record on each line.
pub fn print_form(form: &[u8]) -> Result<String, String> {
    let mut r = Reader {
        bytes: form.strip_prefix(b"mcir").ok_or("not a form of mcc")?,
        pointer: 0,
    };
    let (version, int) = (r.byte()?, r.byte()?);
    r.pointer = usize::from(r.byte()?);
    let alignment = r.byte()?;
    let mut out = format!(
        "version {version} int {int} pointer {} alignment {alignment}\n",
        r.pointer
    );
    let records = records();
    loop {
        let op = r.byte()?;
        let (name, shape) = *records
            .get(usize::from(op))
            .ok_or_else(|| format!("unknown record {op}"))?;
        out += name;
        let mut size = 0;
        for c in shape.chars() {
            let text = r.operand(c, &mut size)?;
            write!(out, " {text}").unwrap();
        }
        out.push('\n');
        if name == FIRST {
            return Ok(out);
        }
    }
}
