//! JSON, as much as the messages of an editor need.

use std::fmt::{self, Display, Formatter, Write};

/// How deep lists and objects may be in one another.
const DEPTH: usize = 64;

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    /// The names are in their order.
    Object(Vec<(String, Json)>),
}

impl From<bool> for Json {
    fn from(value: bool) -> Self {
        Json::Bool(value)
    }
}

impl From<usize> for Json {
    fn from(value: usize) -> Self {
        Json::Number(value as f64)
    }
}

impl From<&str> for Json {
    fn from(value: &str) -> Self {
        Json::Text(value.into())
    }
}

impl From<String> for Json {
    fn from(value: String) -> Self {
        Json::Text(value)
    }
}

impl From<Vec<Json>> for Json {
    fn from(value: Vec<Json>) -> Self {
        Json::List(value)
    }
}

/// An object with these members.
pub fn object<const N: usize>(members: [(&str, Json); N]) -> Json {
    Json::Object(members.map(|(name, value)| (name.to_owned(), value)).into())
}

impl Json {
    /// The member of an object. What is not there is null.
    pub fn get(&self, name: &str) -> &Json {
        let Json::Object(members) = self else {
            return &Json::Null;
        };
        let found = members.iter().find(|(own, _)| own == name);
        found.map_or(&Json::Null, |(_, value)| value)
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Json::Text(text) => Some(text),
            _ => None,
        }
    }

    /// A whole number that is not negative.
    pub fn number(&self) -> Option<usize> {
        self.integer().and_then(|n| n.try_into().ok())
    }

    pub fn integer(&self) -> Option<i64> {
        match self {
            // Beyond this not every whole number has its own value.
            Json::Number(n) if n.fract() == 0.0 && n.abs() < 9e15 => Some(*n as i64),
            _ => None,
        }
    }

    pub fn list(&self) -> &[Json] {
        match self {
            Json::List(all) => all,
            _ => &[],
        }
    }

    pub fn is_true(&self) -> bool {
        *self == Json::Bool(true)
    }

    pub fn parse(text: &[u8]) -> Result<Json, String> {
        let text = std::str::from_utf8(text).map_err(|_| "JSON that is not UTF-8")?;
        let mut parser = Parser { text, at: 0 };
        let value = parser.value(0)?;
        parser.space();
        if parser.at < text.len() {
            return Err(parser.wrong());
        }
        Ok(value)
    }
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
}

