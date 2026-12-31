//! The host assembler (ADR 0135).

mod branches;
mod encode;
pub mod hostfile;
mod opcodes;
mod scan;
mod source;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};

use branches::Branches;
use encode::{Labels, byte, encode, name_in, name_used, parse_value, value};
use six_cpu::{Bus, Cpu, MEMORY_SIZE, RunOptions};
use source::{Line, Place, Reader};

/// Programs start here if they do not say where (ADR 0067).
const DEFAULT_ORIGIN: u16 = 0x0a00;

/// Overlay segments (ADR 0091). A program that is too big for main memory puts
/// some of its code after `.overlay n`: the lines are assembled as if they sat
/// at `OVERLAY_BASE`, the address of the window every segment runs from, but
/// their bytes come back as segment n instead of going to memory, and the OS
/// keeps them in aux memory until the program runs them.
pub const OVERLAY_BASE: u16 = 0x7800;
/// The size of the window and so of the longest segment.
pub const OVERLAY_SIZE: u16 = 0x4000;
/// Segments 0 to 31 (ADR 0130).
const OVERLAYS: u8 = 32;

/// Why a source was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// An error that quotes the source.
fn fail(what: &str, source: &[u8]) -> Error {
    Error(format!("{what}{}", String::from_utf8_lossy(source)))
}

/// The code of one overlay, as it sits at `OVERLAY_BASE`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    pub n: u8,
    pub bytes: Vec<u8>,
}

/// Where `.include` lines find their files.
#[derive(Clone, Copy, Default)]
pub struct Options<'a> {
    /// The directory relative paths resolve from. Without it they fail.
    pub dir: Option<&'a Path>,
    /// The host directory that paths starting with "/" resolve from (ADR
    /// 0086). Without it they are paths of the host.
    pub root: Option<&'a Path>,
    /// Gets the absolute host path of every included file; an include it
    /// rejects fails the assemble. The OS keeps includes inside the mounted
    /// root and the system include directory with it.
    pub allow: Option<&'a dyn Fn(&Path) -> bool>,
    /// Takes the instructions of the 65C02 too. The machine has none.
    pub cmos: bool,
}

/// Writes a source into memory. On an error memory is unchanged. The origin
/// that is returned is the first `* =` or `.org`, or $0A00 if there is none.
/// Relative `.include` lines fail: `assemble_file` resolves them.
pub fn assemble<B: Bus>(c: &mut Cpu<B>, source: &[u8]) -> Result<u16, Error> {
    assemble_with(c, source, &Options::default())
}

/// Reads and assembles a file, whose `.include` lines resolve from where it is.
pub fn assemble_file<B: Bus>(c: &mut Cpu<B>, path: &Path) -> Result<u16, Error> {
    let body = hostfile::read(path).map_err(Error)?;
    let file = hostfile::absolute(path)
        .map_err(|_| Error(format!("cannot include: {}", path.display())))?;
    let options = Options {
        dir: file.parent(),
        ..Options::default()
    };
    assemble_with(c, &body, &options)
}

/// Assembles a source that was read some other way than by its path.
pub fn assemble_with<B: Bus>(
    c: &mut Cpu<B>,
    source: &[u8],
    options: &Options,
) -> Result<u16, Error> {
    let program = build(source, options)?;
    if !program.segments.is_empty() {
        return Err(Error("overlay segments need the OS loader".into()));
    }
    program.install(c);
    Ok(program.origin)
}

/// Assembles a source that may hold overlay segments, and returns them with
/// the origin.
pub fn assemble_overlays<B: Bus>(
    c: &mut Cpu<B>,
    source: &[u8],
    options: &Options,
) -> Result<(u16, Vec<Segment>), Error> {
    let program = build(source, options)?;
    if !program.segments.is_empty() {
        let last = program.writes.last();
        let end = last.map_or(0, |(addr, bytes)| usize::from(*addr) + bytes.len());
        if end > usize::from(OVERLAY_BASE) {
            return Err(Error(format!(
                "the program passes the overlay window at ${OVERLAY_BASE:04X}"
            )));
        }
    }
    program.install(c);
    let segments = program.segments.into_iter();
    let segments = segments.map(|(n, bytes)| Segment { n, bytes }).collect();
    Ok((program.origin, segments))
}

/// A part of a program that is called: its name and where it starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Routine {
    pub name: String,
    pub addr: u16,
}

