//! Random whole programs for mcc: functions, loops, arrays, structs and
//! pointers. Each is made as a tree, which is written as C and also run here,
//! so that what it has to print is known. The seed is that of `random`.

use std::fmt::Write;

use six_examples::Workshop;
use six_testroot::Random;

use crate::random::{
    BINARY, COMPARE, Int, Long, TYPES, Type, UInt, ULong, check_all, seed, shift, work_out,
};

const PROGRAMS: u64 = 24;
/// One that nests deeper than this, as nested counts, mcc may refuse.
const DEEPEST: usize = 230;
const FUNCTIONS: usize = 4;
/// A program that takes more steps than this is not used.
const STEPS: u32 = 4000;

/// A wrong loop may never end. No build takes a third of this.
const CYCLES: u64 = 3_000_000_000;

/// How each program in turn is compiled.
const OPTIONS: [&str; 4] = ["", "-overlay -segsize 1500", "-paged", ""];

/// The members of `struct pair`.
const MEMBERS: [(&str, Type); 3] = [("a", Int), ("b", Type::Char), ("c", Long)];

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Scalar(Type),
    Array(Type, usize),
    Struct,
    Structs(usize),
}

use Shape::*;

impl Shape {
    fn count(self) -> usize {
        match self {
            Scalar(_) | Struct => 1,
            Array(_, n) | Structs(n) => n,
        }
    }
}

#[derive(Clone)]
struct Object {
    name: String,
    shape: Shape,
    /// A parameter that points to what the caller has.
    pointer: bool,
    /// A loop counts with it, so nothing else may write it.
    counter: bool,
    /// It is declared `register`.
    register: bool,
}

/// A variable, by its number among the globals or in the function.
#[derive(Clone, Copy)]
enum Which {
    Global(usize),
    Local(usize),
}

struct Place {
    text: String,
    of: Which,
    index: Option<Box<Ex>>,
    member: Option<usize>,
    t: Type,
}

