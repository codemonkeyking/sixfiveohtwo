//! `make tools`: packs the library of mini-C (ADR 0164), then builds the tools of examples/bin that are written in C with
//! themselves, until the images they build are their own (ADR 0159), and then
//! the ROM with them (ADR 0161). `make library` only packs, in a second, to try an
//! edit of the library.

use std::fs;
use std::process::ExitCode;

use six_examples::{build_all, build_rom, committed, library, repository};

/// The first round has the new source in the old code's words, the second in
/// its own. A third only confirms.
const ROUNDS: usize = 3;

fn main() -> ExitCode {
    for (name, text) in library() {
        let path = repository().join("examples/lib/mcc").join(name);
        fs::write(path, text).unwrap();
    }
    if std::env::args().nth(1).as_deref() == Some("library") {
        return ExitCode::SUCCESS;
    }
    let mut tools = committed();
    for round in 1..=ROUNDS {
        println!("round {round}: building with the images of the last one");
        let next = build_all(&tools);
        if next == tools {
            for (name, image) in &tools {
                println!("{name}: {} bytes", image.len());
                fs::write(repository().join("examples/bin").join(name), image).unwrap();
            }
            let rom = build_rom();
            println!("rom.bin: {} bytes", rom.len());
            fs::write(repository().join("rom/rom.bin"), rom).unwrap();
            return ExitCode::SUCCESS;
        }
        tools = next;
    }
    eprintln!("the tools change with every round; nothing was written");
    ExitCode::FAILURE
}
