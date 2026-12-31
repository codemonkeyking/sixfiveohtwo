//! `make compare`: measures all programs again and compares them with the
//! recorded numbers. With -write it records them, and writes the tables of
//! docs/processors.md. With -tools it only looks whether the tools are there.

use std::process::ExitCode;
use std::{env, fs, thread};

use six_compare::{gcc, numbers, report};

fn tools() -> Result<(), String> {
    let cxx = env::var("CXX").unwrap_or("c++".into());
    gcc::missing(&env::var_os("PATH").unwrap_or_default(), &cxx)
}

fn run(write: bool) -> Result<(), String> {
    tools()?;
    let version = gcc::version()?;
    let other = (version != gcc::VERSION).then(|| {
        let recorded = gcc::VERSION;
        format!("m68k-elf-gcc is {version}, and the numbers are from {recorded}")
    });
    let (small, large) = thread::scope(|scope| {
        let small = scope.spawn(numbers::measure_6502);
        let large = gcc::measure();
        (small.join().unwrap(), large)
    });
    let today = [small?, large?].concat();
    if write {
        if let Some(other) = other {
            return Err(format!("{other}: change VERSION in gcc.rs and the report"));
        }
        fs::write(numbers::file(), numbers::text(&today)).map_err(|err| err.to_string())?;
        let old = fs::read_to_string(report::file()).map_err(|err| err.to_string())?;
        let new = report::with_tables(&old, &report::tables(&today))?;
        return fs::write(report::file(), new).map_err(|err| err.to_string());
    }
    let mut wrong = numbers::differences(&today, &numbers::recorded()?);
    if wrong.is_empty() {
        println!("{} measurements are as recorded", today.len());
        return Ok(());
    }
    wrong.extend(other);
    Err(wrong.join("\n"))
}

fn main() -> ExitCode {
    let arguments: Vec<_> = env::args().skip(1).collect();
    let arguments: Vec<_> = arguments.iter().map(String::as_str).collect();
    let result = match arguments[..] {
        [] => run(false),
        ["-write"] => run(true),
        ["-tools"] => tools(),
        _ => {
            eprintln!("usage: six-compare [-write | -tools]");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}