enum Kind {
    Number(i64),
    Read(Box<Place>),
    Cast(Box<Ex>),
    Unary(char, Box<Ex>),
    Binary(&'static str, Box<Ex>, Box<Ex>),
    Shift(&'static str, Box<Ex>, Box<Ex>),
    Compare(&'static str, Box<Ex>, Box<Ex>),
    Logical(bool, Box<Ex>, Box<Ex>),
    Choice(Box<Ex>, Box<Ex>, Box<Ex>),
    Call(usize, Vec<Arg>),
}

enum Arg {
    Value(Ex),
    Object(Which),
}

struct Ex {
    text: String,
    t: Type,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Before,
    Behind,
    Plus,
}

impl Way {
    fn text(self, place: &str, by: i64) -> String {
        let op = if by > 0 { "+" } else { "-" };
        match self {
            Way::Before => format!("{op}{op}{place}"),
            Way::Behind => format!("{place}{op}{op}"),
            Way::Plus => format!("{place} {op}= 1"),
        }
    }
}

enum Statement {
    Assign(Place, &'static str, Ex),
    /// ++ or --, by what it adds, before the place or behind it, or += 1.
    Step(Place, i64, Way),
    /// The first place gets the value of a ++ or -- of the second.
    Keep(Place, Place, i64, Way),
    Copy(Which, Which),
    Print(Ex),
    If(Ex, Vec<Statement>, Vec<Statement>),
    /// A counter that goes from 0 up to a number.
    For(usize, i64, Vec<Statement>),
    /// A counter that goes down to 0, tested before the body or after it.
    While(usize, i64, Vec<Statement>),
    Do(usize, i64, Vec<Statement>),
    Switch(Ex, Vec<(Option<i64>, Vec<Statement>, bool)>),
    Break,
    Continue,
    Return(Ex),
}

struct Function {
    name: String,
    returns: Type,
    /// The parameters come first.
    locals: Vec<Object>,
    params: usize,
    body: Vec<Statement>,
    /// It writes only what is its own, so that the order of calls in an
    /// expression does not matter.
    pure: bool,
}

struct Program {
    globals: Vec<Object>,
    functions: Vec<Function>,
}

// ---- making one ----

struct Maker {
    random: Random,
    globals: Vec<Object>,
    functions: Vec<Function>,
    locals: Vec<Object>,
    pure: bool,
    returns: Type,
    loops: u32,
    /// The counters of the loops around, and the most that each is there.
    counts: Vec<(usize, i64)>,
}

impl Maker {
    fn below(&mut self, n: usize) -> usize {
        self.random.below(n as u64) as usize
    }

    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())]
    }

    fn object(&mut self, name: String, shapes: bool) -> Object {
        // The code for bytes has the most cases.
        let t = if self.below(3) == 0 {
            Type::Char
        } else {
            self.pick(&TYPES)
        };
        let shape = match self.below(if shapes { 6 } else { 1 }) {
            0..=2 => Scalar(t),
            3 => Array(t, self.pick(&[2, 4, 8])),
            4 => Struct,
            _ => Structs(self.pick(&[2, 4])),
        };
        Object {
            name,
            shape,
            pointer: false,
            counter: false,
            register: false,
        }
    }

    fn get(&self, of: Which) -> &Object {
        match of {
            Which::Global(n) => &self.globals[n],
            Which::Local(n) => &self.locals[n],
        }
    }

    fn all(&self) -> Vec<Which> {
        let globals = (0..self.globals.len()).map(Which::Global);
        globals
            .chain((0..self.locals.len()).map(Which::Local))
            .collect()
    }

    /// A place to read, or to write.
    fn place(&mut self, depth: u32, write: bool) -> Option<Place> {
        let mut all = self.all();
        if write {
            let pure = self.pure;
            all.retain(|&of| {
                let object = self.get(of);
                let own = matches!(of, Which::Local(_)) && !object.pointer;
                !object.counter && (own || !pure)
            });
        }
        if all.is_empty() {
            return None;
        }
        let mut of = self.pick(&all);
        // More often through a pointer than by chance.
        all.retain(|&of| self.get(of).pointer);
        if !all.is_empty() && self.below(2) == 0 {
            of = self.pick(&all);
        }
        let Object { name, shape, .. } = self.get(of).clone();
        let index =
            matches!(shape, Array(..) | Structs(_)).then(|| self.index(depth, shape.count()));
        let at = index.as_ref().map_or("0", |e| e.text.as_str());
        let other = self.random.below(4) == 0;
        let (mut text, member, t) = match shape {
            Scalar(t) => (name, None, t),
            Array(t, _) if other => (format!("*({name} + {at})"), None, t),
            Array(t, _) => (format!("{name}[{at}]"), None, t),
            Struct | Structs(_) => {
                let n = self.random.below(MEMBERS.len() as u64) as usize;
                let (member, t) = MEMBERS[n];
                let text = match shape {
                    Struct if self.get(of).pointer => format!("{name}->{member}"),
                    Struct => format!("{name}.{member}"),
                    _ if other => format!("({name} + {at})->{member}"),
                    _ => format!("{name}[{at}].{member}"),
                };
                (text, Some(n), t)
            }
        };
        if text.starts_with('*') {
            text = format!("({text})");
        }
        Some(Place {
            text,
            of,
            index: index.map(Box::new),
            member,
            t,
        })
    }

    /// An expression that stays below a power of 2.
    fn index(&mut self, depth: u32, count: usize) -> Ex {
        let mut fits = self.counts.clone();
        fits.retain(|&(_, most)| most < count as i64);
        if !fits.is_empty() && self.below(2) == 0 {
            let (n, _) = self.pick(&fits);
            let place = self.local(n);
            return Ex {
                text: place.text.clone(),
                t: place.t,
                kind: Kind::Read(Box::new(place)),
            };
        }
        if self.below(3) == 0 || depth == 0 {
            let n = self.below(count) as i64;
            return number(n, Int, "");
        }
        let e = self.expr(depth - 1);
        self.masked(e, count as i64 - 1)
    }

    fn masked(&mut self, e: Ex, most: i64) -> Ex {
        binary("&", e, number(most, Int, ""))
    }

    fn literal(&mut self) -> Ex {
        match self.below(6) {
            0 => number(self.random.below(0x8000_0000) as i64, Long, "L"),
            1 => number(self.random.below(0x1_0000) as i64, UInt, "U"),
            2 => number(self.random.below(0x8000) as i64, Int, ""),
            _ => number(
                self.pick(&[0, 1, 2, 3, 5, 10, 127, 128, 200, 255, 256]),
                Int,
                "",
            ),
        }
    }

    fn leaf(&mut self, depth: u32) -> Ex {
        if self.below(4) == 0 {
            return self.literal();
        }
        let place = self.place(depth, false);
        let place = place.expect("there are globals");
        Ex {
            text: place.text.clone(),
            t: place.t,
            kind: Kind::Read(Box::new(place)),
        }
    }

    /// Something with a value but no effect.
    fn expr(&mut self, depth: u32) -> Ex {
        if depth == 0 {
            return self.leaf(0);
        }
        let a = self.expr(depth - 1);
        match self.below(16) {
            0..=3 => self.leaf(depth),
            4 => {
                let t = self.pick(&TYPES);
                let text = format!("({})({})", t.name(), a.text);
                Ex {
                    text,
                    t,
                    kind: Kind::Cast(Box::new(a)),
                }
            }
            5 => {
                let op = self.pick(&['-', '~', '!']);
                let t = if op == '!' { Int } else { a.t.promote() };
                let text = format!("{op}({})", a.text);
                Ex {
                    text,
                    t,
                    kind: Kind::Unary(op, Box::new(a)),
                }
            }
            6..=9 => {
                let mut b = self.expr(depth - 1);
                let op = self.pick(&BINARY);
                if matches!(op, "/" | "%") {
                    b = binary("|", b, number(1, Int, ""));
                }
                binary(op, a, b)
            }
            10 => {
                let b = self.expr(depth - 1);
                let t = a.t.promote();
                let by = self.masked(b, i64::from(t.size() * 8 - 1));
                let op = self.pick(&["<<", ">>"]);
                let text = format!("({} {op} {})", a.text, by.text);
                Ex {
                    text,
                    t,
                    kind: Kind::Shift(op, Box::new(a), Box::new(by)),
                }
            }
            11 | 12 => {
                // Often with a small number, close to what the left side may be.
                let (a, b) = if self.below(2) == 0 {
                    let a = if self.below(2) == 0 {
                        self.masked(a, 7)
                    } else {
                        a
                    };
                    let n = self.below(8) as i64;
                    (a, number(n, Int, ""))
                } else {
                    (a, self.expr(depth - 1))
                };
                let op = self.pick(&COMPARE);
                let text = format!("({} {op} {})", a.text, b.text);
                Ex {
                    text,
                    t: Int,
                    kind: Kind::Compare(op, Box::new(a), Box::new(b)),
                }
            }
            13 => {
                let b = self.expr(depth - 1);
                let and = self.below(2) == 0;
                let text = format!("({} {} {})", a.text, if and { "&&" } else { "||" }, b.text);
                Ex {
                    text,
                    t: Int,
                    kind: Kind::Logical(and, Box::new(a), Box::new(b)),
                }
            }
            14 => {
                let (b, c) = (self.expr(depth - 1), self.expr(depth - 1));
                let t = b.t.usual(c.t);
                let text = format!("({} ? {} : {})", a.text, b.text, c.text);
                Ex {
                    text,
                    t,
                    kind: Kind::Choice(Box::new(a), Box::new(b), Box::new(c)),
                }
            }
            _ => {
                let mut pure: Vec<usize> = (0..self.functions.len()).collect();
                pure.retain(|&n| self.functions[n].pure);
                if pure.is_empty() {
                    return a;
                }
                let n = self.pick(&pure);
                self.call(n).unwrap_or(a)
            }
        }
    }

    /// A statement that calls a function and keeps its value. What the function
    /// writes may be read by the place, so that is a local.
    fn call_alone(&mut self, n: usize) -> Option<Statement> {
        let mut own: Vec<usize> = (0..self.locals.len()).collect();
        own.retain(|&n| matches!(self.locals[n].shape, Scalar(_)) && !self.locals[n].counter);
        if own.is_empty() || self.pure && !self.functions[n].pure {
            return None;
        }
        let to = self.pick(&own);
        let e = self.call(n)?;
        Some(Statement::Assign(self.local(to), "", e))
    }

    /// A local that is a number.
    fn local(&self, n: usize) -> Place {
        let Scalar(t) = self.locals[n].shape else {
            unreachable!()
        };
        Place {
            text: self.locals[n].name.clone(),
            of: Which::Local(n),
            index: None,
            member: None,
            t,
        }
    }

    /// A ++ or --, whose value a local may keep.
    fn stepped(&mut self) -> Option<Statement> {
        let place = self.place(1, true)?;
        let by = self.pick(&[1, -1]);
        let way = self.pick(&[Way::Before, Way::Behind, Way::Plus]);
        let mut own: Vec<usize> = (0..self.locals.len()).collect();
        own.retain(|&n| {
            let object = &self.locals[n];
            let same = matches!(place.of, Which::Local(of) if of == n);
            matches!(object.shape, Scalar(_)) && !object.counter && !same
        });
        if own.is_empty() || self.below(2) == 0 {
            return Some(Statement::Step(place, by, way));
        }
        let to = self.pick(&own);
        Some(Statement::Keep(self.local(to), place, by, way))
    }

    /// A call to a function above, whose pointers get objects of their shape.
    fn call(&mut self, n: usize) -> Option<Ex> {
        let function = &self.functions[n];
        let (name, returns) = (function.name.clone(), function.returns);
        let params = function.locals[..function.params].to_vec();
        let mut args = Vec::new();
        let mut texts = Vec::new();
        for param in params {
            if !param.pointer {
                let e = self.expr(1);
                texts.push(e.text.clone());
                args.push(Arg::Value(e));
                continue;
            }
            let mut all = self.all();
            // An array of structs is also a pointer to its first.
            all.retain(|&of| self.get(of).shape == param.shape);
            if all.is_empty() {
                return None;
            }
            let of = self.pick(&all);
            let object = self.get(of);
            let address = object.shape == Struct && !object.pointer;
            texts.push(format!("{}{}", if address { "&" } else { "" }, object.name));
            args.push(Arg::Object(of));
        }
        Some(Ex {
            text: format!("{name}({})", texts.join(", ")),
            t: returns,
            kind: Kind::Call(n, args),
        })
    }

    fn counter(&mut self) -> usize {
        let name = format!("n{}", self.locals.len());
        let t = self.pick(&[Int, Type::Char, UInt, Long]);
        self.locals.push(Object {
            name,
            shape: Scalar(t),
            pointer: false,
            counter: true,
            register: self.random.below(2) == 0,
        });
        self.locals.len() - 1
    }

    fn block(&mut self, depth: u32) -> Vec<Statement> {
        let n = 1 + self.below(3);
        (0..n).filter_map(|_| self.statement(depth)).collect()
    }

    fn statement(&mut self, depth: u32) -> Option<Statement> {
        let kind = self.below(if depth == 0 { 9 } else { 17 });
        Some(match kind {
            0..=3 => {
                let place = self.place(1, true)?;
                let op = self.pick(&["", "", "", "+", "-", "*", "&", "|", "^", "<<", ">>"]);
                let mut e = self.expr(2);
                if op.len() == 2 {
                    e = self.masked(e, 7);
                }
                Statement::Assign(place, op, e)
            }
            4 => self.stepped()?,
            5 => Statement::Print(self.expr(2)),
            6 => {
                let all: Vec<_> = (0..self.functions.len()).collect();
                if all.is_empty() {
                    return None;
                }
                let n = self.pick(&all);
                self.call_alone(n)?
            }
            7 => {
                let mut all = self.all();
                all.retain(|&of| self.get(of).shape == Struct);
                if all.is_empty() || self.pure {
                    return None;
                }
                Statement::Copy(self.pick(&all), self.pick(&all))
            }
            8 => {
                if self.loops == 0 {
                    let e = self.expr(1);
                    let returned = self.expr(1);
                    return Some(Statement::If(
                        e,
                        vec![Statement::Return(returned)],
                        Vec::new(),
                    ));
                }
                let out = if self.below(2) == 0 {
                    Statement::Break
                } else {
                    Statement::Continue
                };
                Statement::If(self.expr(1), vec![out], Vec::new())
            }
            9..=11 => {
                let test = self.expr(2);
                let yes = self.block(depth - 1);
                let no = if self.below(2) == 0 {
                    self.block(depth - 1)
                } else {
                    Vec::new()
                };
                Statement::If(test, yes, no)
            }
            12..=15 => {
                let n = self.counter();
                let times = 1 + self.below(6) as i64;
                self.loops += 1;
                self.counts.push((n, times - i64::from(kind != 15)));
                let body = self.block(depth - 1);
                self.counts.pop();
                self.loops -= 1;
                match kind {
                    12 | 13 => Statement::For(n, times, body),
                    14 => Statement::While(n, times, body),
                    _ => Statement::Do(n, times, body),
                }
            }
            _ => {
                let e = self.expr(1);
                let e = self.masked(e, 3);
                // A break inside would end the switch, so there is none.
                let loops = std::mem::replace(&mut self.loops, 0);
                let mut cases = Vec::new();
                for label in [Some(0), Some(2), None, Some(1)] {
                    let ends = self.below(4) != 0;
                    cases.push((label, self.block(depth - 1), ends));
                }
                self.loops = loops;
                Statement::Switch(e, cases)
            }
        })
    }

    fn function(&mut self, name: String, params: usize) {
        self.locals.clear();
        self.pure = params > 0 && self.below(2) == 0;
        self.returns = self.pick(&TYPES);
        for n in 0..params {
            let mut object = self.object(format!("p{n}"), false);
            // A pointer is to something that a caller can have.
            if self.below(3) != 0 {
                let of = self.below(self.globals.len());
                object.shape = self.globals[of].shape;
            }
            object.pointer = !matches!(object.shape, Scalar(_));
            object.register = self.below(2) == 0;
            self.locals.push(object);
        }
        for n in 0..3 {
            // One of them can keep the value of a call.
            let mut object = self.object(format!("v{n}"), n != 0);
            object.register = matches!(object.shape, Scalar(_)) && self.below(2) == 0;
            self.locals.push(object);
        }
        let mut body: Vec<_> = (0..5).filter_map(|_| self.statement(2)).collect();
        if params == 0 {
            body.extend((0..FUNCTIONS).filter_map(|n| self.call_alone(n)));
        }
        body.push(Statement::Return(self.expr(2)));
        self.functions.push(Function {
            name,
            returns: self.returns,
            locals: std::mem::take(&mut self.locals),
            params,
            body,
            pure: self.pure,
        });
    }
}

fn number(v: i64, t: Type, suffix: &str) -> Ex {
    Ex {
        text: format!("{v}{suffix}"),
        t,
        kind: Kind::Number(v),
    }
}

fn binary(op: &'static str, a: Ex, b: Ex) -> Ex {
    Ex {
        text: format!("({} {op} {})", a.text, b.text),
        t: a.t.usual(b.t),
        kind: Kind::Binary(op, Box::new(a), Box::new(b)),
    }
}

fn make(seed: u64) -> Program {
    let mut maker = Maker {
        random: Random(seed),
        globals: Vec::new(),
        functions: Vec::new(),
        locals: Vec::new(),
        pure: false,
        returns: Int,
        loops: 0,
        counts: Vec::new(),
    };
    for n in 0..8 {
        let object = maker.object(format!("g{n}"), true);
        maker.globals.push(object);
    }
    for n in 0..FUNCTIONS {
        let params = 1 + maker.below(3);
        maker.function(format!("f{n}"), params);
    }
    maker.function("work".to_owned(), 0);
    Program {
        globals: maker.globals,
        functions: maker.functions,
    }
}

// ---- writing it ----

fn declared(object: &Object) -> String {
    let Object {
        name,
        shape,
        pointer,
        register,
        ..
    } = object;
    let class = if *register { "register " } else { "" };
    let star = if *pointer { "*" } else { "" };
    let count = match shape {
        Array(_, n) | Structs(n) if !pointer => format!("[{n}]"),
        _ => String::new(),
    };
    let t = match shape {
        Scalar(t) | Array(t, _) => t.name(),
        Struct | Structs(_) => "struct pair",
    };
    format!("{class}{t} {star}{name}{count}")
}

/// Every cell of an object, with its type.
fn cells(object: &Object) -> Vec<(String, Type)> {
    let name = &object.name;
    let members = |of: String| MEMBERS.map(|(member, t)| (format!("{of}.{member}"), t));
    match object.shape {
        Scalar(t) => vec![(name.clone(), t)],
        Array(t, n) => (0..n).map(|i| (format!("{name}[{i}]"), t)).collect(),
        Struct => members(name.clone()).into(),
        Structs(n) => (0..n)
            .flat_map(|i| members(format!("{name}[{i}]")))
            .collect(),
    }
}

struct Printer<'a> {
    out: String,
    globals: &'a [Object],
    locals: &'a [Object],
}

