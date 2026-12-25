//! Compiles the C89 tests of the c-testsuite with mcc in the machine, and
//! compares what they print (ADR 0092).

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::rc::Rc;

use go65_monitor::RunHooks;

use crate::world::World;

pub const TESTS: &str = "features/testdata/c-testsuite/tests/single-exec";
pub const SKIP_LIST: &str = "features/c-testsuite.skip";
/// How long mcc or a test may run before it is stopped as hung.
const CYCLES: u64 = 5_000_000_000;

/// Stops a program that has run for too long.
struct Breaker {
    limit: u64,
    start: u64,
    now: Rc<Cell<u64>>,
}

impl RunHooks for Breaker {
    fn start(&mut self, cycles: u64) {
        self.start = cycles;
        self.now.set(cycles);
    }

    fn sync(&mut self, cycles: u64) {
        self.now.set(cycles);
    }

    fn interrupted(&mut self) -> bool {
        self.now.get() - self.start > self.limit
    }

    fn done(&mut self) {}
}

/// Stops every program of the shell after a number of cycles.
fn limit_programs(w: &mut World, limit: u64) {
    let now = Rc::new(Cell::new(0));
    let slices = now.clone();
    let start = 0;
    w.options.hooks = Some(Box::new(Breaker { limit, start, now }));
    // This is told the cycles at each slice of a program without frames.
    w.options.advance_sound = Some(Box::new(move |cycles| slices.set(cycles)));
}

/// Reads lines of a test's name and the reason why it does not pass. Blank
/// lines and those that start with # say nothing.
pub fn parse_skips(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut skips = BTreeMap::new();
    for (at, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fail = |what| Err(format!("skip list line {}: {line:?} {what}", at + 1));
        let Some((name, reason)) = line.split_once(' ') else {
            return fail("needs a test and a reason");
        };
        if skips.insert(name.into(), reason.trim().into()).is_some() {
            return fail("is listed twice");
        }
    }
    Ok(skips)
}

/// The names of the tests with the tag c89, in order. There are none if the
/// suite is not fetched.
pub fn c89_tests(dir: &Path) -> Vec<String> {
    let files = fs::read_dir(dir).into_iter().flatten();
    let mut names: Vec<_> = files
        .filter_map(|file| {
            let path = file.unwrap().path();
            let name = path.file_name()?.to_str()?.strip_suffix(".c.tags")?;
            let tags = fs::read_to_string(&path).unwrap();
            let chosen = tags.split_whitespace().any(|tag| tag == "c89");
            chosen.then(|| name.to_owned())
        })
        .collect();
    names.sort();
    names
}

/// What a command printed, without its echo and the prompt behind it.
pub fn printed(shell: &str, command: &str) -> String {
    let text = shell.replace('\r', "");
    let text = text.strip_prefix(&format!("{command}\n")).unwrap_or(&text);
    let text = text.strip_suffix("/$ ").unwrap_or(text);
    text.trim_end_matches([' ', '\n']).into()
}

/// Compares without the blanks at the end.
pub fn same(got: &str, want: &str) -> bool {
    let want = want.replace('\r', "");
    let end = [' ', '\n'];
    got.trim_end_matches(end) == want.trim_end_matches(end)
}

fn first_line(text: &str) -> String {
    let line = text.lines().next().unwrap_or("");
    line.chars().take(70).collect()
}

/// Gives what a line for the shell prints.
fn enter(w: &mut World, line: &str) -> String {
    w.command(line);
    printed(&w.shown(), line)
}

/// Compiles and runs a test on a new machine, and says why it did not pass.
pub fn run(dir: &Path, name: &str) -> Option<String> {
    let read = |end: &str| fs::read(dir.join(format!("{name}{end}"))).unwrap();
    let mut w = World::default();
    limit_programs(&mut w, CYCLES);
    w.mount();
    w.mini_c();
    w.root().write("t.c", read(".c"));
    let text = enter(&mut w, "cpp t.c > t.i");
    if !text.is_empty() {
        return Some(format!("cpp: {}", first_line(&text)));
    }
    let text = enter(&mut w, "mcc t.i");
    if !w.root().exists("t.asm") {
        return Some(format!("mcc: {}", first_line(&text)));
    }
    let got = enter(&mut w, "./t.asm");
    let want = read(".c.expected");
    let differs = !same(&got, &String::from_utf8_lossy(&want));
    differs.then(|| format!("output differs: {}", first_line(&got)))
}

/// How the results compare with the skip list.
pub struct Tally {
    pub passed: usize,
    pub skipped: usize,
    pub failures: Vec<String>,
}

/// Each result is why a test did not pass, or None. The list has to name those
/// that do not pass, and no others.
pub fn check(
    names: &[String],
    results: &[Option<String>],
    skips: &BTreeMap<String, String>,
) -> Tally {
    let mut tally = Tally {
        passed: 0,
        skipped: 0,
        failures: Vec::new(),
    };
    for (name, result) in names.iter().zip(results) {
        match (result, skips.get(name)) {
            (None, None) => tally.passed += 1,
            (Some(_), Some(_)) => tally.skipped += 1,
            (None, Some(reason)) => tally.failures.push(format!(
                "{name} passes now; remove it from {SKIP_LIST} ({reason})"
            )),
            (Some(why), None) => tally.failures.push(format!("{name}: {why}")),
        }
    }
    for name in skips.keys().filter(|name| !names.contains(name)) {
        let failure = format!("{name} is in the skip list but is no c89 test");
        tally.failures.push(failure);
    }
    tally
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_that_hangs_is_stopped() {
        let mut w = World::default();
        limit_programs(&mut w, 10_000_000);
        w.mount();
        w.root().write("hang.asm", "* = $0A00\nhere: JMP here\n");
        assert_eq!(enter(&mut w, "./hang.asm"), "./hang.asm: interrupted");
        assert!((10_000_000..20_000_000).contains(&(w.cycles() - w.since)));
    }
}