/// The routines of a program, by their address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Routines {
    pub origin: u16,
    /// Behind the last byte.
    pub end: usize,
    pub list: Vec<Routine>,
}

/// Assembles a source and finds the labels that it calls, or whose address it
/// takes, the one at its origin, and those that another routine jumps to. Those
/// of overlays are left out, since they share their addresses.
pub fn routines(source: &[u8], options: &Options) -> Result<Routines, Error> {
    let program = build(source, options)?;
    let last = program.writes.last();
    let first = program
        .labels
        .first()
        .filter(|(_, at)| *at == program.origin);
    let called = |label: &&(Vec<u8>, u16)| program.called.contains(&label.0);
    let labels = program.labels.iter();
    let mut found: BTreeMap<u16, &[u8]> = BTreeMap::new();
    for (name, addr) in labels.filter(called).chain(first) {
        found.insert(*addr, name);
    }
    let addrs: HashMap<&[u8], u16> = program.labels.iter().map(|(n, at)| (&n[..], *at)).collect();
    loop {
        let before = found.len();
        for (from, name) in &program.jumps {
            let Some((name, &to)) = addrs.get_key_value(&name[..]) else {
                continue;
            };
            // Another routine starts between the two.
            let (low, high) = ((*from).min(to), (*from).max(to));
            let crosses = found.range(low..=high).any(|(&at, _)| at > low);
            if crosses && !found.contains_key(&to) {
                found.insert(to, name);
            }
        }
        if found.len() == before {
            break;
        }
    }
    let routine = |(addr, name)| Routine {
        name: String::from_utf8_lossy(name).into_owned(),
        addr,
    };
    Ok(Routines {
        origin: program.origin,
        end: last.map_or(0, |(addr, bytes)| usize::from(*addr) + bytes.len()),
        list: found.into_iter().map(routine).collect(),
    })
}

/// What the names of a program stand for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    /// The labels in main memory, by their address.
    pub labels: Vec<(String, u16)>,
    /// The constants that can be an address outside the zero page, by name.
    pub constants: Vec<(String, u16)>,
    /// Behind the last byte.
    pub end: usize,
}

/// Assembles a source and gives its names. Those of overlays are left out, since
/// they share their addresses.
pub fn names(source: &[u8], options: &Options) -> Result<Names, Error> {
    let program = build(source, options)?;
    let text = |name: &[u8]| String::from_utf8_lossy(name).into_owned();
    let labels = program.labels.iter();
    let mut labels: Vec<_> = labels.map(|(name, at)| (text(name), *at)).collect();
    labels.sort_by_key(|&(_, at)| at);
    let constants = program.constants.iter();
    let mut constants: Vec<_> = constants.map(|(name, at)| (text(name), *at)).collect();
    constants.sort();
    let last = program.writes.last();
    Ok(Names {
        labels,
        constants,
        end: last.map_or(0, |(addr, bytes)| usize::from(*addr) + bytes.len()),
    })
}

/// An instruction of a program, and the line that it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    /// The overlay that it is in, or none for main memory.
    pub segment: Option<u8>,
    pub addr: u16,
    /// Of the listing's files.
    pub file: usize,
    /// From 1. A line can have several, as a macro or a line of C does.
    pub line: usize,
    /// It is a conditional branch.
    pub branch: bool,
    /// It is the first one behind a mark, or of a line of assembly.
    pub starts: bool,
    /// The line comes from a mark, so it is one of C.
    pub marked: bool,
    /// How many notes of the listing stand before it.
    pub notes: usize,
}

/// Where the instructions of a program come from (ADR 0190).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listing {
    pub files: Vec<PathBuf>,
    pub spots: Vec<Spot>,
    /// The labels in main memory.
    pub labels: HashMap<String, u16>,
    /// What all names stand for,
    pub values: HashMap<String, i64>,
    /// and the overlay of each label that is in one.
    pub segments: HashMap<String, u8>,
    /// What `mcc -g` says about variables and types (ADR 0191).
    pub notes: Vec<String>,
}

impl Listing {
    /// Forgets the instructions of the first file itself, which no mark is for.
    pub fn drop_unmarked(&mut self) {
        self.spots.retain(|spot| spot.file != 0);
    }
}

