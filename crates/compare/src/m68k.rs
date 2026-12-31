//! The 68000 and 68030, in an emulator by others that runs as a process (ADR
//! 0205): `m68k/run.cpp`, which `make compare` builds.

use std::path::{Path, PathBuf};
use std::process::Command;

use six_examples::repository;

/// A processor with its memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    /// With 16 bits of memory without wait states.
    M68000,
    /// With 32 bits of memory, and this many clocks for a bus cycle.
    M68030 { caches: bool, clocks: u8 },
}

/// Where `make compare` puts the emulator.
pub fn runner() -> PathBuf {
    repository().join("target/compare/run")
}

/// Runs the code of a file, which begins with its first routine, and gives the
/// result and the clocks of a run after the first.
pub fn run(file: &Path, model: Model) -> Result<(u16, u64), String> {
    let (name, caches, clocks) = match model {
        Model::M68000 => ("68000", "off", 4),
        Model::M68030 { caches, clocks } => ("68030", if caches { "on" } else { "off" }, clocks),
    };
    let mut command = Command::new(runner());
    command
        .arg(file)
        .args([name, caches])
        .arg(clocks.to_string());
    let out = command.output();
    let out = out.map_err(|err| format!("{}: {err}", runner().display()))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_owned());
    }
    parse(&String::from_utf8_lossy(&out.stdout))
}

/// Reads three lines with a result and its clocks.
fn parse(text: &str) -> Result<(u16, u64), String> {
    let line = |line: &str| {
        let (result, clocks) = line.split_once(' ')?;
        Some((result.parse::<u16>().ok()?, clocks.parse::<u64>().ok()?))
    };
    let runs: Option<Vec<_>> = text.lines().map(line).collect();
    let Some(&[first, second, third]) = runs.as_deref() else {
        return Err(format!("the emulator said {text:?}"));
    };
    if first.0 != second.0 || second.0 != third.0 {
        return Err(format!(
            "results that differ: {first:?} {second:?} {third:?}"
        ));
    }
    Ok((first.0, (second.1 + third.1) / 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_runs_give_a_result_and_clocks() {
        assert_eq!(parse("7 90\n7 50\n7 52\n"), Ok((7, 51)));
        assert!(parse("7 90\n8 50\n7 50\n").unwrap_err().contains("differ"));
        assert!(parse("7 90\n").is_err());
        assert!(parse("seven 90\n7 1\n7 1\n").is_err());
    }
}
