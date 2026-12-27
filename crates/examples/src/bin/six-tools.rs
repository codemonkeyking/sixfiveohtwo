//! `make tools`: builds the tools of examples/bin that are written in C with
//! themselves, until the images they build are their own (ADR 0159).

use std::fs;
use std::process::ExitCode;

use six_examples::{build_all, committed, repository};

/// The first round has the new source in the old code's words, the second in
/// its own. A third only confirms.
const ROUNDS: usize = 3;

fn main() -> ExitCode {
    let mut tools = committed();
    for round in 1..=ROUNDS {
        println!("round {round}: building with the images of the last one");
        let next = build_all(&tools);
        if next == tools {
            for (name, image) in &tools {
                println!("{name}: {} bytes", image.len());
                fs::write(repository().join("examples/bin").join(name), image).unwrap();
            }
            return ExitCode::SUCCESS;
        }
        tools = next;
    }
    eprintln!("the tools change with every round; nothing was written");
    ExitCode::FAILURE
}