/// Assembles the source of a file and finds the line of each instruction. Those
/// of a macro belong to the line that has its name.
pub fn listing(source: &[u8], path: &Path, options: &Options) -> Result<Listing, Error> {
    let mut reader = Reader::default();
    reader.read(source, path.to_owned(), options.dir, options)?;
    let program = build_lines(reader.lines, options.cmos)?;
    let text = |(name, at): &(Vec<u8>, u16)| (String::from_utf8_lossy(name).into_owned(), *at);
    Ok(Listing {
        files: reader.files,
        spots: program.spots,
        labels: program.labels.iter().map(text).collect(),
        values: program.values,
        segments: program.far,
        notes: reader.notes,
    })
}

/// The section that lines belong to: main memory, or a segment, whose position
/// survives a visit to another section.
#[derive(Default)]
struct Sections {
    segment: Option<u8>,
    main_pc: u16,
    segment_pcs: BTreeMap<u8, u16>,
}

impl Sections {
    /// Handles a section line and returns the new pc, or `None` when the line
    /// is not one. An origin line leaves a segment for main memory.
    fn step(&mut self, line: &[u8], mut pc: u16) -> Result<Option<u16>, Error> {
        let Some(number) = overlay(line)? else {
            if self.segment.is_some() && origin(line).is_some() {
                self.segment_pcs
                    .extend(self.segment.take().map(|n| (n, pc)));
            }
            return Ok(None);
        };
        if let Some(n) = self.segment.take() {
            self.segment_pcs.insert(n, pc);
            pc = self.main_pc;
        }
        let Some(n) = number else {
            return Ok(Some(pc));
        };
        self.main_pc = pc;
        self.segment = Some(n);
        let next = self.segment_pcs.get(&n).copied();
        Ok(Some(next.unwrap_or(OVERLAY_BASE)))
    }
}

/// The number on an `.overlay` line, if it is one and has one.
fn overlay(line: &[u8]) -> Result<Option<Option<u8>>, Error> {
    let Some(rest) = scan::prefix(line, ".overlay") else {
        return Ok(None);
    };
    if rest.is_empty() {
        return Ok(Some(None));
    }
    let Some(digits) = scan::spaced(rest) else {
        return Ok(None);
    };
    if !digits.iter().all(u8::is_ascii_digit) {
        return Err(fail("invalid overlay: ", line));
    }
    let number = str::from_utf8(digits).ok().and_then(|n| n.parse().ok());
    let number = number.filter(|&n| n < OVERLAYS);
    let number = number.ok_or_else(|| fail("an overlay is 0 to 31: ", line))?;
    Ok(Some(Some(number)))
}

/// The expression of a `* =` or `.org` line.
fn origin(line: &[u8]) -> Option<&[u8]> {
    let star = || {
        let rest = scan::skip(line.strip_prefix(b"*")?);
        scan::some(rest.strip_prefix(b"=")?)
    };
    star().or_else(|| scan::spaced(scan::prefix(line, ".org")?))
}

/// The name and value of a `name = value` line.
fn constant(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let (name, rest) = scan::word(line)?;
    let text = scan::some(scan::skip(rest).strip_prefix(b"=")?)?;
    Some((name, text))
}

/// Leaves out what a program does not use (ADR 0164). The lines after `.need a b`
/// belong to the program only when an instruction, but for a branch, or a
/// `.byte` above has used one of these names, and none of them was defined. The
/// next `.need` or `.endneed` ends them.
#[derive(Default)]
struct Needs {
    wanted: HashSet<Vec<u8>>,
    /// What the first pass decided, line by line, which the second repeats.
    kept: Vec<bool>,
    next: usize,
    skips: bool,
}

impl Needs {
    /// Whether a line is one of the two, or left out.
    fn drops(&mut self, line: &[u8], labels: Option<&Labels>) -> Result<bool, Error> {
        if let Some(rest) = scan::prefix(line, ".endneed").and_then(scan::argument) {
            if !rest.is_empty() {
                return Err(fail("invalid .endneed: ", line));
            }
            self.skips = false;
            return Ok(true);
        }
        let Some(names) = scan::prefix(line, ".need").and_then(scan::argument) else {
            return Ok(self.skips);
        };
        if names.is_empty()
            || !names
                .iter()
                .all(|&b| scan::is_word(b) || b.is_ascii_whitespace())
        {
            return Err(fail("invalid .need: ", line));
        }
        if let Some(labels) = labels {
            let mut names = names.split(u8::is_ascii_whitespace);
            let kept = names.any(|name| self.wanted.contains(name) && !labels.has(name));
            self.kept.push(kept);
        }
        self.skips = !self.kept[self.next];
        self.next += 1;
        Ok(true)
    }

