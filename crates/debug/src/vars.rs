//! The variables and types of a C program, from the notes of `mcc -g` (ADR
//! 0191), which stand in the order of the source.

use std::collections::HashMap;

use crate::{REGISTERS, ZERO_PAGE};

/// A type as the notes write it, read from the left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Type {
    /// Its letter.
    Int(char),
    Void,
    Pointer(Box<Type>),
    Array(usize, Box<Type>),
    Function(Box<Type>),
    /// A struct or union, by its number.
    Group(u8),
}

impl Type {
    fn read(text: &str) -> Option<Type> {
        let first = text.chars().next()?;
        let rest = &text[first.len_utf8()..];
        let inner = |text| Type::read(text).map(Box::new);
        Some(match first {
            '*' => Type::Pointer(inner(rest)?),
            'f' => Type::Function(inner(rest)?),
            '[' => {
                let (n, rest) = rest.split_once(']')?;
                Type::Array(n.parse().ok()?, inner(rest)?)
            }
            '{' => Type::Group(rest.strip_suffix('}')?.parse().ok()?),
            'v' => Type::Void,
            letter => Type::Int(letter),
        })
    }

    /// The name of an integer type.
    pub fn int_name(letter: char) -> &'static str {
        match letter {
            'c' => "char",
            'a' => "signed char",
            'u' => "unsigned",
            'l' => "long",
            'm' => "unsigned long",
            _ => "int",
        }
    }
}

/// Where a variable is.
#[derive(Clone, Debug)]
pub(crate) enum Place {
    /// So many bytes above the frame pointer.
    Local(u16),
    /// So many below it.
    Large(u16),
    /// So many above the small locals.
    Parameter(u16),
    /// At a label.
    Fixed(u16),
    /// The register variable with this number.
    Register(usize),
    /// The same, for a parameter.
    RegisterParameter(usize),
}

#[derive(Clone, Debug)]
pub(crate) struct Variable {
    pub name: String,
    pub kind: Type,
    pub place: Place,
}

/// A struct or union. It has no bytes until it is defined.
pub(crate) struct Group {
    number: u8,
    pub tag: String,
    pub bytes: u16,
    pub members: Vec<(String, Type, u16)>,
}

enum Note {
    Variable(usize, Variable),
    /// Slots from here on are no longer named.
    End(usize),
    Group(Group),
    /// A member, which its struct has too.
    Member,
}

#[derive(Default)]
pub(crate) struct Variables {
    notes: Vec<Note>,
    pub globals: Vec<Variable>,
}

/// The name of the global of a static local with this number.
fn hidden(g: u16) -> String {
    let letter = |n: u16| char::from(b'A' + n as u8);
    format!("GV_0{}{}", letter(g >> 4), letter(g & 15))
}

/// The number of the register variable at an address.
fn register(at: u16) -> Option<usize> {
    let n = usize::from(at.checked_sub(ZERO_PAGE)?) / 2;
    (n < REGISTERS).then_some(n)
}

impl Variables {
    pub fn new(notes: &[String], values: &HashMap<String, i64>) -> Self {
        let mut all = Variables::default();
        // The struct that has the members that come.
        let mut open = 0;
        for text in notes {
            let note = all.read(text, values, open).unwrap_or(Note::Member);
            if matches!(note, Note::Group(_)) {
                open = all.notes.len();
            }
            all.notes.push(note);
        }
        all
    }

    /// Reads one note. There is none for what a debugger cannot use.
    fn read(&mut self, text: &str, values: &HashMap<String, i64>, open: usize) -> Option<Note> {
        let fields: Vec<_> = text.split(' ').collect();
        let slot = fields.get(1)?.parse().ok()?;
        if fields[0] == "e" {
            return Some(Note::End(slot));
        }
        let name = (*fields.get(2)?).to_owned();
        let last = fields.last()?.parse().ok()?;
        if fields[0] == "s" {
            return Some(Note::Group(Group {
                number: slot as u8,
                tag: name,
                bytes: last,
                members: Vec::new(),
            }));
        }
        let kind = Type::read(fields.get(3)?)?;
        if fields[0] == "m" {
            if let Some(Note::Group(group)) = self.notes.get_mut(open) {
                group.members.push((name, kind, last));
            }
            return Some(Note::Member);
        }
        let label = |label: &str| values.get(label).and_then(|&at| u16::try_from(at).ok());
        let own = format!("GV_{name}");
        let place = match fields[0] {
            "l" => Place::Local(last),
            "b" => Place::Large(last),
            "p" => Place::Parameter(last),
            // An extern in a block has the name of its global.
            "v" => Place::Fixed(label(&hidden(last)).or_else(|| label(&own))?),
            "g" => Place::Fixed(label(&own)?),
            "r" => Place::Register(register(last)?),
            "q" => Place::RegisterParameter(register(last)?),
            _ => return None,
        };
        let variable = Variable { name, kind, place };
        if fields[0] == "g" {
            self.globals.push(variable);
            return None;
        }
        Some(Note::Variable(slot, variable))
    }

    /// The variables that can be named behind the first `at` notes, the inner
    /// ones last.
    pub fn at(&self, at: usize) -> Vec<&Variable> {
        let mut seen: Vec<(usize, &Variable)> = Vec::new();
        for note in &self.notes[..at.min(self.notes.len())] {
            match note {
                Note::End(slot) => seen.retain(|(own, _)| own < slot),
                Note::Variable(slot, variable) => {
                    seen.retain(|(own, _)| own < slot);
                    seen.push((*slot, variable));
                }
                _ => {}
            }
        }
        seen.into_iter().map(|(_, variable)| variable).collect()
    }

    /// The struct that a number stands for behind the first `at` notes. The
    /// number may have been another's before.
    pub fn group(&self, number: u8, at: usize) -> Option<&Group> {
        let at = at.min(self.notes.len());
        let of = |note: &'_ Note| matches!(note, Note::Group(group) if group.number == number);
        let n = self.notes[..at].iter().rposition(of)?;
        // It may be defined later.
        let mut found = self.notes[n..].iter().filter(|note| of(note));
        let Some(Note::Group(first)) = found.next() else {
            return None;
        };
        if first.bytes != 0 {
            return Some(first);
        }
        match found.next() {
            Some(Note::Group(next)) if next.tag == first.tag && next.bytes != 0 => Some(next),
            _ => Some(first),
        }
    }

    pub fn count(&self) -> usize {
        self.notes.len()
    }
}
