//! Random programs for mcc and random lines for asm. The seed is fixed;
//! `RANDOM_SEED=n` in the environment looks further.

use std::env;
use std::sync::Mutex;
use std::thread;

use six_assemble::assemble;
use six_cpu::Cpu;
use six_examples::Workshop;
use six_testroot::Random;

/// The programs of a run, and the statements of each.
const PROGRAMS: u64 = 40;
const STATEMENTS: usize = 14;

fn seed() -> u64 {
    let seed = env::var("RANDOM_SEED").ok();
    seed.map_or(6502, |seed| seed.parse().expect("RANDOM_SEED is a number"))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Type {
    Char,
    SChar,
    Int,
    UInt,
    Long,
    ULong,
}

use Type::*;

const TYPES: [Type; 6] = [Char, SChar, Int, UInt, Long, ULong];

impl Type {
    fn name(self) -> &'static str {
        match self {
            Char => "char",
            SChar => "signed char",
            Int => "int",
            UInt => "unsigned",
            Long => "long",
            ULong => "unsigned long",
        }
    }

    fn size(self) -> u32 {
        match self {
            Char | SChar => 1,
            Int | UInt => 2,
            Long | ULong => 4,
        }
    }

    /// The value that is left of `v` in this type.
    fn cut(self, v: i64) -> i64 {
        match self {
            Char => i64::from(v as u8),
            SChar => i64::from(v as i8),
            Int => i64::from(v as i16),
            UInt => i64::from(v as u16),
            Long => i64::from(v as i32),
            ULong => i64::from(v as u32),
        }
    }

    fn promote(self) -> Type {
        if self.size() == 1 { Int } else { self }
    }

    /// The type that an operator works in.
    fn usual(self, other: Type) -> Type {
        let both = [self.promote(), other.promote()];
        // A long holds every unsigned, as an int has 16 bits.
        let first = [ULong, Long, UInt].into_iter().find(|t| both.contains(t));
        first.unwrap_or(Int)
    }
}

/// An expression with its type and value.
#[derive(Clone, Debug)]
struct Expr {
    text: String,
    t: Type,
    v: i64,
}

struct Variable {
    name: String,
    t: Type,
    v: i64,
}

struct Writer {
    random: Random,
    variables: Vec<Variable>,
}

const BINARY: [&str; 8] = ["*", "/", "%", "+", "-", "&", "^", "|"];
const COMPARE: [&str; 6] = ["<", ">", "<=", ">=", "==", "!="];

/// The value of a binary operator in type `t`, but for the shifts.
fn work_out(op: &str, t: Type, a: i64, b: i64) -> i64 {
    let (a, b) = (t.cut(a), t.cut(b));
    t.cut(match op {
        "*" => a.wrapping_mul(b),
        "/" => a / b,
        "%" => a % b,
        "+" => a + b,
        "-" => a - b,
        "&" => a & b,
        "^" => a ^ b,
        "|" => a | b,
        _ => unreachable!("{op}"),
    })
}

fn shift(op: &str, t: Type, a: i64, by: i64) -> i64 {
    let a = t.cut(a);
    t.cut(if op == "<<" { a << by } else { a >> by })
}