    /// Remembers the names that a line uses.
    fn note(&mut self, line: &[u8], labels: &Labels) {
        if let Some(list) = scan::prefix(line, ".byte").and_then(scan::spaced) {
            let names = source::split_args(list);
            let names = names.into_iter().filter_map(name_in);
            self.wanted.extend(names.map(<[u8]>::to_vec));
        } else if let Some((name, operand)) = instruction(line, labels.cmos)
            && let Some(used) = name_used(name, operand)
            && !labels.has(&used)
        {
            self.wanted.insert(used);
        }
    }
}

/// A line without the label before it.
fn behind_label(line: &[u8]) -> &[u8] {
    let label = scan::word(line).and_then(|(_, rest)| rest.strip_prefix(b":"));
    label.map_or(line, scan::trim)
}

/// The mnemonic and operand of a line, behind its label. Only the 65C02 has
/// mnemonics with a digit.
fn instruction(line: &[u8], cmos: bool) -> Option<(&[u8], &[u8])> {
    if cmos
        && let Some((name, rest)) = scan::word(behind_label(line))
        && opcodes::cmos::bit(&name.to_ascii_uppercase()).is_some()
    {
        return Some((name, scan::argument(rest)?));
    }
    let (name, rest) = behind_label(line).split_at_checked(3)?;
    let operand = scan::argument(rest)?;
    name.iter()
        .all(u8::is_ascii_alphabetic)
        .then_some((name, operand))
}

/// The address of a `GO` line, empty for the last origin.
fn go(line: &[u8]) -> Option<&[u8]> {
    match scan::prefix(line, "GO")? {
        [] => Some(b""),
        rest => scan::spaced(rest).map(scan::trim),
    }
}

/// What a line does. Without `resolve` only the length of the bytes counts.
enum Emit {
    Bytes(Vec<u8>),
    Origin(u16),
    /// Run from an address, or from the last origin.
    Go(Option<u16>),
}

fn emit(line: &[u8], labels: &Labels, pc: u16, resolve: bool) -> Result<Emit, Error> {
    if let Some(expr) = go(line) {
        if !resolve || expr.is_empty() {
            return Ok(Emit::Go(None));
        }
        return Ok(Emit::Go(Some(value(expr, labels)? as u16)));
    }
    if let Some(expr) = origin(line) {
        let addr = parse_value(expr, labels)?.ok_or_else(|| fail("invalid origin: ", line))?;
        return Ok(Emit::Origin(addr as u16));
    }
    if constant(line).is_some() {
        return Ok(Emit::Bytes(Vec::new()));
    }
    if let Some(list) = scan::prefix(line, ".byte").and_then(scan::spaced) {
        let parts = source::split_args(list);
        if !resolve {
            return Ok(Emit::Bytes(vec![0; parts.len()]));
        }
        let bytes = parts.iter().map(|part| byte(part, labels));
        return Ok(Emit::Bytes(bytes.collect::<Result<_, Error>>()?));
    }
    if let Some(text) = scan::prefix(line, ".text").and_then(scan::spaced) {
        let quoted = scan::trim(text)
            .strip_prefix(b"\"")
            .and_then(|rest| rest.strip_suffix(b"\""));
        let quoted = quoted.ok_or_else(|| fail("invalid text: ", text))?;
        return Ok(Emit::Bytes(quoted.to_vec()));
    }
    if behind_label(line).is_empty() {
        return Ok(Emit::Bytes(Vec::new()));
    }
    let (name, operand) = instruction(line, labels.cmos)
        .ok_or_else(|| fail("unknown mnemonic: ", behind_label(line)))?;
    encode(name, operand, labels, pc, resolve).map(Emit::Bytes)
}

