//! The values of variables, and the expressions that name them (ADR 0191).

use six_cpu::Core;

use crate::program::word;
use crate::vars::{Place, Type, Variable};
use crate::{Call, Debug};

/// How many elements of an array are shown.
const ELEMENTS: usize = 64;
/// How many characters of a string are.
const CHARACTERS: usize = 64;
/// How long a value may be for `print`: it has to fit into a page with its name.
const LONG: usize = 200;
/// How long one may be in a list of calls.
const SHORT: usize = 24;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Data {
    /// It is in memory.
    At(u16),
    /// It is the address itself, as `&` gives it.
    Address(u16),
}

/// A value of the program, with its type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    kind: Type,
    data: Data,
    /// The place in the source at which numbers of structs count, in notes.
    scope: usize,
}

impl Value {
    /// Where it is, if it is in memory.
    pub fn address(&self) -> Option<u16> {
        match self.data {
            Data::At(at) => Some(at),
            Data::Address(_) => None,
        }
    }

    fn part(&self, kind: &Type, at: u16) -> Value {
        Value {
            kind: kind.clone(),
            data: Data::At(at),
            scope: self.scope,
        }
    }

    /// The two bytes of a pointer.
    fn pointer(&self, core: &Core) -> u16 {
        match self.data {
            Data::At(at) => word(core, at),
            Data::Address(at) => at,
        }
    }

    fn number(&self, core: &Core) -> Option<i64> {
        let (Type::Int(letter), Data::At(at)) = (&self.kind, &self.data) else {
            return None;
        };
        let low = word(core, *at);
        let long = u32::from(low) | u32::from(word(core, at.wrapping_add(2))) << 16;
        Some(match letter {
            'c' => (low as u8).into(),
            'a' => (low as i8).into(),
            'u' => low.into(),
            'l' => (long as i32).into(),
            'm' => long.into(),
            _ => (low as i16).into(),
        })
    }
}

/// The text of a string in memory, in quotes.
fn quoted(core: &Core, at: u16, most: usize) -> String {
    let mut out = String::from("\"");
    for n in 0..most.min(CHARACTERS) {
        match core.memory[usize::from(at.wrapping_add(n as u16))] {
            0 => return out + "\"",
            b'\n' => out += "\\n",
            b @ (b'"' | b'\\') => out.extend(['\\', b.into()]),
            b @ b' '..=b'~' => out.push(b.into()),
            b => out += &format!("\\x{b:02X}"),
        }
    }
    out + if most > CHARACTERS { "\"..." } else { "\"" }
}

/// What is left to read of an expression.
struct Reader<'a> {
    all: &'a str,
    at: usize,
}

impl<'a> Reader<'a> {
    fn rest(&mut self) -> &'a str {
        let rest = self.all[self.at..].trim_start();
        self.at = self.all.len() - rest.len();
        rest
    }

    fn take(&mut self, what: &str) -> bool {
        let found = self.rest().starts_with(what);
        if found {
            self.at += what.len();
        }
        found
    }

    fn word(&mut self) -> &'a str {
        let rest = self.rest();
        let end = rest.find(|c: char| !c.is_ascii_alphanumeric() && c != '_');
        let word = &rest[..end.unwrap_or(rest.len())];
        self.at += word.len();
        word
    }

    fn close(&mut self, what: &str) -> Result<(), String> {
        if self.take(what) {
            return Ok(());
        }
        let rest = match self.rest() {
            "" => "the end",
            rest => rest,
        };
        Err(format!("cannot read {rest}, a {what} is missing"))
    }

    /// The text from a place to here.
    fn since(&self, start: usize) -> &'a str {
        self.all[start..self.at].trim()
    }
}

impl Debug {
    /// The value of an expression at a call: a name with `*`, `&`, `[n]`, `.`
    /// and `->`.
    pub fn print(&self, core: &Core, call: usize, text: &str) -> Result<String, String> {
        let value = self.evaluate(core, call, text)?;
        Ok(self.text(core, &value, LONG))
    }

    pub fn evaluate(&self, core: &Core, call: usize, text: &str) -> Result<Value, String> {
        let calls = self.calls(core);
        let mut reader = Reader { all: text, at: 0 };
        let value = self.prefix(core, calls.get(call), &mut reader)?;
        match reader.rest() {
            "" => Ok(value),
            rest => Err(format!("cannot read {rest}")),
        }
    }