impl Writer {
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.random.below(of.len() as u64) as usize]
    }

    /// Often a number at the edge of a type.
    fn number(&mut self) -> i64 {
        let edges = [
            0,
            1,
            2,
            3,
            10,
            127,
            128,
            255,
            256,
            32767,
            32768,
            65535,
            65536,
            0x7fff_ffff,
        ];
        match self.random.below(4) {
            0 => self.random.below(16) as i64,
            1 => self.random.below(0x1_0000) as i64,
            2 => self.random.below(0x8000_0000) as i64,
            _ => self.pick(&edges),
        }
    }

    fn literal(&mut self) -> Expr {
        let v = self.number();
        let (suffix, t) = match self.random.below(6) {
            0 => ("L", Long),
            1 => ("UL", ULong),
            2 if v <= 0xffff => ("U", UInt),
            _ if v <= 0x7fff => ("", Int),
            _ => ("", Long),
        };
        Expr {
            text: format!("{v}{suffix}"),
            t,
            v,
        }
    }

    fn leaf(&mut self) -> Expr {
        if self.random.below(3) == 0 {
            return self.literal();
        }
        let n = self.random.below(self.variables.len() as u64) as usize;
        let Variable { name, t, v } = &self.variables[n];
        Expr {
            text: name.clone(),
            t: *t,
            v: *v,
        }
    }

    fn unary(&mut self, depth: u32) -> Expr {
        let e = self.expr(depth - 1);
        if self.random.below(2) == 0 {
            let t = self.pick(&TYPES);
            let text = format!("({})({})", t.name(), e.text);
            return Expr {
                text,
                t,
                v: t.cut(e.v),
            };
        }
        let op = self.pick(&["-", "~", "!", "+"]);
        let text = format!("{op}({})", e.text);
        let t = if op == "!" { Int } else { e.t.promote() };
        let v = match op {
            "-" => -e.v,
            "~" => !e.v,
            "!" => i64::from(e.v == 0),
            _ => e.v,
        };
        Expr {
            text,
            t,
            v: t.cut(v),
        }
    }

    fn binary(&mut self, depth: u32) -> Expr {
        let a = self.expr(depth - 1);
        let b = self.expr(depth - 1);
        let t = a.t.usual(b.t);
        let mut op = self.pick(&BINARY);
        if matches!(op, "/" | "%") && t.cut(b.v) == 0 {
            op = "+";
        }
        let text = format!("({} {op} {})", a.text, b.text);
        Expr {
            text,
            t,
            v: work_out(op, t, a.v, b.v),
        }
    }

    /// The count is a number, or an expression that is cut to the width.
    fn count(&mut self, t: Type, depth: u32) -> Expr {
        let most = i64::from(t.size() * 8 - 1);
        if self.random.below(2) == 0 {
            let v = self.random.below(most as u64 + 1) as i64;
            return Expr {
                text: v.to_string(),
                t: Int,
                v,
            };
        }
        let e = self.expr(depth - 1);
        let t = e.t.usual(Int);
        Expr {
            text: format!("({} & {most})", e.text),
            t,
            v: t.cut(e.v) & most,
        }
    }

    fn shifted(&mut self, depth: u32) -> Expr {
        let a = self.expr(depth - 1);
        let t = a.t.promote();
        let by = self.count(t, depth);
        let op = self.pick(&["<<", ">>"]);
        let text = format!("({} {op} {})", a.text, by.text);
        Expr {
            text,
            t,
            v: shift(op, t, a.v, by.v),
        }
    }

    fn compared(&mut self, depth: u32) -> Expr {
        let a = self.expr(depth - 1);
        let b = self.expr(depth - 1);
        let t = a.t.usual(b.t);
        let (x, y) = (t.cut(a.v), t.cut(b.v));
        let op = self.pick(&COMPARE);
        let v = match op {
            "<" => x < y,
            ">" => x > y,
            "<=" => x <= y,
            ">=" => x >= y,
            "==" => x == y,
            _ => x != y,
        };
        let text = format!("({} {op} {})", a.text, b.text);
        Expr {
            text,
            t: Int,
            v: v.into(),
        }
    }

    fn logical(&mut self, depth: u32) -> Expr {
        let a = self.expr(depth - 1);
        let b = self.expr(depth - 1);
        let (x, y) = (a.v != 0, b.v != 0);
        let (op, v) = self.pick(&[("&&", x && y), ("||", x || y)]);
        let text = format!("({} {op} {})", a.text, b.text);
        Expr {
            text,
            t: Int,
            v: v.into(),
        }
    }

    fn conditional(&mut self, depth: u32) -> Expr {
        let a = self.expr(depth - 1);
        let b = self.expr(depth - 1);
        let c = self.expr(depth - 1);
        let t = b.t.usual(c.t);
        let text = format!("({} ? {} : {})", a.text, b.text, c.text);
        Expr {
            text,
            t,
            v: t.cut(if a.v != 0 { b.v } else { c.v }),
        }
    }

    fn expr(&mut self, depth: u32) -> Expr {
        if depth == 0 {
            return self.leaf();
        }
        match self.random.below(16) {
            0 | 1 => self.leaf(),
            2..=4 => self.unary(depth),
            5..=9 => self.binary(depth),
            10 | 11 => self.shifted(depth),
            12 => self.compared(depth),
            13 => self.logical(depth),
            14 => self.conditional(depth),
            _ => {
                let a = self.leaf();
                let b = self.expr(depth - 1);
                Expr {
                    text: format!("({}, {})", a.text, b.text),
                    ..b
                }
            }
        }
    }

    /// An assignment to a variable, as an expression whose value is used.
    fn assignment(&mut self) -> Expr {
        let e = self.expr(2);
        let n = self.random.below(self.variables.len() as u64) as usize;
        let op = self.pick(&[
            "", "+", "-", "*", "/", "%", "&", "|", "^", "<<", ">>", "++", "--",
        ]);
        let after = self.random.below(2) == 0;
        let Variable { name, t, v } = &mut self.variables[n];
        let (t, old) = (*t, *v);
        let usual = t.usual(e.t);
        if matches!(op, "++" | "--") {
            *v = t.cut(if op == "++" { old + 1 } else { old - 1 });
            let (text, v) = if after {
                (format!("{name}{op}"), old)
            } else {
                (format!("{op}{name}"), *v)
            };
            return Expr { text, t, v };
        }
        let (op, right, new) = match op {
            "" => ("", e.text, e.v),
            "<<" | ">>" => {
                let by = e.v & 7;
                (op, by.to_string(), shift(op, t.promote(), old, by))
            }
            "/" | "%" if usual.cut(e.v) == 0 => ("+", e.text, work_out("+", usual, old, e.v)),
            _ => (op, e.text, work_out(op, usual, old, e.v)),
        };
        *v = t.cut(new);
        Expr {
            text: format!("{name} {op}= {right}"),
            t,
            v: *v,
        }
    }

    fn declare(&mut self, prefix: &str) -> String {
        let mut out = String::new();
        for t in TYPES {
            let name = format!("{prefix}{}", self.variables.len());
            let n = self.number();
            let minus = self.random.below(2) == 0;
            let sign = if minus { "-" } else { "" };
            out += &format!("  {} {name} = {sign}{n};\n", t.name());
            let v = t.cut(if minus { -n } else { n });
            self.variables.push(Variable { name, t, v });
        }
        out
    }
}

