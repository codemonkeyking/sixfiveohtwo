//! Random programs for mcc and random lines for asm. The seed is fixed;
//! `RANDOM_SEED=n` in the environment looks further.

use std::env;
use std::ops::Range;
use std::sync::Mutex;
use std::thread;

use six_assemble::assemble;
use six_cpu::Cpu;
use six_examples::Workshop;
use six_testroot::Random;

/// The programs of a run, and the statements of each.
const PROGRAMS: u64 = 40;
const STATEMENTS: usize = 14;

pub fn seed() -> u64 {
    let seed = env::var("RANDOM_SEED").ok();
    seed.map_or(6502, |seed| seed.parse().expect("RANDOM_SEED is a number"))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Type {
    Char,
    SChar,
    Int,
    UInt,
    Long,
    ULong,
}

pub use Type::*;

pub const TYPES: [Type; 6] = [Char, SChar, Int, UInt, Long, ULong];

impl Type {
    pub fn name(self) -> &'static str {
        match self {
            Char => "char",
            SChar => "signed char",
            Int => "int",
            UInt => "unsigned",
            Long => "long",
            ULong => "unsigned long",
        }
    }

    pub fn size(self) -> u32 {
        match self {
            Char | SChar => 1,
            Int | UInt => 2,
            Long | ULong => 4,
        }
    }

    /// The value that is left of `v` in this type.
    pub fn cut(self, v: i64) -> i64 {
        match self {
            Char => i64::from(v as u8),
            SChar => i64::from(v as i8),
            Int => i64::from(v as i16),
            UInt => i64::from(v as u16),
            Long => i64::from(v as i32),
            ULong => i64::from(v as u32),
        }
    }

    pub fn promote(self) -> Type {
        if self.size() == 1 { Int } else { self }
    }

    /// The type that an operator works in.
    pub fn usual(self, other: Type) -> Type {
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

pub const BINARY: [&str; 8] = ["*", "/", "%", "+", "-", "&", "^", "|"];
pub const COMPARE: [&str; 6] = ["<", ">", "<=", ">=", "==", "!="];

/// The value of a binary operator in type `t`, but for the shifts.
pub fn work_out(op: &str, t: Type, a: i64, b: i64) -> i64 {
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

pub fn shift(op: &str, t: Type, a: i64, by: i64) -> i64 {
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

/// Gives each seed to `check` on several threads, and fails with what is wrong.
pub fn check_all(seeds: Range<u64>, check: impl Fn(u64) -> Vec<String> + Sync) {
    let left = Mutex::new(seeds);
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

#[test]
fn random_expressions_have_their_values() {
    let first = seed().wrapping_mul(1000);
    check_all(first..first + PROGRAMS, check);
}

/// The lines of a random source for the assemblers.
const LINES: usize = 1500;
/// Every third line has a label.
const LABELS: u64 = 3;
/// A branch goes at most this many lines, of up to 5 bytes each.
const REACH: usize = 22;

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
        let any = w.random.below(LINES as u64) / LABELS * LABELS;
        let name = w.random.below(16);
        let near = (i as u64 + w.random.below(2 * REACH as u64))
            .saturating_sub(REACH as u64)
            .min(LINES as u64 - 1)
            .next_multiple_of(LABELS)
            .min((LINES as u64 - 1) / LABELS * LABELS);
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
        // Some of these reach and others do not (ADR 0172).
        let (mnemonic, operand) = if branch && byte & 2 == 0 {
            let far =
                (i as u64 + w.random.below(8 * REACH as u64)).saturating_sub(4 * REACH as u64);
            (
                mnemonic.replace('B', "J").replace('b', "j"),
                format!("L{}", far.min(LINES as u64 - 1) / LABELS * LABELS),
            )
        } else {
            (mnemonic, operand)
        };
        let comment = if name == 0 { " ; a comment" } else { "" };
        if (i as u64).is_multiple_of(LABELS) {
            out += &format!("L{i}:\n");
        }
        out += &format!("  {mnemonic} {operand}{comment}\n");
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

/// Odd lines, each in a source of its own.
const ODD: usize = 400;

/// Lines that every seed tries: a value that is not there, and what is close to
/// that.
const MISSING: [&str; 19] = [
    "JEQ", "JNE", "JCC", "JCS", "JMI", "JPL", "JVC", "JVS", "jne ; x", "BNE", "LDA #", ".byte 1,",
    ".byte ,", "LDA <", "JNE <", "JNE A", "JNE #", "LDA ,X", "JMP",
];

/// A line that is often wrong: a mode that the instruction may not have, a
/// value that may not fit, a directive with something else behind it.
fn odd_line(random: &mut Random, modes: &[(String, String)]) -> String {
    let mut pick = |of: &[&str]| of[random.below(of.len() as u64) as usize].to_owned();
    let value = pick(&[
        "0",
        "$10",
        "255",
        "256",
        "300",
        "$100",
        "$FFFF",
        "65535",
        "65536",
        "70000",
        "$12345",
        "$80000000",
        "99999999999",
        "zp",
        "far",
        "late",
        "low",
        "low+1",
        "<low",
        "nowhere",
        "<far",
        ">far",
        "<late",
        "$",
        "zp+1",
        "zp+256",
        "far+65535",
        "far+65536",
        "zp+zp",
        "zp+",
        "$FF+1",
        "<$1FF+1",
        "12x",
        "$1G",
        "-1",
        "",
        "A",
    ]);
    let shape = pick(&[
        "#V", "V", "V,X", "V,Y", "(V,X)", "(V),Y", "(V)", "(V", "V,", "V,Z", "(V),X", "(V,Y)", "",
        "A", "a", "# V", "V , x", "#V,X", "V V",
    ]);
    let directive = pick(&[
        ".byte V",
        ".byte V,1",
        ".byte",
        ".byte 1,",
        ".byte $12,$aB , $3,$04,V,$00",
        ".byte $12,",
        ".byte $12,,$13",
        ".byte $1G,$12",
        ".byte $G1",
        ".byte $,$123",
        ".byte $123,$1",
        ".byte $1",
        ".byte $",
        ".byte ,",
        "* = V",
        "* V",
        ".org V",
        ".org",
        "n = V",
        "zp = V",
        "lda = V",
        "n =",
        "= V",
        "far:",
        "n: n:",
        "n: .byte 1",
        "1x: NOP",
        ".text \"a\"",
        ".text \"a",
        ".text a",
        ".text",
        ".text \"",
        ".need",
        ".need zp",
        ".need late",
        ".need a,b",
        ".need a b",
        ".needs",
        ".endneed",
        ".endneed x",
        ".overlay x",
        ".overlay 99",
        ".overlay -1",
        ".overlays",
        "two 1",
        "two 1,2,3",
        "two",
        "two V,1",
        ".macro",
        ".macro 1",
        ".endmacro",
        ".include",
        ".include x",
        ".include \"gone.asm\"",
        ".what",
        "JEQ late",
        "JNE V",
        "JCC V,X",
        "jpl = V",
        "LDAX",
        "LD",
        "LDA#1",
        "nop:",
        "n : NOP",
    ]);
    let n = random.below(modes.len() as u64) as usize;
    if random.below(3) == 0 {
        directive.replace('V', &value)
    } else {
        format!("{} {}", modes[n].0, shape.replace('V', &value))
    }
}

/// What one assembler refuses, the other does too, and for the same reason (ADR
/// 0169).
#[test]
fn odd_lines_are_refused_as_on_the_host() {
    let modes = modes();
    let mut random = Random(seed());
    let mut workshop = Workshop::with_source("");
    let mut wrong = Vec::new();
    let mut refused = 0;
    let fixed = MISSING.map(str::to_owned).into_iter();
    let odd = (0..ODD).map(|_| odd_line(&mut random, &modes));
    for (n, line) in fixed.chain(odd).enumerate() {
        let source = format!(
            "* = $1000\nzp = $20\nfar = $1234\n.macro two a, b\n  LDA #a\n  LDX #b\n.endmacro\n  \
             NOP\n{line}\nlate:\n  RTS\nlow = $30\n"
        );
        workshop.root.write("odd.asm", &source);
        let _ = std::fs::remove_file(workshop.root.join("odd"));
        let printed = workshop.enter("asm odd.asm");
        let image = std::fs::read(workshop.root.join("odd")).ok();
        let mut c = Cpu::new();
        let options = six_assemble::Options {
            dir: Some(workshop.root.path()),
            ..Default::default()
        };
        match six_assemble::assemble_with(&mut c, source.as_bytes(), &options) {
            Ok(origin) => {
                let same = image.as_ref().is_some_and(|image| {
                    let start = usize::from(origin);
                    let host = &c.core.memory[start..start + image.len() - 2];
                    image[..2] == origin.to_le_bytes() && &image[2..] == host
                });
                if !same {
                    wrong.push(format!("{line}: the host takes it\n    {printed}"));
                }
            }
            Err(err) => {
                refused += usize::from(n >= MISSING.len());
                if image.is_some() || !printed.contains(&format!(": {err}\n")) {
                    wrong.push(format!("{line}: the host says {err}\n    {printed}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
    assert!((ODD / 4..ODD).contains(&refused), "{refused} refused");
}