    fn prefix(&self, core: &Core, call: Option<&Call>, r: &mut Reader) -> Result<Value, String> {
        r.rest();
        let start = r.at;
        if r.take("*") {
            let inner = r.at;
            let value = self.prefix(core, call, r)?;
            return self.follow_pointer(core, &value, r.since(inner));
        }
        if r.take("&") {
            let inner = r.at;
            let value = self.prefix(core, call, r)?;
            let at = value.address();
            let at = at.ok_or_else(|| format!("{} has no address", r.since(inner)))?;
            return Ok(Value {
                kind: Type::Pointer(Box::new(value.kind)),
                data: Data::Address(at),
                scope: value.scope,
            });
        }
        let mut value = if r.take("(") {
            let value = self.prefix(core, call, r)?;
            r.close(")")?;
            value
        } else {
            let rest = r.rest();
            let name = r.word();
            match name.chars().next() {
                None if rest.is_empty() => return Err("a name is missing".into()),
                Some(c) if !c.is_ascii_digit() => self.variable(call, name)?,
                _ => return Err(format!("cannot read {rest}")),
            }
        };
        loop {
            let before = r.since(start);
            if r.take("[") {
                let n = self.index(core, call, r)?;
                r.close("]")?;
                value = self.element(core, &value, n, before)?;
            } else if r.take("->") {
                let target = self.follow_pointer(core, &value, before)?;
                value = self.member(&target, r.word(), before)?;
            } else if r.take(".") {
                value = self.member(&value, r.word(), before)?;
            } else {
                return Ok(value);
            }
        }
    }

