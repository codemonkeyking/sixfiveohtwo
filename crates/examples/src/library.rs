//! The library of mini-C as the tools read it (ADR 0164). examples/src/lib has
//! the sources with their comments. In lib/mcc the comments are gone, and each
//! routine is behind a `.need` line, so that a program gets only what it uses.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use crate::repository;

/// Every program needs all of the first three.
const WHOLE: [&str; 3] = ["start", "ovfile", "ovnone"];
const PARTS: [&str; 11] = [
    "irq", "tune", "text", "pics", "shape", "stdio", "string", "stdlib", "sixsys", "six", "crt",
];

/// The longest line that asm takes.
const LINE: usize = 190;

/// Lines that run into each other or branch to each other.
#[derive(Default)]
struct Group {
    lines: Vec<String>,
    labels: Vec<String>,
}

/// A line without its comment, unless the `;` is in quotes.
fn code(line: &str) -> &str {
    let quotes = |at: usize| line[..at].matches('"').count();
    let end = line.match_indices(';').map(|(at, _)| at);
    let end = end.into_iter().find(|&at| quotes(at) % 2 == 0);
    line[..end.unwrap_or(line.len())].trim()
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split(|c| !is_word(c)).filter(|word| !word.is_empty())
}

fn label(line: &str) -> Option<&str> {
    line.strip_suffix(':')
        .filter(|name| name.chars().all(is_word))
}

fn is_constant(line: &str) -> bool {
    let name = line.trim_start_matches(is_word).trim_start();
    name.starts_with('=') && line.starts_with(is_word)
}

fn is_data(line: &str) -> bool {
    line.starts_with(".byte") || line.starts_with(".text")
}

/// Whether what follows a line is reached only by its label. The data behind a
/// call belongs to the call, and only KBGO and KBGOC do not come back.
fn ends(lines: &[String]) -> bool {
    let Some(last) = lines.last() else {
        return false;
    };
    if is_data(last) {
        let before = lines.iter().rev().find(|line| !is_data(line));
        return before.is_none_or(|line| !line.starts_with("JSR") || line.starts_with("JSR KBGO"));
    }
    ["RTS", "JMP", "RTI"].iter().any(|op| last.starts_with(op))
}

/// The lines before the first routine, and the routines.
fn split(source: &str) -> (Vec<String>, Vec<Group>) {
    let mut head = Vec::new();
    let mut groups: Vec<Group> = Vec::new();
    for line in source.lines().map(code).filter(|line| !line.is_empty()) {
        if is_constant(line) || line.starts_with(".include") {
            head.push(line.split_whitespace().collect::<Vec<_>>().join(" "));
            continue;
        }
        let name = label(line);
        if groups.is_empty() || name.is_some() && ends(&groups[groups.len() - 1].lines) {
            groups.push(Group::default());
        }
        let group = groups.last_mut().unwrap();
        group.labels.extend(name.map(str::to_owned));
        group.lines.push(line.to_owned());
    }
    (head, groups)
}

/// Puts the groups together that branch to each other or use each other in a
/// circle, and those that are used behind those that use them.
fn sort(groups: Vec<Group>) -> Vec<Group> {
    let owner: BTreeMap<String, usize> = groups
        .iter()
        .enumerate()
        .flat_map(|(n, group)| group.labels.iter().map(move |name| (name.clone(), n)))
        .collect();
    let count = groups.len();
    let mut reach = vec![BTreeSet::new(); count];
    for (n, group) in groups.iter().enumerate() {
        for line in &group.lines {
            let branch = line.starts_with('B') && !line.starts_with("BIT");
            for &to in words(line).filter_map(|word| owner.get(word)) {
                reach[n].insert(to);
                if branch {
                    reach[to].insert(n);
                }
            }
        }
    }
    let direct = reach.clone();
    // Everything that a group leads to.
    loop {
        let before: usize = reach.iter().map(BTreeSet::len).sum();
        for n in 0..count {
            let far: BTreeSet<usize> = reach[n].iter().flat_map(|&m| reach[m].clone()).collect();
            reach[n].extend(far);
        }
        if reach.iter().map(BTreeSet::len).sum::<usize>() == before {
            break;
        }
    }
    // The first group of each circle stands for it.
    let first = |n: usize| {
        let with = |&m: &usize| m == n || reach[n].contains(&m) && reach[m].contains(&n);
        (0..count).find(with).unwrap()
    };
    let home: Vec<usize> = (0..count).map(first).collect();
    let mut left: BTreeSet<usize> = home.iter().copied().collect();
    let mut order = Vec::new();
    while !left.is_empty() {
        let used = |n: &usize| {
            (0..count).any(|m| {
                home[m] != *n
                    && left.contains(&home[m])
                    && direct[m].iter().any(|&to| home[to] == *n)
            })
        };
        let next = *left.iter().find(|n| !used(n)).unwrap();
        left.remove(&next);
        order.push(next);
    }
    let mut parts: Vec<Option<Group>> = groups.into_iter().map(Some).collect();
    let mut join = |to: usize| {
        let mut all = Group::default();
        for n in (0..count).filter(|&n| home[n] == to) {
            let part = parts[n].take().unwrap();
            all.lines.extend(part.lines);
            all.labels.extend(part.labels);
        }
        all
    };
    order.into_iter().map(&mut join).collect()
}

/// The labels that something else may use: not `NAME1` beside `NAME`, unless
/// another group does use it.
fn names(group: &Group, all: &[Group]) -> String {
    let outside = |name: &str| {
        let others = all.iter().filter(|other| other.labels != group.labels);
        let mut lines = others.flat_map(|other| &other.lines);
        lines.any(|line| words(line).any(|word| word == name))
    };
    let inner = |name: &&String| {
        let base = name.trim_end_matches(|c: char| c.is_ascii_digit());
        base != name.as_str() && group.labels.iter().any(|other| other == base) && !outside(name)
    };
    let names: Vec<_> = group.labels.iter().filter(|name| !inner(name)).collect();
    names.into_iter().map(|name| format!(" {name}")).collect()
}

/// A line of code starts with a space, so that asm finds the next `.need` fast.
fn put(out: &mut String, line: &str) {
    if line.starts_with('.') {
        out.push(' ');
    }
    *out += line;
    out.push('\n');
}

fn pack(source: &str) -> String {
    let (head, groups) = split(source);
    let mut out = head.join("\n") + if head.is_empty() { "" } else { "\n" };
    let groups = sort(groups);
    for group in &groups {
        let need = format!(".need{}", names(group, &groups));
        assert!(need.len() <= LINE, "too many names: {need}");
        out += &need;
        out.push('\n');
        for line in &group.lines {
            put(&mut out, line);
        }
    }
    out + ".endneed\n"
}

fn strip(source: &str) -> String {
    let lines = source.lines().map(code).filter(|line| !line.is_empty());
    lines.map(|line| format!("{line}\n")).collect()
}

/// The files of lib/mcc that are made from examples/src/lib, by name.
pub fn library() -> BTreeMap<String, String> {
    let source = |name: &str| {
        let path = repository().join(format!("examples/src/lib/{name}.asm"));
        fs::read_to_string(path).unwrap()
    };
    let whole = WHOLE.map(|name| (format!("{name}.asm"), strip(&source(name))));
    let parts = PARTS.map(|name| (format!("{name}.asm"), pack(&source(name))));
    // <sixpage.h> declares a part of <six.h>, and .need leaves out the rest.
    let page = ("sixpage.asm".to_string(), pack(&source("six")));
    whole.into_iter().chain(parts).chain([page]).collect()
}