impl Printer<'_> {
    fn line(&mut self, deep: usize, text: &str) {
        writeln!(self.out, "{}{text}", "  ".repeat(deep)).unwrap();
    }

    fn block(&mut self, deep: usize, body: &[Statement]) {
        for statement in body {
            self.statement(deep, statement);
        }
    }

    fn whole(&self, of: Which) -> String {
        let object = match of {
            Which::Global(n) => &self.globals[n],
            Which::Local(n) => &self.locals[n],
        };
        format!("{}{}", if object.pointer { "*" } else { "" }, object.name)
    }

    fn statement(&mut self, deep: usize, statement: &Statement) {
        match statement {
            Statement::Assign(place, op, e) => {
                self.line(deep, &format!("{} {op}= {};", place.text, e.text));
            }
            Statement::Step(place, by, way) => {
                self.line(deep, &format!("{};", way.text(&place.text, *by)));
            }
            Statement::Keep(to, place, by, way) => {
                let text = way.text(&place.text, *by);
                self.line(deep, &format!("{} = ({text});", to.text));
            }
            Statement::Copy(to, from) => {
                let text = format!("{} = {};", self.whole(*to), self.whole(*from));
                self.line(deep, &text);
            }
            Statement::Print(e) => {
                self.line(
                    deep,
                    &format!("printf(\"%lu\\n\", (unsigned long)({}));", e.text),
                );
            }
            Statement::If(e, yes, no) => {
                self.line(deep, &format!("if ({}) {{", e.text));
                self.block(deep + 1, yes);
                if !no.is_empty() {
                    self.line(deep, "} else {");
                    self.block(deep + 1, no);
                }
                self.line(deep, "}");
            }
            Statement::For(n, times, body) => {
                let name = &self.locals[*n].name;
                let head = format!("for ({name} = 0; {name} < {times}; ++{name}) {{");
                self.line(deep, &head);
                self.block(deep + 1, body);
                self.line(deep, "}");
            }
            Statement::While(n, times, body) => {
                let name = &self.locals[*n].name;
                let head = format!(
                    "{name} = {times};\n{}while ({name}--) {{",
                    "  ".repeat(deep)
                );
                self.line(deep, &head);
                self.block(deep + 1, body);
                self.line(deep, "}");
            }
            Statement::Do(n, times, body) => {
                let name = &self.locals[*n].name;
                let (head, tail) = (
                    format!("{name} = {times};"),
                    format!("}} while (--{name});"),
                );
                self.line(deep, &head);
                self.line(deep, "do {");
                self.block(deep + 1, body);
                self.line(deep, &tail);
            }
            Statement::Switch(e, cases) => {
                self.line(deep, &format!("switch ({}) {{", e.text));
                for (label, body, ends) in cases {
                    let label = label.map_or("default:".into(), |v| format!("case {v}:"));
                    self.line(deep, &label);
                    self.block(deep + 1, body);
                    if *ends {
                        self.line(deep + 1, "break;");
                    }
                }
                self.line(deep, "}");
            }
            Statement::Break => self.line(deep, "break;"),
            Statement::Continue => self.line(deep, "continue;"),
            Statement::Return(e) => self.line(deep, &format!("return {};", e.text)),
        }
    }
}

