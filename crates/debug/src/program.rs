//! The lines and functions of a program, by address.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use six_assemble::{Listing, OVERLAY_BASE};
use six_cpu::{Core, MEMORY_SIZE};

use crate::vars::Variables;

/// The label of the C library at the number of the segment in the window.
const CURRENT: &str = "MCOVCUR";
/// Nothing is at an address.
const NONE: u32 = u32::MAX;

pub(crate) fn word(core: &Core, at: u16) -> u16 {
    let byte = |at: u16| core.memory[usize::from(at)];
    u16::from_le_bytes([byte(at), byte(at.wrapping_add(1))])
}

/// Where a function of C starts or ends.
#[derive(Clone, Copy)]
pub(crate) enum Label {
    Entry(usize),
    Exit(usize),
}

struct Function {
    name: String,
    /// Its first line once it has a frame.
    first: Option<usize>,
}

/// What is at each address: of main memory, or of a segment.
struct Map {
    spots: Vec<u32>,
    labels: HashMap<u16, Label>,
}

impl Default for Map {
    fn default() -> Self {
        Map {
            spots: vec![NONE; MEMORY_SIZE],
            labels: HashMap::new(),
        }
    }
}

/// A program with the source of each instruction. Those of the library have
/// none here.
pub struct Program {
    pub(crate) listing: Listing,
    pub is_c: bool,
    main: Map,
    segments: HashMap<u8, Map>,
    /// Where the number of the segment in the window is.
    current: Option<usize>,
    functions: Vec<Function>,
    /// The function of each spot, in a C program.
    owners: Vec<Option<usize>>,
    /// Whether a debugger may stop at a spot: it starts a line, and the function
    /// has its frame.
    points: Vec<bool>,
    pub(crate) variables: Variables,
}

impl Program {
    /// The first file of a listing of C has no path, as it is the output of the
    /// compiler. Files in `library` are not the user's.
    pub fn new(mut listing: Listing, library: &Path) -> Self {
        let is_c = listing
            .files
            .first()
            .is_some_and(|file| file == Path::new(""));
        let own: Vec<bool> = listing
            .files
            .iter()
            .map(|file| file != Path::new("") && !file.starts_with(library))
            .collect();
        listing.spots.retain(|spot| own[spot.file]);
        let mut program = Program {
            current: listing.labels.get(CURRENT).map(|&at| at.into()),
            main: Map::default(),
            segments: HashMap::new(),
            functions: Vec::new(),
            owners: Vec::new(),
            points: Vec::new(),
            variables: Variables::new(&listing.notes, &listing.values),
            is_c,
            listing,
        };
        program.find_spots();
        if is_c {
            program.find_functions();
        }
        program.find_points();
        program
    }

    fn map(&mut self, segment: Option<u8>) -> &mut Map {
        match segment {
            Some(number) => self.segments.entry(number).or_default(),
            None => &mut self.main,
        }
    }

    fn find_spots(&mut self) {
        for n in 0..self.listing.spots.len() {
            let spot = &self.listing.spots[n];
            let (segment, addr) = (spot.segment, usize::from(spot.addr));
            self.map(segment).spots[addr] = n as u32;
        }
    }

    /// Those that mcc made have a label at the end too. A routine in assembly
    /// has no frame.
    fn find_functions(&mut self) {
        let values = &self.listing.values;
        let mut names: Vec<_> = values.keys().filter_map(|n| n.strip_prefix("F_")).collect();
        names.sort_unstable();
        let mut found = Vec::new();
        for name in names {
            let [start, end] = ["F_", "E_"].map(|kind| {
                let label = format!("{kind}{name}");
                let addr = u16::try_from(*values.get(&label)?).ok()?;
                Some((self.listing.segments.get(&label).copied(), addr))
            });
            if let (Some(start), Some(end)) = (start, end) {
                found.push((name.to_owned(), start, end));
            }
        }
        for (name, (segment, start), (_, end)) in found {
            let n = self.functions.len();
            self.functions.push(Function { name, first: None });
            let labels = &mut self.map(segment).labels;
            labels.insert(start, Label::Entry(n));
            labels.insert(end, Label::Exit(n));
        }
    }

    fn find_points(&mut self) {
        let mut owner = None;
        for (n, spot) in self.listing.spots.iter().enumerate() {
            let map = match spot.segment {
                Some(number) => self.segments.get(&number),
                None => Some(&self.main),
            };
            let label = map.and_then(|map| map.labels.get(&spot.addr));
            let enters = matches!(label, Some(Label::Entry(_)));
            if let Some(&Label::Entry(function)) = label {
                owner = Some(function);
            }
            if self.is_c && !spot.marked {
                owner = None;
            }
            let point = spot.starts && !enters;
            self.owners.push(owner);
            self.points.push(point);
            if point && let Some(function) = owner {
                self.functions[function].first.get_or_insert(n);
            }
        }
    }