impl Parser<'_> {
    fn wrong(&self) -> String {
        match self.text[self.at..].chars().next() {
            Some(c) => format!("JSON has {c:?} at {}", self.at),
            None => "JSON ends too early".into(),
        }
    }

    fn space(&mut self) {
        let rest = &self.text[self.at..];
        self.at += rest.len() - rest.trim_start_matches([' ', '\t', '\n', '\r']).len();
    }

    /// Takes this text if it comes next, after spaces.
    fn take(&mut self, what: &str) -> bool {
        self.space();
        let found = self.text[self.at..].starts_with(what);
        if found {
            self.at += what.len();
        }
        found
    }

    fn expect(&mut self, what: &str) -> Result<(), String> {
        if self.take(what) {
            Ok(())
        } else {
            Err(self.wrong())
        }
    }

    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > DEPTH {
            return Err(format!("JSON is nested deeper than {DEPTH}"));
        }
        if self.take("null") {
            return Ok(Json::Null);
        }
        if self.take("true") {
            return Ok(Json::Bool(true));
        }
        if self.take("false") {
            return Ok(Json::Bool(false));
        }
        if self.take("\"") {
            return self.string().map(Json::Text);
        }
        if self.take("[") {
            let mut all = Vec::new();
            if self.take("]") {
                return Ok(Json::List(all));
            }
            loop {
                all.push(self.value(depth + 1)?);
                if !self.take(",") {
                    self.expect("]")?;
                    return Ok(Json::List(all));
                }
            }
        }
        if self.take("{") {
            let mut members = Vec::new();
            if self.take("}") {
                return Ok(Json::Object(members));
            }
            loop {
                self.expect("\"")?;
                let name = self.string()?;
                self.expect(":")?;
                members.push((name, self.value(depth + 1)?));
                if !self.take(",") {
                    self.expect("}")?;
                    return Ok(Json::Object(members));
                }
            }
        }
        self.number()
    }

    fn number(&mut self) -> Result<Json, String> {
        let rest = &self.text[self.at..];
        let part = |c: char| c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E');
        let number = &rest[..rest.find(|c| !part(c)).unwrap_or(rest.len())];
        let digits = number.strip_prefix('-').unwrap_or(number);
        let whole = digits
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(digits.len());
        // Rust reads some that JSON does not have, such as 01, .5 and 5.
        let leads = whole == 1 || whole > 1 && !digits.starts_with('0');
        let point = digits[whole..].strip_prefix('.');
        let fraction = point.is_none_or(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
        match number.parse::<f64>() {
            Ok(n) if leads && fraction && n.is_finite() => {
                self.at += number.len();
                Ok(Json::Number(n))
            }
            _ => Err(self.wrong()),
        }
    }

    /// Reads a string behind its first quote.
    fn string(&mut self) -> Result<String, String> {
        let mut out = String::new();
        loop {
            let c = self.text[self.at..]
                .chars()
                .next()
                .ok_or_else(|| self.wrong())?;
            if c < ' ' {
                return Err(self.wrong());
            }
            self.at += c.len_utf8();
            match c {
                '"' => return Ok(out),
                '\\' => out.push(self.escape()?),
                c => out.push(c),
            }
        }
    }

    fn escape(&mut self) -> Result<char, String> {
        let c = self.text[self.at..]
            .chars()
            .next()
            .ok_or_else(|| self.wrong())?;
        let plain = match c {
            '"' | '\\' | '/' => c,
            'b' => '\u{8}',
            'f' => '\u{c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => {
                self.at += 1;
                return self.unit();
            }
            _ => return Err(self.wrong()),
        };
        self.at += 1;
        Ok(plain)
    }

    fn hex(&mut self) -> Result<u32, String> {
        let digits = self.text.get(self.at..self.at + 4);
        let digits = digits.filter(|text| text.bytes().all(|b| b.is_ascii_hexdigit()));
        let digits = digits.ok_or_else(|| self.wrong())?;
        self.at += 4;
        u32::from_str_radix(digits, 16).map_err(|err| err.to_string())
    }

    /// A character by its number, or by two that belong together. One without
    /// its other half is replaced.
    fn unit(&mut self) -> Result<char, String> {
        let first = self.hex()?;
        if (0xd800..0xdc00).contains(&first) && self.text[self.at..].starts_with("\\u") {
            let back = self.at;
            self.at += 2;
            let second = self.hex()?;
            if (0xdc00..0xe000).contains(&second) {
                let both = 0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00);
                return Ok(char::from_u32(both).unwrap_or(char::REPLACEMENT_CHARACTER));
            }
            self.at = back;
        }
        Ok(char::from_u32(first).unwrap_or(char::REPLACEMENT_CHARACTER))
    }
}

fn quote(text: &str, f: &mut Formatter) -> fmt::Result {
    f.write_char('"')?;
    for c in text.chars() {
        match c {
            '"' | '\\' => write!(f, "\\{c}")?,
            c if c < ' ' => write!(f, "\\u{:04x}", u32::from(c))?,
            c => f.write_char(c)?,
        }
    }
    f.write_char('"')
}

impl Display for Json {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Json::Null => f.write_str("null"),
            Json::Bool(value) => write!(f, "{value}"),
            Json::Number(n) => write!(f, "{n}"),
            Json::Text(text) => quote(text, f),
            Json::List(all) => {
                f.write_char('[')?;
                for (n, value) in all.iter().enumerate() {
                    write!(f, "{}{value}", if n > 0 { "," } else { "" })?;
                }
                f.write_char(']')
            }
            Json::Object(members) => {
                f.write_char('{')?;
                for (n, (name, value)) in members.iter().enumerate() {
                    f.write_str(if n > 0 { "," } else { "" })?;
                    quote(name, f)?;
                    write!(f, ":{value}")?;
                }
                f.write_char('}')
            }
        }
    }
}