fn source(program: &Program) -> String {
    let members = MEMBERS.map(|(name, t)| format!("{} {name}; ", t.name()));
    let mut out = format!(
        "#include <stdio.h>\nstruct pair {{ {}}};\n",
        members.concat()
    );
    for object in &program.globals {
        writeln!(out, "{};", declared(object)).unwrap();
    }
    for f in &program.functions {
        let params: Vec<_> = f.locals[..f.params].iter().map(declared).collect();
        let params = if params.is_empty() {
            "void".to_owned()
        } else {
            params.join(", ")
        };
        writeln!(out, "{} {}({params}) {{", f.returns.name(), f.name).unwrap();
        let mut printer = Printer {
            out,
            globals: &program.globals,
            locals: &f.locals,
        };
        for object in &f.locals[f.params..] {
            printer.line(1, &format!("{};", declared(object)));
        }
        // A local has no value until it gets one.
        for (cell, _) in f.locals[f.params..].iter().flat_map(cells) {
            printer.line(1, &format!("{cell} = 0;"));
        }
        printer.block(1, &f.body);
        out = printer.out + "}\n";
    }
    out += "int main(void) {\n  printf(\"%lu\\n\", (unsigned long)work());\n";
    for (cell, _) in program.globals.iter().flat_map(cells) {
        writeln!(out, "  printf(\"%lu\\n\", (unsigned long){cell});").unwrap();
    }
    out + "  return 0;\n}\n"
}