/// What a program computes, and what it has to print for each.
struct Program {
    source: String,
    wants: Vec<(String, String)>,
}

fn program(seed: u64) -> Program {
    let mut w = Writer {
        random: Random(seed),
        variables: Vec::new(),
    };
    let globals = w.declare("g");
    let locals = w.declare("v");
    let mut source = format!("#include <stdio.h>\n{globals}int main(void) {{\n{locals}");
    let mut wants = Vec::new();
    for i in 0..STATEMENTS {
        let (e, size) = if i % 3 == 2 {
            (w.assignment(), String::new())
        } else {
            let e = w.expr(3);
            let size = format!("(int)sizeof({})", e.text);
            (e, size)
        };
        let bits = ULong.cut(e.v);
        if size.is_empty() {
            source += &format!("  printf(\"%lu\\n\", (unsigned long)({}));\n", e.text);
            wants.push((e.text, bits.to_string()));
        } else {
            source += &format!(
                "  printf(\"%lu %d\\n\", (unsigned long)({}), {size});\n",
                e.text
            );
            wants.push((e.text, format!("{bits} {}", e.t.size())));
        }
    }
    // The variables have kept what was assigned, and nothing else wrote there.
    for Variable { name, v, .. } in &w.variables {
        source += &format!("  printf(\"%lu\\n\", (unsigned long){name});\n");
        wants.push((name.clone(), ULong.cut(*v).to_string()));
    }
    source += "  return 0;\n}\n";
    Program { source, wants }
}

/// Builds and runs a program, and gives what is wrong.
fn check(seed: u64) -> Vec<String> {
    let Program { source, wants } = program(seed);
    let mut workshop = Workshop::with_source(&source).build("");
    let out = workshop.enter("./prog");
    let mut lines = out.lines().skip(1);
    let mut wrong = Vec::new();
    for (text, want) in wants {
        let got = lines.next().unwrap_or("nothing");
        if got != want {
            wrong.push(format!("seed {seed}: {text}\n    is {want}, not {got}"));
        }
    }
    if !wrong.is_empty() {
        wrong.push(source);
    }
    wrong
}