/// An assembled program that is not in memory yet.
struct Program {
    origin: u16,
    writes: Vec<(u16, Vec<u8>)>,
    segments: BTreeMap<u8, Vec<u8>>,
    go: Option<u16>,
    /// The labels in main memory, in order.
    labels: Vec<(Vec<u8>, u16)>,
    /// The constants above the zero page.
    constants: Vec<(Vec<u8>, u16)>,
    /// The names that a JSR has, and those whose address is taken.
    called: HashSet<Vec<u8>>,
    /// Jumps and branches in main memory, and the names that they have.
    jumps: Vec<(u16, Vec<u8>)>,
    spots: Vec<Spot>,
    values: HashMap<String, i64>,
    /// The overlays of the labels that are in one.
    far: HashMap<String, u8>,
}

impl Program {
    fn install<B: Bus>(&self, c: &mut Cpu<B>) {
        for (addr, bytes) in &self.writes {
            let at = usize::from(*addr);
            c.core.memory[at..at + bytes.len()].copy_from_slice(bytes);
        }
        if let Some(addr) = self.go {
            c.call_from_memory(addr, RunOptions::default());
        }
    }
}

/// The first pass: the value of every name, and the lines that are needed. It
/// has to run again when branches have grown.
fn define(
    lines: &[Vec<u8>],
    branches: &mut Branches,
    cmos: bool,
) -> Result<(Labels, Needs), Error> {
    let mut needs = Needs::default();
    let mut labels = Labels::default();
    labels.cmos = cmos;
    let mut sections = Sections::default();
    let mut pc = DEFAULT_ORIGIN;
    for line in lines {
        if needs.drops(line, Some(&labels))? {
            continue;
        }
        if let Some(next) = sections.step(line, pc)? {
            branches.settle(&labels);
            pc = next;
            continue;
        }
        if let Some((name, text)) = constant(line) {
            if opcodes::is_mnemonic(name, labels.cmos) {
                return Err(fail("a name cannot be an instruction: ", line));
            }
            if encode::has_name(text) {
                branches.settle(&labels);
            }
            let value = parse_value(text, &labels)?;
            let value = value.ok_or_else(|| fail("invalid constant: ", line))?;
            labels.define(name, value)?;
            continue;
        }
        if let Some((name, [b':', ..])) = scan::word(line) {
            labels.define(name, i64::from(pc))?;
        }
        needs.note(line, &labels);
        if let Some((name, operand)) = instruction(line, labels.cmos) {
            labels.note(name, operand);
            if let Some((op, target)) = encode::grown(name, operand, labels.cmos)? {
                pc = pc.wrapping_add(branches.size(op, pc, &target, &labels)?);
                continue;
            }
        }
        match emit(line, &labels, pc, false)? {
            Emit::Bytes(bytes) => pc = pc.wrapping_add(bytes.len() as u16),
            Emit::Origin(addr) => {
                branches.settle(&labels);
                pc = addr;
            }
            Emit::Go(_) => {}
        }
    }
    branches.settle(&labels);
    (needs.next, needs.skips) = (0, false);
    Ok((labels, needs))
}

fn build(source: &[u8], options: &Options) -> Result<Program, Error> {
    let mut reader = Reader::default();
    reader.read(source, PathBuf::new(), options.dir, options)?;
    build_lines(reader.lines, options.cmos)
}

