//! The programs, and their code for the 6502 and the 65C02.

use std::fs;
use std::path::PathBuf;

use six_examples::{Workshop, repository};

use crate::image::{Cost, Image};
use crate::rewrite;

/// The benchmarks of examples/mcc/bench with their results.
pub const PROGRAMS: [(&str, u16); 8] = [
    ("calls", 98),
    ("crc", 533),
    ("matrix", 300),
    ("queens", 4),
    ("records", 546),
    ("sieve", 172),
    ("sort", 1527),
    ("strings", 421),
];

/// Those that are written by hand too.
pub const BY_HAND: [&str; 4] = ["sieve", "crc", "strings", "matrix"];

/// The source of a benchmark whose `main` only calls `run`, with `class` for
/// REGISTER.
pub fn c_source(name: &str, class: &str) -> String {
    let path = repository().join(format!("examples/mcc/bench/{name}.c"));
    let source = fs::read_to_string(path).unwrap();
    let work = source.split_once("int main(").unwrap().0;
    let lines = work.lines().filter(|line| !line.starts_with("#include"));
    let work: String = lines.map(|line| format!("{line}\n")).collect();
    work.replace("REGISTER ", class)
}

/// A machine with a benchmark as a whole program.
fn workshop(name: &str, class: &str) -> Workshop {
    let source = c_source(name, class) + "int main(void)\n{\n    return run();\n}\n";
    Workshop::with_source(&source)
}

/// What mcc writes for a benchmark, for the 6502 or for the 65C02.
pub fn compile(name: &str, class: &str, cmos: bool) -> String {
    workshop(name, class).assembly(if cmos { "-65c02" } else { "" })
}

/// The image that the machine's assembler makes of a benchmark.
pub fn native_image(name: &str, class: &str) -> Vec<u8> {
    workshop(name, class).build("").image()
}

/// The image of what mcc wrote for the 6502, or for the 65C02 with a library that is
/// rewritten for it.
pub fn compiled(assembly: &str, cmos: bool) -> Result<Image, String> {
    if cmos {
        rewrite::image(assembly)
    } else {
        Image::new(assembly, "F_run", "MCEND", false)
    }
}

/// A file of code by hand.
pub fn hand_file(name: &str, processor: &str) -> PathBuf {
    let file = format!("crates/compare/asm/{name}.{processor}");
    repository().join(file)
}

/// The image of code by hand. Without a file for the 65C02, it runs that of the
/// 6502, as it can.
pub fn by_hand(name: &str, cmos: bool) -> Result<Image, String> {
    let own = Some(hand_file(name, "65c02.asm")).filter(|file| cmos && file.exists());
    let file = own.unwrap_or_else(|| hand_file(name, "6502.asm"));
    let source = fs::read_to_string(&file).map_err(|err| format!("{}: {err}", file.display()))?;
    Image::new(&source, "run", "end", cmos)
}

/// Checks a result, and gives the cost only of a program that is right.
pub fn right(
    name: &str,
    processor: &str,
    got: Result<(u16, Cost), String>,
) -> Result<Cost, String> {
    let want = PROGRAMS.iter().find(|program| program.0 == name);
    let want = want.ok_or(format!("no program {name}"))?.1;
    let (result, cost) = got.map_err(|err| format!("{name} on the {processor}: {err}"))?;
    if result != want {
        return Err(format!(
            "{name} on the {processor} gives {result}, not {want}"
        ));
    }
    Ok(cost)
}
