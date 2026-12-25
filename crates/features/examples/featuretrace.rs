//! The Rust side of `make parity` for the feature files (ADR 0141).
//! `internal/parity/featuretrace` does the same in Go with the parser of Godog;
//! see `cputrace` for the rules.
//!
//! ```text
//! featuretrace [-block file] file.feature ...
//! ```

use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

use go65_features::gherkin::{Scenario, parse};

/// Writes a line end and a backslash so that a text stays on its line.
fn quote(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\n', "\\n")
}

fn read(path: &str) -> Result<(String, Vec<Scenario>), String> {
    let text = fs::read_to_string(path).map_err(|err| format!("{path}: {err}"))?;
    let scenarios = parse(&text).map_err(|err| format!("{path}: {err}"))?;
    let name = Path::new(path).file_name().unwrap_or_default();
    Ok((name.to_string_lossy().into(), scenarios))
}

fn main() -> ExitCode {
    let mut args: Vec<String> = env::args().skip(1).collect();
    let mut only = None;
    if args.first().is_some_and(|arg| arg == "-block") && args.len() > 1 {
        only = args.drain(..2).nth(1);
    }
    let files: Result<Vec<_>, _> = args.iter().map(|path| read(path)).collect();
    let files = match files {
        Ok(files) => files,
        Err(err) => {
            eprintln!("featuretrace: {err}");
            return ExitCode::FAILURE;
        }
    };
    let done = go65_trace::run(only, |t| {
        for (name, scenarios) in &files {
            t.block(name, |_, line| {
                for scenario in scenarios {
                    line(&format!("scenario {}", quote(&scenario.name)));
                    for step in &scenario.steps {
                        line(&format!("step {}", quote(&step.text)));
                        if let Some(doc) = &step.doc {
                            line(&format!("doc {}", quote(doc)));
                        }
                    }
                }
            })?;
        }
        Ok(())
    });
    if let Err(err) = done {
        eprintln!("featuretrace: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