#[test]
fn random_expressions_have_their_values() {
    let first = seed().wrapping_mul(1000);
    let left = Mutex::new(first..first + PROGRAMS);
    let wrong = Mutex::new(Vec::new());
    let workers = thread::available_parallelism().map_or(4, |n| n.get().div_ceil(2));
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let next = left.lock().unwrap().next();
                    let Some(seed) = next else { break };
                    let found = check(seed);
                    wrong.lock().unwrap().extend(found);
                }
            });
        }
    });
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The lines of a random source for the assemblers.
const LINES: usize = 1500;
/// A branch goes at most this many lines, of 3 bytes each.
const REACH: usize = 40;

/// The mnemonic and the operand of every legal opcode, with zeros in it.
fn modes() -> Vec<(String, String)> {
    let mut modes = Vec::new();
    for op in 0..=255 {
        let mut c = Cpu::new();
        c.core.memory[0x1000] = op;
        let line = c.core.disassemble(0x1000, 0x1000).remove(0);
        if line.contains(".BYTE") {
            continue;
        }
        // The address and the bytes come first.
        let mut words = line
            .split_whitespace()
            .skip_while(|w| w.len() == 2 || w.len() > 3);
        let mnemonic = words.next().unwrap();
        modes.push((mnemonic.to_owned(), words.collect()));
    }
    modes
}

fn random_lines(seed: u64) -> String {
    let mut w = Writer {
        random: Random(seed),
        variables: Vec::new(),
    };
    let modes = modes();
    assert_eq!(modes.len(), 151, "legal opcodes: {modes:?}");
    let mut out = "* = $1000\n".to_owned();
    for i in 0..16 {
        out += &format!(
            "zp{i} = ${:02X}\nfar{i} = {}\n",
            w.random.below(240),
            w.random.below(0xff00)
        );
    }
    for i in 0..LINES {
        let (mnemonic, shape) = match modes.get(i) {
            Some(mode) => mode.clone(),
            None => modes[w.random.below(modes.len() as u64) as usize].clone(),
        };
        let any = w.random.below(LINES as u64);
        let name = w.random.below(16);
        let near = (i.saturating_sub(REACH) as u64 + w.random.below(2 * REACH as u64))
            .min(LINES as u64 - 1);
        let byte = w.random.below(256);
        let word = w.random.below(0x1_0000);
        let branch = mnemonic.starts_with('B') && mnemonic != "BIT" && mnemonic != "BRK";
        let operand = if branch {
            format!("L{near}")
        } else if shape.contains("$0000") {
            let of = [
                format!("${word:04X}"),
                format!("{}", word | 0x100),
                format!("L{any}"),
                format!("L{any}+{}", byte),
                format!("far{name}"),
            ];
            let n = w.random.below(of.len() as u64) as usize;
            shape.replace("$0000", &of[n])
        } else {
            let mut of = vec![
                format!("${byte:02X}"),
                format!("{byte}"),
                format!("zp{name}"),
                format!("zp{name}+{}", byte & 15),
            ];
            if shape.starts_with('#') {
                of.extend([
                    format!("<L{any}"),
                    format!(">L{any}"),
                    format!(">far{name}+{byte}"),
                ]);
            }
            let n = w.random.below(of.len() as u64) as usize;
            shape.replace("$00", &of[n])
        };
        let mnemonic = if byte & 1 == 0 {
            mnemonic
        } else {
            mnemonic.to_lowercase()
        };
        let comment = if name == 0 { " ; a comment" } else { "" };
        out += &format!("L{i}:\n  {mnemonic} {operand}{comment}\n");
    }
    out
}

#[test]
fn random_lines_assemble_as_on_the_host() {
    let source = random_lines(seed());
    let mut c = Cpu::new();
    let origin = assemble(&mut c, source.as_bytes()).unwrap();
    let mut workshop = Workshop::with_source("");
    workshop.root.write("lines.asm", &source);
    workshop.wants("asm lines.asm", "");
    let image = std::fs::read(workshop.root.join("lines")).unwrap();
    assert_eq!(image[..2], origin.to_le_bytes());
    let start = usize::from(origin);
    let host = &c.core.memory[start..start + image.len() - 2];
    let differs = image[2..].iter().zip(host).position(|(a, b)| a != b);
    assert_eq!(
        differs.map(|at| start + at),
        None,
        "an address differs in\n{source}"
    );
}