// ---- running it ----

enum Flow {
    On,
    Break,
    Continue,
    Return(i64),
}

/// The program took too many steps.
struct TooLong;

struct Machine<'a> {
    program: &'a Program,
    /// The cells of every object that was made. The globals come first.
    objects: Vec<Vec<i64>>,
    printed: Vec<i64>,
    steps: u32,
}

/// The objects that the locals of a call stand for.
type Frame = Vec<usize>;

impl Machine<'_> {
    fn object(frame: &Frame, of: Which) -> usize {
        match of {
            Which::Global(n) => n,
            Which::Local(n) => frame[n],
        }
    }

    fn cell(&mut self, frame: &Frame, place: &Place) -> Result<(usize, usize), TooLong> {
        let index = match &place.index {
            Some(e) => self.value(frame, e)? as usize,
            None => 0,
        };
        let at = place.member.map_or(index, |m| index * MEMBERS.len() + m);
        Ok((Self::object(frame, place.of), at))
    }

    fn value(&mut self, frame: &Frame, e: &Ex) -> Result<i64, TooLong> {
        let v = match &e.kind {
            Kind::Number(v) => *v,
            Kind::Read(place) => {
                let (object, at) = self.cell(frame, place)?;
                self.objects[object][at]
            }
            Kind::Cast(a) => self.value(frame, a)?,
            Kind::Unary(op, a) => {
                let v = self.value(frame, a)?;
                match op {
                    '-' => -v,
                    '~' => !v,
                    _ => i64::from(v == 0),
                }
            }
            Kind::Binary(op, a, b) => {
                let (a, b) = (self.value(frame, a)?, self.value(frame, b)?);
                work_out(op, e.t, a, b)
            }
            Kind::Shift(op, a, b) => {
                let (a, b) = (self.value(frame, a)?, self.value(frame, b)?);
                shift(op, e.t, a, b)
            }
            Kind::Compare(op, a, b) => {
                let t = a.t.usual(b.t);
                let a = t.cut(self.value(frame, a)?);
                let b = t.cut(self.value(frame, b)?);
                i64::from(match *op {
                    "<" => a < b,
                    ">" => a > b,
                    "<=" => a <= b,
                    ">=" => a >= b,
                    "==" => a == b,
                    _ => a != b,
                })
            }
            Kind::Logical(and, a, b) => {
                let a = self.value(frame, a)? != 0;
                i64::from(if a == *and {
                    self.value(frame, b)? != 0
                } else {
                    a
                })
            }
            Kind::Choice(a, b, c) => {
                let way = if self.value(frame, a)? != 0 { b } else { c };
                self.value(frame, way)?
            }
            Kind::Call(n, args) => self.call(frame, *n, args)?,
        };
        Ok(e.t.cut(v))
    }

    fn call(&mut self, frame: &Frame, n: usize, args: &[Arg]) -> Result<i64, TooLong> {
        let program = self.program;
        let f = &program.functions[n];
        let mut inner = Frame::new();
        for (object, arg) in f.locals.iter().zip(args) {
            inner.push(match arg {
                Arg::Object(of) => Self::object(frame, *of),
                Arg::Value(e) => {
                    let Scalar(t) = object.shape else {
                        unreachable!()
                    };
                    let v = t.cut(self.value(frame, e)?);
                    self.objects.push(vec![v]);
                    self.objects.len() - 1
                }
            });
        }
        for object in &f.locals[f.params..] {
            self.objects.push(vec![0; cells(object).len()]);
            inner.push(self.objects.len() - 1);
        }
        match self.run(&inner, f, &f.body)? {
            Flow::Return(v) => Ok(f.returns.cut(v)),
            _ => unreachable!("every function ends with a return"),
        }
    }

    fn run(&mut self, frame: &Frame, f: &Function, body: &[Statement]) -> Result<Flow, TooLong> {
        for statement in body {
            let flow = self.step(frame, f, statement)?;
            if !matches!(flow, Flow::On) {
                return Ok(flow);
            }
        }
        Ok(Flow::On)
    }

    fn step(
        &mut self,
        frame: &Frame,
        f: &Function,
        statement: &Statement,
    ) -> Result<Flow, TooLong> {
        self.steps += 1;
        if self.steps > STEPS {
            return Err(TooLong);
        }
        match statement {
            Statement::Assign(place, op, e) => {
                let (object, at) = self.cell(frame, place)?;
                let v = self.value(frame, e)?;
                let old = self.objects[object][at];
                self.objects[object][at] = place.t.cut(match *op {
                    "" => v,
                    "<<" | ">>" => shift(op, place.t.promote(), old, v),
                    _ => work_out(op, place.t.usual(e.t), old, v),
                });
            }
            Statement::Step(place, by, _) => {
                let (object, at) = self.cell(frame, place)?;
                let cell = &mut self.objects[object][at];
                *cell = place.t.cut(*cell + by);
            }
            Statement::Keep(to, place, by, way) => {
                let (object, at) = self.cell(frame, place)?;
                let old = self.objects[object][at];
                let new = place.t.cut(old + by);
                self.objects[object][at] = new;
                let (object, at) = self.cell(frame, to)?;
                let kept = if *way == Way::Behind { old } else { new };
                self.objects[object][at] = to.t.cut(kept);
            }
            Statement::Copy(to, from) => {
                let from = self.objects[Self::object(frame, *from)].clone();
                self.objects[Self::object(frame, *to)] = from;
            }
            Statement::Print(e) => {
                let v = self.value(frame, e)?;
                self.printed.push(ULong.cut(v));
            }
            Statement::If(e, yes, no) => {
                let way = if self.value(frame, e)? != 0 { yes } else { no };
                return self.run(frame, f, way);
            }
            Statement::For(n, times, body) => {
                for i in 0..=*times {
                    self.objects[frame[*n]][0] = i;
                    if i < *times
                        && let Some(flow) = self.turn(frame, f, body)?
                    {
                        return Ok(flow);
                    }
                }
            }
            Statement::While(n, times, body) => {
                let Scalar(t) = f.locals[*n].shape else {
                    unreachable!()
                };
                for i in (-1..*times).rev() {
                    self.objects[frame[*n]][0] = t.cut(i);
                    if i >= 0
                        && let Some(flow) = self.turn(frame, f, body)?
                    {
                        return Ok(flow);
                    }
                }
            }
            Statement::Do(n, times, body) => {
                for i in (0..=*times).rev() {
                    self.objects[frame[*n]][0] = i;
                    if i > 0
                        && let Some(flow) = self.turn(frame, f, body)?
                    {
                        return Ok(flow);
                    }
                }
            }
            Statement::Switch(e, cases) => {
                let v = self.value(frame, e)?;
                let labelled = |want| cases.iter().position(|(label, ..)| *label == want);
                let first = labelled(Some(v)).or(labelled(None)).unwrap();
                for (_, body, ends) in &cases[first..] {
                    let flow = self.run(frame, f, body)?;
                    if !matches!(flow, Flow::On) {
                        return Ok(flow);
                    }
                    if *ends {
                        break;
                    }
                }
            }
            Statement::Break => return Ok(Flow::Break),
            Statement::Continue => return Ok(Flow::Continue),
            Statement::Return(e) => return Ok(Flow::Return(self.value(frame, e)?)),
        }
        Ok(Flow::On)
    }

    /// One turn of a loop, and how the loop ends if it does.
    fn turn(
        &mut self,
        frame: &Frame,
        f: &Function,
        body: &[Statement],
    ) -> Result<Option<Flow>, TooLong> {
        Ok(match self.run(frame, f, body)? {
            Flow::On | Flow::Continue => None,
            Flow::Break => Some(Flow::On),
            out @ Flow::Return(_) => Some(out),
        })
    }
}