    fn index(&self, core: &Core, call: Option<&Call>, r: &mut Reader) -> Result<i64, String> {
        let rest = r.rest();
        if rest.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
            let sign = if r.take("-") { -1 } else { 1 };
            let word = r.word();
            let n: Result<i64, _> = word.parse();
            return n
                .map(|n| n * sign)
                .map_err(|_| format!("cannot read {rest}"));
        }
        let start = r.at;
        let value = self.prefix(core, call, r)?;
        let n = value.number(core);
        n.ok_or_else(|| format!("{} is no number", r.since(start)))
    }

    fn variable(&self, call: Option<&Call>, name: &str) -> Result<Value, String> {
        let own = self.locals(call);
        let own = own.into_iter().rev().find(|(own, _)| own == name);
        let found = own.or_else(|| self.globals().into_iter().find(|(own, _)| own == name));
        let value = found.map(|(_, value)| value);
        value.ok_or_else(|| format!("no variable {name} here"))
    }

    /// What a pointer, or the start of an array, is at.
    fn follow_pointer(&self, core: &Core, value: &Value, name: &str) -> Result<Value, String> {
        let (kind, at) = match (&value.kind, &value.data) {
            (Type::Pointer(kind), _) => (kind, value.pointer(core)),
            (Type::Array(_, kind), Data::At(at)) => (kind, *at),
            _ => return Err(format!("{name} is no pointer")),
        };
        if at == 0 {
            return Err(format!("{name} is a null pointer"));
        }
        if **kind == Type::Void {
            return Err(format!("{name} points to void"));
        }
        if self.size(kind, value.scope) == 0 {
            return Err(format!("{name} points to a type that is not defined"));
        }
        Ok(value.part(kind, at))
    }

    fn element(&self, core: &Core, value: &Value, n: i64, name: &str) -> Result<Value, String> {
        if !matches!(value.kind, Type::Pointer(_) | Type::Array(..)) {
            return Err(format!("{name} is no array or pointer"));
        }
        let first = self.follow_pointer(core, value, name)?;
        let size = i64::from(self.size(&first.kind, value.scope));
        let at = first.address().unwrap_or_default();
        // An address wraps as it does in the program.
        let at = i64::from(at).wrapping_add(n.wrapping_mul(size)) as u16;
        Ok(value.part(&first.kind, at))
    }

    fn member(&self, value: &Value, member: &str, name: &str) -> Result<Value, String> {
        let (Type::Group(number), Data::At(at)) = (&value.kind, &value.data) else {
            return Err(format!("{name} is no struct or union"));
        };
        let group = self.program.variables.group(*number, value.scope);
        let mut members = group.iter().flat_map(|group| &group.members);
        let found = members.find(|(own, ..)| own == member);
        let (_, kind, offset) = found.ok_or_else(|| format!("{name} has no member {member}"))?;
        Ok(value.part(kind, at.wrapping_add(*offset)))
    }

    fn size(&self, kind: &Type, scope: usize) -> u16 {
        match kind {
            Type::Int('c' | 'a') => 1,
            Type::Int('l' | 'm') => 4,
            Type::Int(_) | Type::Pointer(_) => 2,
            // A pointer to a function has nothing to show behind it.
            Type::Void | Type::Function(_) => 0,
            Type::Array(n, kind) => self.size(kind, scope).wrapping_mul(*n as u16),
            Type::Group(number) => {
                let group = self.program.variables.group(*number, scope);
                group.map_or(0, |group| group.bytes)
            }
        }
    }

    /// The variables that a call can name, the inner ones last.
    fn locals(&self, call: Option<&Call>) -> Vec<(String, Value)> {
        let Some(call) = call else {
            return Vec::new();
        };
        let scope = self.program.notes_at(call.spot);
        let variables = self.program.variables.at(scope);
        let value = |variable: &Variable| {
            let at = match variable.place {
                Place::Fixed(at) => at,
                Place::Local(n) => call.frame?.wrapping_add(n),
                Place::Large(n) => call.frame?.wrapping_sub(n),
                Place::Parameter(n) => {
                    let locals = self.program.frame_size(&call.name)?;
                    call.frame?.wrapping_add(locals).wrapping_add(n)
                }
                Place::Register(n) | Place::RegisterParameter(n) => call.registers[n],
            };
            let value = Value {
                kind: variable.kind.clone(),
                data: Data::At(at),
                scope,
            };
            Some((variable.name.clone(), value))
        };
        variables.into_iter().filter_map(value).collect()
    }

    /// The parameters and locals of a call. Of two with one name, the inner one.
    pub fn variables(&self, core: &Core, call: usize) -> Vec<(String, Value)> {
        let mut found: Vec<(String, Value)> = Vec::new();
        for (name, value) in self.locals(self.calls(core).get(call)) {
            found.retain(|(own, _)| *own != name);
            found.push((name, value));
        }
        found
    }

    pub fn globals(&self) -> Vec<(String, Value)> {
        let variables = &self.program.variables;
        let globals = variables.globals.iter().map(|variable| {
            let at = match variable.place {
                Place::Fixed(at) => at,
                _ => 0,
            };
            let value = Value {
                kind: variable.kind.clone(),
                data: Data::At(at),
                scope: variables.count(),
            };
            (variable.name.clone(), value)
        });
        globals.collect()
    }

    /// The members or elements of a value, or what a pointer to a struct is at.
    pub fn parts(&self, core: &Core, value: &Value) -> Vec<(String, Value)> {
        match (&value.kind, &value.data) {
            (Type::Pointer(kind), _) if matches!(**kind, Type::Group(_)) => {
                let target = self.follow_pointer(core, value, "");
                target.map_or(Vec::new(), |target| self.parts(core, &target))
            }
            (Type::Array(n, kind), Data::At(at)) => {
                let size = self.size(kind, value.scope);
                let part = |n: usize| {
                    let at = at.wrapping_add(size.wrapping_mul(n as u16));
                    (format!("[{n}]"), value.part(kind, at))
                };
                (0..*n).map(part).collect()
            }
            (Type::Group(number), Data::At(at)) => {
                let group = self.program.variables.group(*number, value.scope);
                let members = group.iter().flat_map(|group| &group.members);
                let part = |(name, kind, offset): &(String, Type, u16)| {
                    (name.clone(), value.part(kind, at.wrapping_add(*offset)))
                };
                members.map(part).collect()
            }
            _ => Vec::new(),
        }
    }

    /// A value as text of about `most` characters at most.
    pub fn text(&self, core: &Core, value: &Value, most: usize) -> String {
        if let Some(n) = value.number(core) {
            let letter = matches!(value.kind, Type::Int('c' | 'a'));
            return match u8::try_from(n) {
                Ok(b @ b' '..=b'~') if letter => format!("{n} '{}'", char::from(b)),
                _ => n.to_string(),
            };
        }
        match &value.kind {
            Type::Pointer(kind) => {
                let at = value.pointer(core);
                let more = match **kind {
                    Type::Int('c') if at != 0 => {
                        // The last character may be cut, but not the address.
                        Some(quoted(core, at, CHARACTERS + 1)).filter(|text| text.len() <= most)
                    }
                    Type::Function(_) => self.program.function_at(at),
                    _ => None,
                };
                let more = more.map_or(String::new(), |more| format!(" {more}"));
                format!("${at:04X}{more}")
            }
            Type::Array(n, kind) if **kind == Type::Int('c') && self.is_text(core, value, *n) => {
                quoted(core, value.address().unwrap_or_default(), *n)
            }
            Type::Array(..) | Type::Group(_) => {
                let named = matches!(value.kind, Type::Group(_));
                let mut out = String::from("{");
                for (n, (name, part)) in self.parts(core, value).into_iter().enumerate() {
                    if n > 0 {
                        out += ", ";
                    }
                    let left = most.saturating_sub(out.len() + 8);
                    let name = if named {
                        format!("{name} = ")
                    } else {
                        String::new()
                    };
                    let text = self.text(core, &part, left);
                    if n == ELEMENTS || name.len() + text.len() > left {
                        out += "...";
                        break;
                    }
                    out += &name;
                    out += &text;
                }
                out + "}"
            }
            Type::Void | Type::Function(_) | Type::Int(_) => "?".into(),
        }
    }

    /// Reports whether an array of char holds a text: it has an end, and at
    /// least one character that can be read before it, and no others.
    fn is_text(&self, core: &Core, value: &Value, n: usize) -> bool {
        let at = value.address().unwrap_or_default();
        let bytes = (0..n).map(|n| core.memory[usize::from(at.wrapping_add(n as u16))]);
        let mut seen = 0;
        for b in bytes {
            match b {
                0 => return seen > 0,
                b' '..=b'~' | b'\n' => seen += 1,
                _ => return false,
            }
        }
        false
    }

    /// The type as C has it, but for the order of its parts.
    pub fn type_name(&self, value: &Value) -> String {
        self.name_of(&value.kind, value.scope)
    }

    fn name_of(&self, kind: &Type, scope: usize) -> String {
        match kind {
            Type::Int(letter) => Type::int_name(*letter).into(),
            Type::Void => "void".into(),
            Type::Pointer(kind) => self.name_of(kind, scope) + "*",
            Type::Function(kind) => self.name_of(kind, scope) + "()",
            Type::Array(n, inner) => {
                // The outer length comes first.
                let (mut lengths, mut inner) = (format!("[{n}]"), inner);
                while let Type::Array(n, next) = &**inner {
                    lengths += &format!("[{n}]");
                    inner = next;
                }
                self.name_of(inner, scope) + &lengths
            }
            Type::Group(number) => {
                let group = self.program.variables.group(*number, scope);
                let union = group.is_some_and(|group| {
                    group.members.len() > 1 && group.members.iter().all(|(.., at)| *at == 0)
                });
                let word = if union { "union" } else { "struct" };
                match group.map(|group| group.tag.as_str()) {
                    None | Some("") => word.into(),
                    Some(tag) => format!("{word} {tag}"),
                }
            }
        }
    }

    /// A call with its parameters: `add(a = 1, b = 4)`.
    pub fn describe_call(&self, core: &Core, n: usize) -> String {
        let calls = self.calls(core);
        let Some(call) = calls.get(n) else {
            return String::new();
        };
        let scope = self.program.notes_at(call.spot);
        let variables = self.program.variables.at(scope);
        let count = variables
            .iter()
            .filter(|v| matches!(v.place, Place::Parameter(_) | Place::RegisterParameter(_)))
            .count();
        let parameters = self.locals(Some(call)).into_iter().take(count);
        let parameters =
            parameters.map(|(name, value)| format!("{name} = {}", self.text(core, &value, SHORT)));
        let parameters: Vec<_> = parameters.collect();
        format!("{}({})", call.name, parameters.join(", "))
    }
}
