//! Code for the 68000 and 68030: by hand, and of `m68k-elf-gcc`, which stays
//! outside the repository (ADR 0205).

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;
use std::{env, fs, thread};

use six_examples::{Root, repository};

use crate::image::Cost;
use crate::m68k::{self, Model};
use crate::numbers::Row;
use crate::programs::{BY_HAND, PROGRAMS, c_source, hand_file, right};

/// The version of the compiler that the recorded numbers are from.
pub const VERSION: &str = "16.2.0";

/// How it compiles. A `char` is as that of `mcc`, and a loop stays the loop
/// that the source has: no call of memset, and no table for a CRC.
pub const OPTIONS: &str = "-std=c99 -ffreestanding -funsigned-char \
    -fno-tree-loop-distribute-patterns -fno-optimize-crc -ffunction-sections";

/// What the numbers call code by hand.
pub const HAND: &str = "hand";

/// Code by hand that uses the scaled indexes of the 68030.
pub const SCALED: &str = "hand, scaled indexes";

/// A way to compile, as the numbers name it.
pub struct Kind {
    pub code: &'static str,
    options: &'static [&'static str],
    /// The only program that it is for, or all.
    only: Option<&'static str>,
}

impl Kind {
    pub fn measures(&self, program: &str) -> bool {
        self.only.is_none_or(|only| only == program)
    }
}

/// `sort` shows what an `int` of 32 bits costs: its result stays the same, and
/// that of `crc` would not.
pub const KINDS: [Kind; 4] = [
    Kind {
        code: "gcc -Os",
        options: &["-Os", "-mshort"],
        only: None,
    },
    Kind {
        code: "gcc -O2",
        options: &["-O2", "-mshort"],
        only: None,
    },
    Kind {
        code: "gcc -Os, int of 32 bits",
        options: &["-Os"],
        only: Some("sort"),
    },
    Kind {
        code: "gcc -O2, int of 32 bits",
        options: &["-O2"],
        only: Some("sort"),
    },
];

/// The 68030 with its caches on and off, and with fast and slow memory.
pub const SETTINGS: [(&str, Model); 5] = [
    ("68000", Model::M68000),
    ("68030 caches on, 2 clocks", m68030(true, 2)),
    ("68030 caches on, 5 clocks", m68030(true, 5)),
    ("68030 caches off, 2 clocks", m68030(false, 2)),
    ("68030 caches off, 5 clocks", m68030(false, 5)),
];

const fn m68030(caches: bool, clocks: u8) -> Model {
    Model::M68030 { caches, clocks }
}

/// Fails if a tool is not in the path, and says how to get it. `cxx` is the C++
/// compiler, which builds the emulator.
pub fn missing(path: &OsStr, cxx: &str) -> Result<(), String> {
    let tools = [
        ("m68k-elf-gcc", "brew install m68k-elf-gcc"),
        ("m68k-elf-as", "brew install m68k-elf-binutils"),
        ("m68k-elf-ld", "brew install m68k-elf-binutils"),
        (cxx, "a C++ compiler; on a Mac, xcode-select --install"),
    ];
    let there = |tool: &str| {
        let mut places = env::split_paths(path).filter(|place| !place.as_os_str().is_empty());
        Path::new(tool).is_absolute() && Path::new(tool).is_file()
            || places.any(|place| place.join(tool).is_file())
    };
    let gone: Vec<_> = tools.iter().filter(|(tool, _)| !there(tool)).collect();
    if gone.is_empty() {
        return Ok(());
    }
    let lines = gone
        .iter()
        .map(|(tool, how)| format!("{tool}: not found ({how})"));
    Err(lines.collect::<Vec<_>>().join("\n"))
}

/// The version of the compiler that is installed.
pub fn version() -> Result<String, String> {
    let mut gcc = Command::new("m68k-elf-gcc");
    Ok(done(gcc.arg("-dumpfullversion"))?.trim().to_owned())
}