/// What the program prints, unless it takes too long.
fn printed(program: &Program) -> Option<Vec<i64>> {
    let objects = program
        .globals
        .iter()
        .map(|object| vec![0; cells(object).len()]);
    let mut machine = Machine {
        program,
        objects: objects.collect(),
        printed: Vec::new(),
        steps: 0,
    };
    let v = machine
        .call(&Frame::new(), program.functions.len() - 1, &[])
        .ok()?;
    machine.printed.push(ULong.cut(v));
    for n in 0..program.globals.len() {
        let cells = machine.objects[n].iter().map(|&v| ULong.cut(v));
        machine.printed.extend(cells);
    }
    Some(machine.printed)
}

/// About the bytes of the stack that mcc takes where the nesting is deepest: 24
/// for an expression in parentheses or an index, and 6 for a block.
fn nested(source: &str) -> usize {
    let deepest = source.lines().map(|line| {
        let (mut deep, mut most) = (0_usize, 0);
        for c in line.chars() {
            match c {
                '(' | '[' => deep += 1,
                ')' | ']' => deep -= 1,
                _ => {}
            }
            most = most.max(deep);
        }
        most * 24 + (line.len() - line.trim_start().len()) / 2 * 6
    });
    deepest.max().unwrap_or(0)
}

fn check(seed: u64) -> Vec<String> {
    let tries = (0..).map(|n| make(seed.wrapping_mul(1000) + n));
    let found = tries.filter_map(|program| {
        let source = source(&program);
        (nested(&source) <= DEEPEST).then_some(())?;
        Some((printed(&program)?, source))
    });
    let (wants, source) = { found }.next().unwrap();
    let options = OPTIONS[(seed % OPTIONS.len() as u64) as usize];
    let mut workshop = Workshop::with_risky_source(&source, CYCLES).build(options);
    let out = workshop.enter("./prog");
    let got: Vec<_> = out.lines().skip(1).collect();
    let wants: Vec<_> = wants.iter().map(i64::to_string).collect();
    if got.len() == wants.len() + 1 && got[..wants.len()] == wants {
        return Vec::new();
    }
    let at = got.iter().zip(&wants).position(|(got, want)| got != want);
    vec![format!(
        "seed {seed} {options}: line {at:?} of {} differs: {:?}, not {:?}\n{source}",
        wants.len(),
        at.map(|at| got[at]),
        at.map(|at| &wants[at]),
    )]
}

#[test]
fn random_programs_print_what_they_should() {
    let first = seed().wrapping_mul(1000);
    check_all(first..first + PROGRAMS, check);
}