    /// The map that counts at the program counter.
    fn here(&self, core: &Core) -> Option<&Map> {
        match self.current {
            Some(current) if core.pc >= OVERLAY_BASE && !self.segments.is_empty() => {
                self.segments.get(&core.memory[current])
            }
            _ => Some(&self.main),
        }
    }

    /// The instruction that comes next, if it has a line.
    pub(crate) fn at(&self, core: &Core) -> Option<usize> {
        let n = self.here(core)?.spots[usize::from(core.pc)];
        (n != NONE).then_some(n as usize)
    }

    pub(crate) fn label(&self, core: &Core) -> Option<Label> {
        self.here(core)?.labels.get(&core.pc).copied()
    }

    pub(crate) fn is_point(&self, n: usize) -> bool {
        self.points[n]
    }

    /// The file and the line of an instruction.
    pub(crate) fn line(&self, n: usize) -> (usize, usize) {
        let spot = &self.listing.spots[n];
        (spot.file, spot.line)
    }

    pub(crate) fn function(&self, n: usize) -> &str {
        &self.functions[n].name
    }

    /// How many notes stand before an instruction.
    pub(crate) fn notes_at(&self, n: usize) -> usize {
        self.listing.spots[n].notes
    }

    /// The bytes of the small locals of a function.
    pub(crate) fn frame_size(&self, name: &str) -> Option<u16> {
        let size = *self.listing.values.get(&format!("FS_{name}"))?;
        size.try_into().ok()
    }

    /// How many register variables of its caller a function saves, and the bytes
    /// of its small locals.
    pub(crate) fn saved_registers(&self, name: &str) -> (u16, u16) {
        let count = self.listing.values.get(&format!("RS_{name}"));
        let count = count.map_or(0, |&n| n.clamp(0, 8) as u16);
        match self.frame_size(name) {
            Some(size) if size >= 2 * count => (count, size),
            _ => (0, 0),
        }
    }

    /// The function that a pointer leads to.
    pub(crate) fn function_at(&self, addr: u16) -> Option<String> {
        let mut names = self
            .listing
            .values
            .iter()
            .filter(|(_, at)| **at == addr.into());
        names.find_map(|(name, _)| {
            // One in a segment has a stub (ADR 0162).
            let own = name.strip_prefix("P_");
            let own = own.or_else(|| name.strip_prefix("F_"))?;
            let far = name.starts_with("F_") && self.listing.segments.contains_key(name);
            (!far).then(|| own.to_owned())
        })
    }

    /// The label at an address of assembly, or the address.
    pub(crate) fn label_at(&self, addr: u16) -> String {
        let labels = self.listing.labels.iter();
        let name = labels.filter(|(_, at)| **at == addr).map(|(name, _)| name);
        name.min()
            .cloned()
            .unwrap_or_else(|| format!("${addr:04X}"))
    }

    /// The first line from `line` on that has code, and where each function has
    /// it first.
    pub(crate) fn points(&self, file: usize, line: usize) -> Option<(usize, Vec<usize>)> {
        let spots = self.listing.spots.iter().enumerate();
        let points: Vec<_> = spots
            .filter(|(n, spot)| self.points[*n] && spot.file == file && spot.line >= line)
            .collect();
        let line = points.iter().map(|(_, spot)| spot.line).min()?;
        let mut owners = Vec::new();
        let mut found = Vec::new();
        for (n, _) in points.into_iter().filter(|(_, spot)| spot.line == line) {
            if !owners.contains(&self.owners[n]) {
                owners.push(self.owners[n]);
                found.push(n);
            }
        }
        Some((line, found))
    }

    /// The first line of a function, or at a label of assembly.
    pub(crate) fn first_of(&self, name: &str) -> Option<usize> {
        if self.is_c {
            return self.functions.iter().find(|f| f.name == name)?.first;
        }
        let addr = *self.listing.labels.get(name)?;
        let n = self.main.spots[usize::from(addr)];
        (n != NONE).then_some(n as usize)
    }

    pub fn files(&self) -> &[PathBuf] {
        &self.listing.files
    }

    /// The number of a file that has code in this program.
    pub fn file(&self, path: &Path) -> Option<usize> {
        let n = self.files().iter().position(|file| file == path)?;
        self.listing
            .spots
            .iter()
            .any(|spot| spot.file == n)
            .then_some(n)
    }

    /// The same for a name as somebody types it: the end of the path.
    pub fn file_named(&self, name: &str) -> Option<usize> {
        let mut files = self.files().iter();
        let name = Path::new(name.trim_start_matches('/'));
        let path = files.find(|file| file.ends_with(name) && self.file(file).is_some())?;
        self.file(path)
    }
}
