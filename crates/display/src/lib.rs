//! Pictures of the screen: text for a terminal, cells for a window, and
//! images. It is the Rust version of the Go package `internal/display`,
//! without its window.

mod device;
mod image;

use std::fmt::Write;

pub use device::{Device, Screen, Sink};
pub use image::{
    BITMAP_SNAPSHOT_HEIGHT, BITMAP_SNAPSHOT_WIDTH, Image, TEXT_SNAPSHOT_HEIGHT,
    TEXT_SNAPSHOT_WIDTH, format_bitmap, opaque, snapshot,
};

use go65_text::{Bank, COLOR_BASE, TEXT_BASE, TEXT_CELLS, TEXT_COLUMNS, slot_color};

/// Clears a terminal and puts its cursor at the top left.
pub const CLEAR_TERMINAL: &str = "\x1b[2J\x1b[H";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub ch: u8,
    pub fg: [u8; 4],
    pub bg: [u8; 4],
}

/// A printable character as it is, and a dot for any other.
fn glyph_char(b: u8) -> u8 {
    if matches!(b, 0x20..=0x7e) { b } else { b'.' }
}

fn glyph_rows(b: &Bank) -> impl Iterator<Item = &[u8]> {
    b[TEXT_BASE..TEXT_BASE + TEXT_CELLS].chunks(TEXT_COLUMNS)
}

/// The rows of the text page with their characters and colors.
pub fn format_cells(b: &Bank) -> Vec<Vec<Cell>> {
    let colors = b[COLOR_BASE..COLOR_BASE + TEXT_CELLS].chunks(TEXT_COLUMNS);
    glyph_rows(b)
        .zip(colors)
        .map(|(glyphs, colors)| {
            let cells = glyphs.iter().zip(colors);
            cells
                .map(|(&glyph, &color)| Cell {
                    ch: glyph_char(glyph),
                    fg: slot_color(b, color >> 4),
                    bg: slot_color(b, color & 0x0f),
                })
                .collect()
        })
        .collect()
}

fn join(rows: impl Iterator<Item = String>) -> String {
    rows.collect::<Vec<_>>().join("\n")
}

/// The text page without its colors.
pub fn format_glyph_page(b: &Bank) -> String {
    join(glyph_rows(b).map(|row| row.iter().map(|&g| char::from(glyph_char(g))).collect()))
}

/// The text page in the colors of a terminal.
pub fn format_text_page(b: &Bank) -> String {
    join(format_cells(b).iter().map(|row| {
        let mut line = String::new();
        for Cell { ch, fg, bg } in row {
            let ([r, g, b, _], [br, bg, bb, _]) = (fg, bg);
            let ch = char::from(*ch);
            // Writing to a string cannot fail.
            let _ = write!(line, "\x1b[38;2;{r};{g};{b};48;2;{br};{bg};{bb}m{ch}");
        }
        line + "\x1b[0m"
    }))
}

/// The text page with no escape sequences: glyph $00 is a space, other
/// non-printable bytes are dots, and trailing spaces are dropped.
pub fn format_plain_page(b: &Bank) -> String {
    let character = |&g: &u8| char::from(if g == 0 { b' ' } else { glyph_char(g) });
    join(glyph_rows(b).map(|row| {
        let line: String = row.iter().map(character).collect();
        line.trim_end_matches(' ').to_owned()
    }))
}
