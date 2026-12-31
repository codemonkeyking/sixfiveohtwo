//! The recorded numbers, and the tables that docs/processors.md makes of them.

use std::fmt::Write;
use std::path::PathBuf;
use std::{fs, thread};

use six_examples::repository;

use crate::image::Cost;
use crate::programs::{BY_HAND, PROGRAMS, by_hand, compile, compiled, right};

/// One measurement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub program: String,
    pub processor: String,
    /// Who wrote the code: "hand", or a compiler with its options.
    pub code: String,
    pub cost: Cost,
}

impl Row {
    pub fn new(program: &str, processor: &str, code: &str, cost: Cost) -> Self {
        Row {
            program: program.into(),
            processor: processor.into(),
            code: code.into(),
            cost,
        }
    }

    fn is(&self, other: &Row) -> bool {
        let key = |row: &Row| {
            let (program, processor) = (row.program.clone(), row.processor.clone());
            (program, processor, row.code.clone())
        };
        key(self) == key(other)
    }
}

/// Where the numbers are recorded.
pub fn file() -> PathBuf {
    repository().join("crates/compare/numbers.tsv")
}

/// Reads rows, with a tab between their fields.
pub fn parse(text: &str) -> Result<Vec<Row>, String> {
    let lines = text.lines().skip(1);
    let row = |line: &str| {
        let fields: Vec<_> = line.split('\t').collect();
        let &[program, processor, code, cycles, bytes] = &fields[..] else {
            return None;
        };
        let cost = Cost {
            cycles: cycles.parse().ok()?,
            bytes: bytes.parse().ok()?,
        };
        Some(Row::new(program, processor, code, cost))
    };
    lines
        .map(|line| row(line).ok_or_else(|| format!("not a row: {line}")))
        .collect()
}

pub fn text(rows: &[Row]) -> String {
    let mut text = String::from("program\tprocessor\tcode\tcycles\tbytes\n");
    for row in rows {
        let Cost { cycles, bytes } = row.cost;
        let (program, processor, code) = (&row.program, &row.processor, &row.code);
        writeln!(text, "{program}\t{processor}\t{code}\t{cycles}\t{bytes}").unwrap();
    }
    text
}

pub fn recorded() -> Result<Vec<Row>, String> {
    let file = file();
    let text = fs::read_to_string(&file).map_err(|err| format!("{}: {err}", file.display()))?;
    parse(&text)
}

/// What differs between the numbers of today and those recorded for the same
/// processors.
pub fn differences(today: &[Row], recorded: &[Row]) -> Vec<String> {
    let mut wrong = Vec::new();
    for row in today {
        let Row {
            program,
            processor,
            code,
            cost,
        } = row;
        match recorded.iter().find(|old| old.is(row)) {
            Some(old) if old.cost == *cost => {}
            old => {
                let old = old.map_or("no number".into(), |old| format!("{:?}", old.cost));
                wrong.push(format!(
                    "{program} on the {processor}, {code}: {cost:?}, not {old}"
                ));
            }
        }
    }
    for old in recorded {
        let measured = today.iter().any(|row| row.processor == old.processor);
        if measured && !today.iter().any(|row| row.is(old)) {
            let (program, processor, code) = (&old.program, &old.processor, &old.code);
            wrong.push(format!(
                "{program} on the {processor}, {code}: not measured any more"
            ));
        }
    }
    wrong
}

/// Measures all programs on the 6502 and the 65C02.
pub fn measure_6502() -> Result<Vec<Row>, String> {
    const PROCESSORS: [(&str, bool); 2] = [("6502", false), ("65C02", true)];
    let of_mcc = |name: &str| {
        let mut rows = Vec::new();
        for (code, class) in [("mcc", ""), ("mcc register", "register ")] {
            for (processor, cmos) in PROCESSORS {
                let assembly = compile(name, class, cmos);
                let got = compiled(&assembly, cmos).and_then(|image| image.measure());
                let cost = right(name, processor, got)?;
                rows.push(Row::new(name, processor, code, cost));
            }
        }
        Ok::<_, String>(rows)
    };
    let mut rows = Vec::new();
    thread::scope(|scope| {
        let start = |(name, _): (&'static str, u16)| scope.spawn(move || of_mcc(name));
        let runs: Vec<_> = PROGRAMS.into_iter().map(start).collect();
        for run in runs {
            rows.extend(run.join().unwrap()?);
        }
        Ok::<_, String>(())
    })?;
    for name in BY_HAND {
        for (processor, cmos) in PROCESSORS {
            let got = by_hand(name, cmos).and_then(|image| image.measure());
            rows.push(Row::new(
                name,
                processor,
                "hand",
                right(name, processor, got)?,
            ));
        }
    }
    Ok(rows)
}