/// Runs a tool and gives what it printed.
fn done(command: &mut Command) -> Result<String, String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let out = command.output().map_err(|err| format!("{name}: {err}"))?;
    if !out.status.success() {
        let said = String::from_utf8_lossy(&out.stderr);
        return Err(format!("{name}: {}", said.trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The code of a program, which begins with its `run`.
pub struct Code(Vec<u8>);

impl Code {
    /// Links an object in this directory. What `run` does not reach is left out.
    fn link(root: &Root) -> Result<Self, String> {
        let file = root.join("code.bin");
        let mut ld = Command::new("m68k-elf-ld");
        ld.args(["--gc-sections", "--oformat", "binary", "-T"])
            .arg(repository().join("crates/compare/m68k/link.ld"))
            .arg("-o")
            .arg(&file)
            .arg(root.join("code.o"));
        done(&mut ld)?;
        Ok(Code(fs::read(&file).map_err(|err| err.to_string())?))
    }

    /// Its result, and its clocks and bytes.
    pub fn measure(&self, model: Model) -> Result<(u16, Cost), String> {
        let root = Root::empty();
        let file = root.join("code.bin");
        fs::write(&file, &self.0).map_err(|err| err.to_string())?;
        let (result, cycles) = m68k::run(&file, model)?;
        let bytes = self.0.len();
        Ok((result, Cost { cycles, bytes }))
    }
}

/// What the compiler makes of a benchmark for the "68000" or the "68030".
pub fn compiled(name: &str, processor: &str, kind: &Kind) -> Result<Code, String> {
    let root = Root::empty();
    let source = root.join("code.c");
    fs::write(&source, c_source(name, "")).map_err(|err| err.to_string())?;
    let mut gcc = Command::new("m68k-elf-gcc");
    gcc.arg(format!("-m{processor}"))
        .args(OPTIONS.split_whitespace())
        .args(kind.options)
        .arg("-c")
        .arg(&source)
        .arg("-o")
        .arg(root.join("code.o"));
    done(&mut gcc)?;
    Code::link(&root)
}

/// Code by hand in the file for the "68000" or the "68030".
pub fn by_hand(name: &str, processor: &str) -> Result<Code, String> {
    let root = Root::empty();
    let mut assembler = Command::new("m68k-elf-as");
    assembler
        .arg(format!("-m{processor}"))
        .args(["--register-prefix-optional", "-o"])
        .arg(root.join("code.o"))
        .arg(hand_file(name, &format!("{processor}.s")));
    done(&mut assembler)?;
    Code::link(&root)
}

/// Measures a program in all settings. The 68030 runs code that was compiled for
/// it, and by hand that of the 68000.
fn of_program(name: &str) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    for (setting, model) in SETTINGS {
        let mut add = |text: &str, code: &Code| {
            let cost = right(name, setting, code.measure(model))?;
            rows.push(Row::new(name, setting, text, cost));
            Ok::<_, String>(())
        };
        let processor = match model {
            Model::M68000 => "68000",
            Model::M68030 { .. } => "68030",
        };
        for kind in KINDS.iter().filter(|kind| kind.measures(name)) {
            add(kind.code, &compiled(name, processor, kind)?)?;
        }
        if BY_HAND.contains(&name) {
            add(HAND, &by_hand(name, "68000")?)?;
        }
        if processor == "68030" && hand_file(name, "68030.s").exists() {
            add(SCALED, &by_hand(name, "68030")?)?;
        }
    }
    Ok(rows)
}

/// Measures all programs on the 68000 and the 68030.
pub fn measure() -> Result<Vec<Row>, String> {
    thread::scope(|scope| {
        let start = |(name, _): (&'static str, u16)| scope.spawn(move || of_program(name));
        let runs: Vec<_> = PROGRAMS.into_iter().map(start).collect();
        let mut rows = Vec::new();
        for run in runs {
            rows.extend(run.join().unwrap()?);
        }
        Ok(rows)
    })
}
