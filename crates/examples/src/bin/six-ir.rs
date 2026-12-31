//! Prints an intermediate form that `mcc -i` wrote: six-ir hello.ir

use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: six-ir file.ir");
        return ExitCode::from(2);
    };
    let form = match std::fs::read(&path) {
        Ok(form) => form,
        Err(error) => {
            eprintln!("six-ir: {path}: {error}");
            return ExitCode::FAILURE;
        }
    };
    match six_examples::print_form(&form) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("six-ir: {path}: {error}");
            ExitCode::FAILURE
        }
    }
}
