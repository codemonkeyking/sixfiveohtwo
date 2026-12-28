//! The lines of programs that ran, and those that never did (ADR 0190).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use six_assemble::{Listing, OVERLAY_BASE};
use six_cpu::{Core, MEMORY_SIZE};

/// The label of the C library at the number of the segment in the window.
const CURRENT: &str = "MCOVCUR";
/// No instruction starts here.
const NONE: u32 = u32::MAX;

// What an instruction has done.
const RAN: u8 = 1;
/// A branch went on to the next instruction,
const PASSED: u8 = 2;
/// or to its target.
const TAKEN: u8 = 4;

/// The instructions of one program.
struct Program {
    listing: Listing,
    /// What each has done.
    done: Vec<u8>,
    /// The instruction at each address of main memory,
    main: Vec<u32>,
    /// and of each segment.
    segments: HashMap<u8, Vec<u32>>,
    /// Where the number of the segment in the window is.
    current: Option<usize>,
}

impl Program {
    fn new(listing: Listing) -> Self {
        let mut main = vec![NONE; MEMORY_SIZE];
        let mut segments: HashMap<u8, Vec<u32>> = HashMap::new();
        for (n, spot) in listing.spots.iter().enumerate() {
            let map = match spot.segment {
                Some(number) => segments
                    .entry(number)
                    .or_insert_with(|| vec![NONE; MEMORY_SIZE]),
                None => &mut main,
            };
            map[usize::from(spot.addr)] = n as u32;
        }
        Program {
            done: vec![0; listing.spots.len()],
            current: listing.labels.get(CURRENT).map(|&at| at.into()),
            listing,
            main,
            segments,
        }
    }

    /// The instruction that comes next.
    fn at(&self, core: &Core) -> Option<usize> {
        let map = match self.current {
            Some(current) if core.pc >= OVERLAY_BASE && !self.segments.is_empty() => {
                self.segments.get(&core.memory[current])?
            }
            _ => &self.main,
        };
        let n = map[usize::from(core.pc)];
        (n != NONE).then_some(n as usize)
    }
}

/// A branch that was the last instruction: its program and number, and where it
/// can go.
struct Branch {
    program: usize,
    n: usize,
    next: u16,
    target: u16,
}

/// What a line has done in all programs.
#[derive(Default)]
struct Line {
    ran: bool,
    /// The ways that each of its branches went.
    branches: Vec<u8>,
}

pub struct Coverage {
    programs: Vec<Program>,
    branch: Option<Branch>,
}

impl Coverage {
    pub fn new(listings: Vec<Listing>) -> Self {
        Coverage {
            programs: listings.into_iter().map(Program::new).collect(),
            branch: None,
        }
    }

    /// Sees the processor before an instruction, and which program runs.
    pub fn see(&mut self, core: &Core, runs: Option<usize>) {
        if let Some(branch) = self.branch.take() {
            // An interrupt goes to neither.
            let way = match core.pc {
                pc if pc == branch.target => TAKEN,
                pc if pc == branch.next => PASSED,
                _ => 0,
            };
            self.programs[branch.program].done[branch.n] |= way;
        }
        let Some(program) = runs else {
            return;
        };
        let Some(n) = self.programs[program].at(core) else {
            return;
        };
        let known = &mut self.programs[program];
        known.done[n] |= RAN;
        if known.listing.spots[n].branch {
            let next = core.pc.wrapping_add(2);
            let offset = core.memory[usize::from(core.pc.wrapping_add(1))] as i8;
            self.branch = Some(Branch {
                program,
                n,
                next,
                target: next.wrapping_add_signed(offset.into()),
            });
        }
    }

    /// The lines of all files, of all programs together.
    fn files(&self) -> BTreeMap<&Path, BTreeMap<usize, Line>> {
        let mut files: BTreeMap<&Path, BTreeMap<usize, Line>> = BTreeMap::new();
        for program in &self.programs {
            let mut seen: HashMap<(usize, usize), usize> = HashMap::new();
            for (spot, done) in program.listing.spots.iter().zip(&program.done) {
                let file = files.entry(&program.listing.files[spot.file]).or_default();
                let line = file.entry(spot.line).or_default();
                line.ran |= done & RAN != 0;
                if spot.branch {
                    // The same branch in another program, by its place in the line.
                    let nth = seen.entry((spot.file, spot.line)).or_default();
                    if line.branches.len() == *nth {
                        line.branches.push(0);
                    }
                    line.branches[*nth] |= done & (PASSED | TAKEN);
                    *nth += 1;
                }
            }
        }
        files
    }

    /// The table. Paths are shown from `root`. Tests and their framework are
    /// left out.
    pub fn report(&self, root: &Path) -> String {
        let mut text = String::from("\n       %      lines  file\n");
        let (mut ran, mut all) = (0, 0);
        for (path, lines) in self.files() {
            let path = path.strip_prefix(root).unwrap_or(path);
            if is_test(path) {
                continue;
            }
            let here = lines.values().filter(|line| line.ran).count();
            (ran, all) = (ran + here, all + lines.len());
            text += &row(here, lines.len(), &path.display().to_string());
            text += &list("never", &lines, |line| !line.ran);
            let one_way = |&ways: &u8| ways == PASSED || ways == TAKEN;
            text += &list("one way only", &lines, |line| {
                line.branches.iter().any(one_way)
            });
        }
        text + &row(ran, all, "total")
    }
}

fn is_test(path: &Path) -> bool {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    stem.ends_with("_test") || path.parent().is_some_and(|dir| dir.ends_with("lib/test"))
}

fn row(ran: usize, all: usize, name: &str) -> String {
    let tenths = (ran * 1000).checked_div(all).unwrap_or(1000);
    let share = format!("{}.{}%", tenths / 10, tenths % 10);
    let lines = format!("{ran} of {all}");
    format!("{share:>6} {lines:>10}      {name}\n")
}

/// The numbers of the lines that are meant, with those next to each other as
/// one range, whatever is between them that is no code.
fn list(what: &str, lines: &BTreeMap<usize, Line>, meant: impl Fn(&Line) -> bool) -> String {
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut before = false;
    for (&n, line) in lines {
        let is = meant(line);
        match ranges.last_mut() {
            Some(last) if is && before => last.1 = n,
            _ if is => ranges.push((n, n)),
            _ => {}
        }
        before = is;
    }
    if ranges.is_empty() {
        return String::new();
    }
    let mut text = format!("        {what}:");
    let mut width = text.len();
    for (i, (first, last)) in ranges.iter().enumerate() {
        let range = if first == last {
            first.to_string()
        } else {
            format!("{first}-{last}")
        };
        let comma = if i + 1 < ranges.len() { "," } else { "" };
        if width + range.len() + 2 > 79 {
            text += "\n         ";
            width = 9;
        }
        text += &format!(" {range}{comma}");
        width += range.len() + 2;
    }
    text + "\n"
}

/// The name of a program, as the shell has it.
pub fn name(path: &Path) -> String {
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    // `cc` hides the assembly that it makes.
    name.trim_start_matches('.').to_owned()
}

/// Reads a list of paths with commas between them.
pub fn paths(text: &str) -> Vec<PathBuf> {
    let parts = text.split(',').filter(|part| !part.is_empty());
    parts.map(PathBuf::from).collect()
}
