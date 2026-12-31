//! The recorded numbers, and the report that shows them.

use std::fs;

use six_compare::image::Cost;
use six_compare::numbers::{Row, differences, measure_6502, parse, recorded, text};
use six_compare::report::{self, tables, with_tables};

fn row(program: &str, processor: &str, cycles: u64) -> Row {
    Row::new(program, processor, "hand", Cost { cycles, bytes: 9 })
}

#[test]
fn the_numbers_of_the_6502_and_65c02_are_as_recorded() {
    let wrong = differences(&measure_6502().unwrap(), &recorded().unwrap());
    assert!(
        wrong.is_empty(),
        "{}\n(make compare WRITE=1 records them)",
        wrong.join("\n")
    );
}

#[test]
fn a_changed_number_is_named_with_both() {
    let old = [
        row("crc", "6502", 5),
        row("sieve", "6502", 7),
        row("crc", "68000", 3),
    ];
    assert!(differences(&old, &old).is_empty());
    assert!(differences(&old[..2], &old).is_empty(), "no 68000 today");
    let today = [row("crc", "6502", 6), row("sort", "6502", 1)];
    assert_eq!(
        differences(&today, &old),
        [
            "crc on the 6502, hand: Cost { cycles: 6, bytes: 9 }, not Cost { cycles: 5, bytes: 9 }",
            "sort on the 6502, hand: Cost { cycles: 1, bytes: 9 }, not no number",
            "sieve on the 6502, hand: not measured any more",
        ]
    );
}

#[test]
fn numbers_are_read_as_they_are_written() {
    let rows = vec![row("crc", "6502", 5), row("sieve", "65C02", 7)];
    assert_eq!(parse(&text(&rows)), Ok(rows));
    assert_eq!(parse("\ncrc\t1"), Err("not a row: crc\t1".into()));
    assert!(parse("\na\tb\tc\tmany\t2").is_err());
}

#[test]
fn the_report_has_the_recorded_numbers() {
    let old = fs::read_to_string(report::file()).unwrap();
    let new = with_tables(&old, &tables(&recorded().unwrap())).unwrap();
    assert!(old == new, "make compare WRITE=1 writes the tables");
}

#[test]
fn a_table_has_cycles_time_and_bytes() {
    let rows = [
        row("crc", "6502", 1_234_567),
        row("crc", "65C02", 30_500),
        row("sieve", "6502", 1_500),
        row("sieve", "65C02", 500),
    ];
    let text = tables(&rows);
    for line in [
        "| `crc` | 1,234,567 | 30,500 | – | – |",
        "| `crc` | 1235 | 15.2 | – | – |",
        "| `sieve` | 1.50 | 0.250 | – | – |",
        "| `sieve` | 9 | 9 | – | – |",
        "| `matrix` | – | – | – | – |",
    ] {
        assert!(text.contains(line), "{line} in {text}");
    }
    assert!(with_tables("no marks", &text).is_err());
}