fn build_lines(lines: Vec<Line>, cmos: bool) -> Result<Program, Error> {
    let lines = source::expand_macros(lines)?;
    let (lines, places): (Vec<_>, Vec<_>) = lines.into_iter().unzip();
    let mut branches = Branches::default();
    let (labels, mut needs) = loop {
        let (labels, needs) = define(&lines, &mut branches, cmos)?;
        if !branches.grow(&labels)? {
            break (labels, needs);
        }
    };
    let mut program = Program {
        origin: DEFAULT_ORIGIN,
        writes: Vec::new(),
        segments: BTreeMap::new(),
        go: None,
        labels: Vec::new(),
        constants: Vec::new(),
        called: HashSet::new(),
        jumps: Vec::new(),
        spots: Vec::new(),
        values: labels.all(),
        far: HashMap::new(),
    };
    let mut started = Place::default();
    let mut first_origin = None;
    let mut last_origin = DEFAULT_ORIGIN;
    let mut sections = Sections::default();
    let mut pc = DEFAULT_ORIGIN;
    for (line, place) in lines.iter().zip(places) {
        if needs.drops(line, None)? {
            continue;
        }
        if let Some(next) = sections.step(line, pc)? {
            pc = next;
            continue;
        }
        program.note(line, pc, sections.segment);
        if let Some((name, _)) = constant(line)
            && let Some(addr @ 0x0100..) = labels.address(name)
        {
            program.constants.push((name.to_vec(), addr));
        }
        let emitted = match instruction(line, labels.cmos)
            .map(|(name, operand)| encode::grown(name, operand, labels.cmos))
        {
            Some(Ok(Some((op, target)))) => {
                Emit::Bytes(branches.encode(op, pc, value(&target, &labels)?))
            }
            _ => emit(line, &labels, pc, true)?,
        };
        match emitted {
            Emit::Origin(addr) => {
                pc = addr;
                last_origin = addr;
                first_origin.get_or_insert(addr);
            }
            Emit::Go(addr) => program.go = Some(addr.unwrap_or(last_origin)),
            Emit::Bytes(bytes) if bytes.is_empty() => {}
            Emit::Bytes(bytes) => {
                if instruction(line, labels.cmos).is_some() {
                    let notes = place.notes;
                    let place = Place { notes: 0, ..place };
                    let starts = std::mem::replace(&mut started, place) != place;
                    program.spots.push(Spot {
                        segment: sections.segment,
                        addr: pc,
                        file: place.file,
                        line: place.line,
                        // $10, $30 and so on to $F0
                        branch: bytes[0] & 0x1f == 0x10,
                        starts,
                        marked: place.mark != 0,
                        notes,
                    });
                }
                let next = pc.wrapping_add(bytes.len() as u16);
                if let Some(n) = sections.segment {
                    program.add_to_segment(n, pc, &bytes)?;
                } else {
                    program.writes.push((pc, bytes));
                }
                pc = next;
            }
        }
    }
    program.origin = first_origin.unwrap_or(DEFAULT_ORIGIN);
    program.check_order()?;
    Ok(program)
}

impl Program {
    /// Remembers the label on a line, and what it calls.
    fn note(&mut self, line: &[u8], pc: u16, segment: Option<u8>) {
        let main = segment.is_none();
        if let Some((name, [b':', ..])) = scan::word(line) {
            match segment {
                None => self.labels.push((name.to_vec(), pc)),
                Some(n) => {
                    let name = String::from_utf8_lossy(name).into_owned();
                    self.far.insert(name, n);
                }
            }
        }
        if let Some((name, operand)) = instruction(line, false) {
            let taken = operand.strip_prefix(b"#<");
            let jumps = name.eq_ignore_ascii_case(b"JSR").then_some(operand);
            let called = taken.or(jumps).map(|name| scan::trim(name).to_vec());
            self.called.extend(called);
            let upper = name.to_ascii_uppercase();
            if main && (upper == b"JMP" || opcodes::find(opcodes::REL, &upper).is_some()) {
                self.jumps.push((pc, operand.to_vec()));
            }
        } else if let Some(list) = scan::prefix(line, ".byte").and_then(scan::spaced) {
            let parts = source::split_args(list).into_iter();
            let taken = parts.filter_map(|part| scan::trim(part).strip_prefix(b"<"));
            self.called
                .extend(taken.map(|name| scan::trim(name).to_vec()));
        }
    }

    /// Main memory is written upward from the origin, as in an image, and up to
    /// its end.
    fn check_order(&self) -> Result<(), Error> {
        let mut end = usize::from(self.origin);
        for (addr, bytes) in &self.writes {
            let at = usize::from(*addr);
            if end == MEMORY_SIZE {
                return Err(Error("the program passes $FFFF".into()));
            }
            if at < end {
                return Err(Error("origin moves backwards".into()));
            }
            end = at + bytes.len();
            if end > MEMORY_SIZE {
                return Err(Error("the program passes $FFFF".into()));
            }
        }
        Ok(())
    }

    fn add_to_segment(&mut self, n: u8, pc: u16, bytes: &[u8]) -> Result<(), Error> {
        let end = |at: usize| at + bytes.len();
        let at = pc
            .checked_sub(OVERLAY_BASE)
            .map(usize::from)
            .filter(|&at| end(at) <= usize::from(OVERLAY_SIZE))
            .ok_or_else(|| Error(format!("overlay {n} exceeds the window")))?;
        let segment = self.segments.entry(n).or_default();
        if segment.len() < end(at) {
            segment.resize(end(at), 0);
        }
        segment[at..end(at)].copy_from_slice(bytes);
        Ok(())
    }
}
