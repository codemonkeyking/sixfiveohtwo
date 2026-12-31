//! The tables of docs/processors.md.

use std::fmt::Write;
use std::path::PathBuf;

use six_examples::repository;

use crate::gcc::{HAND, SCALED};
use crate::numbers::Row;
use crate::programs::{BY_HAND, PROGRAMS};

const BEGIN: &str = "<!-- numbers: written by make compare WRITE=1 -->\n";
const END: &str = "<!-- end of the numbers -->\n";

/// A column: the measurements that it shows, its title, and its clock in MHz.
struct Column {
    processor: &'static str,
    code: &'static str,
    title: &'static str,
    clock: u64,
}

const fn column(
    processor: &'static str,
    code: &'static str,
    title: &'static str,
    clock: u64,
) -> Column {
    Column {
        processor,
        code,
        title,
        clock,
    }
}

const FAST: &str = "68030 caches on, 2 clocks";
const USUAL: &str = "68030 caches on, 5 clocks";
const FAST_BARE: &str = "68030 caches off, 2 clocks";
const BARE: &str = "68030 caches off, 5 clocks";

const BY_ALL: [Column; 4] = [
    column("6502", "hand", "6502", 1),
    column("65C02", "hand", "65C02", 2),
    column("68000", "hand", "68000", 8),
    column(USUAL, "hand", "68030", 25),
];

const COMPILED: [Column; 6] = [
    column("6502", "mcc register", "6502 `mcc`", 1),
    column("65C02", "mcc register", "65C02 `mcc`", 2),
    column("68000", "gcc -Os", "68000 `-Os`", 8),
    column("68000", "gcc -O2", "68000 `-O2`", 8),
    column(USUAL, "gcc -Os", "68030 `-Os`", 25),
    column(USUAL, "gcc -O2", "68030 `-O2`", 25),
];

const PLAIN: [Column; 2] = [
    column("6502", "mcc", "6502 `mcc`", 1),
    column("65C02", "mcc", "65C02 `mcc`", 2),
];

/// The settings of the 68030, for one kind of code.
const fn settings(code: &'static str) -> [Column; 4] {
    [
        column(FAST, code, "Caches on, fast", 25),
        column(USUAL, code, "Caches on, slow", 25),
        column(FAST_BARE, code, "Caches off, fast", 25),
        column(BARE, code, "Caches off, slow", 25),
    ]
}

const INTS: [Column; 4] = [
    column("68000", "gcc -Os", "`-Os`, 16 bits", 8),
    column("68000", "gcc -Os, int of 32 bits", "`-Os`, 32 bits", 8),
    column("68000", "gcc -O2", "`-O2`, 16 bits", 8),
    column("68000", "gcc -O2, int of 32 bits", "`-O2`, 32 bits", 8),
];

pub fn file() -> PathBuf {
    repository().join("docs/processors.md")
}

/// A number with commas.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut text = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// Cycles as milliseconds, with three digits that count.
fn milliseconds(cycles: u64, clock: u64) -> String {
    let ms = cycles as f64 / (clock * 1000) as f64;
    match ms {
        100.0.. => format!("{ms:.0}"),
        10.0.. => format!("{ms:.1}"),
        1.0.. => format!("{ms:.2}"),
        _ => format!("{ms:.3}"),
    }
}

/// What a table shows of a row, with the clock of its column.
type Cell = fn(&Row, u64) -> String;

fn cycles(row: &Row, _: u64) -> String {
    grouped(row.cost.cycles)
}

fn time(row: &Row, clock: u64) -> String {
    milliseconds(row.cost.cycles, clock)
}

fn bytes(row: &Row, _: u64) -> String {
    grouped(row.cost.bytes as u64)
}

/// What tables show, with the name of it.
type Kinds = &'static [(&'static str, Cell)];

/// A title, its programs, the columns, and what each of its tables shows.
type Section<'a> = (&'a str, &'a [&'a str], &'a [Column], Kinds);

/// A table with a row for each program.
fn table(rows: &[Row], programs: &[&str], columns: &[Column], cell: Cell) -> String {
    let mut text = String::from("| Program |");
    for column in columns {
        write!(text, " {} |", column.title).unwrap();
    }
    text += "\n|---|";
    text += &"---:|".repeat(columns.len());
    text.push('\n');
    for &program in programs {
        write!(text, "| `{program}` |").unwrap();
        for column in columns {
            let row = rows.iter().find(|row| {
                (&*row.program, &*row.processor, &*row.code)
                    == (program, column.processor, column.code)
            });
            let cell = row.map_or("–".into(), |row| cell(row, column.clock));
            write!(text, " {cell} |").unwrap();
        }
        text.push('\n');
    }
    text
}

/// All tables, as they stand between the marks.
pub fn tables(rows: &[Row]) -> String {
    const ALL: Kinds = &[("Cycles", cycles), ("Milliseconds", time), ("Bytes", bytes)];
    const CYCLES: Kinds = &[("Cycles", cycles)];
    const SIZES: Kinds = &[("Cycles", cycles), ("Bytes", bytes)];
    let all = PROGRAMS.map(|program| program.0);
    let (hand, small, fast) = (settings(HAND), settings("gcc -Os"), settings("gcc -O2"));
    let scaled = settings(SCALED);
    let sections: [Section; 8] = [
        ("Code by hand", &BY_HAND, &BY_ALL, ALL),
        ("Code of a compiler", &all, &COMPILED, ALL),
        ("Code of `mcc` without `register`", &all, &PLAIN, ALL),
        ("The 68030: code by hand", &BY_HAND, &hand, CYCLES),
        (
            "The 68030: by hand, scaled indexes",
            &["matrix"],
            &scaled,
            SIZES,
        ),
        ("The 68030: `gcc -Os`", &all, &small, CYCLES),
        ("The 68030: `gcc -O2`", &all, &fast, CYCLES),
        ("The 68000: the size of an `int`", &["sort"], &INTS, SIZES),
    ];
    let mut text = String::new();
    for (title, programs, columns, kinds) in sections {
        writeln!(text, "### {title}\n").unwrap();
        for (kind, cell) in kinds {
            let table = table(rows, programs, columns, *cell);
            writeln!(text, "{kind}:\n\n{table}").unwrap();
        }
    }
    text
}

/// The report with these tables between its marks.
pub fn with_tables(report: &str, tables: &str) -> Result<String, String> {
    let parts = report.split_once(BEGIN).and_then(|(before, rest)| {
        let (_, after) = rest.split_once(END)?;
        Some((before, after))
    });
    let (before, after) = parts.ok_or("no marks for the numbers in the report")?;
    Ok(format!("{before}{BEGIN}\n{tables}{END}{after}"))
}
