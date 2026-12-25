//! The text bank: glyphs, colors, palette and hires font. It is the Rust
//! version of the Go package `internal/text`.

mod font;

use std::fmt;

pub use font::{FONT_BASE, FONT_BYTES, FONT_FIRST, FONT_GLYPHS, FONT_ROWS, glyph, init_font};

/// The text bank (aux bank 1, ADR 0067). The offsets below are within it.
pub type Bank = [u8; 0x10000];

pub const TEXT_BASE: usize = 0x0400;
pub const COLOR_BASE: usize = 0x0b80;
pub const PALETTE_BASE: usize = 0x1300;
pub const TEXT_COLUMNS: usize = 80;
pub const TEXT_ROWS: usize = 24;
pub const TEXT_CELLS: usize = TEXT_COLUMNS * TEXT_ROWS;
pub const ROW_BYTES: usize = TEXT_COLUMNS;
pub const PALETTE_ENTRY_BYTES: usize = 4;
pub const PALETTE_SLOTS: usize = 256;
pub const PALETTE_BYTES: usize = PALETTE_SLOTS * PALETTE_ENTRY_BYTES;

const DEFAULT_PALETTE: [[u8; 4]; 16] = [
    [0, 0, 0, 255],
    [152, 40, 40, 255],
    [40, 136, 48, 255],
    [152, 80, 40, 255],
    [40, 48, 136, 255],
    [136, 40, 136, 255],
    [40, 136, 136, 255],
    [170, 170, 170, 255],
    [85, 85, 85, 255],
    [255, 85, 85, 255],
    [85, 255, 85, 255],
    [255, 255, 85, 255],
    [85, 85, 255, 255],
    [255, 85, 255, 255],
    [85, 255, 255, 255],
    [255, 255, 255, 255],
];

/// A row, column, color, slot or text that is out of range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Row(i64),
    Column(i64),
    Foreground(i64),
    Background(i64),
    Palette(i64),
    Fit { bytes: usize, row: i64, col: i64 },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Row(row) => write!(f, "invalid text row: {row}"),
            Error::Column(col) => write!(f, "invalid text column: {col}"),
            Error::Foreground(value) => write!(f, "invalid text foreground: {value}"),
            Error::Background(value) => write!(f, "invalid text background: {value}"),
            Error::Palette(index) => write!(f, "invalid text palette: {index}"),
            Error::Fit { bytes, row, col } => write!(
                f,
                "text of {bytes} bytes does not fit from row {row}, column {col}"
            ),
        }
    }
}

impl std::error::Error for Error {}

/// Returns `value` if it is under `limit`, and `error` otherwise.
fn under(value: i64, limit: usize, error: fn(i64) -> Error) -> Result<usize, Error> {
    usize::try_from(value)
        .ok()
        .filter(|&v| v < limit)
        .ok_or(error(value))
}

pub fn pack_color(fg: i64, bg: i64) -> Result<u8, Error> {
    let fg = under(fg, 16, Error::Foreground)?;
    let bg = under(bg, 16, Error::Background)?;
    Ok((fg << 4 | bg) as u8)
}

pub fn read_palette(b: &Bank, index: i64) -> Result<[u8; 4], Error> {
    let slot = under(index, PALETTE_SLOTS, Error::Palette)?;
    Ok(slot_color(b, slot as u8))
}

/// The palette entry of a slot, which a byte cannot miss.
pub fn slot_color(b: &Bank, slot: u8) -> [u8; 4] {
    let at = PALETTE_BASE + usize::from(slot) * PALETTE_ENTRY_BYTES;
    [b[at], b[at + 1], b[at + 2], b[at + 3]]
}

/// Writes the 16 colors, and a gray ramp in the other slots.
pub fn init_palette(b: &mut Bank) {
    for slot in 0..PALETTE_SLOTS {
        let gray = slot as u8;
        let color = DEFAULT_PALETTE.get(slot).copied();
        let at = PALETTE_BASE + slot * PALETTE_ENTRY_BYTES;
        b[at..at + 4].copy_from_slice(&color.unwrap_or([gray, gray, gray, 255]));
    }
}

fn cell_index(row: i64, col: i64) -> Result<usize, Error> {
    let row = under(row, TEXT_ROWS, Error::Row)?;
    let col = under(col, TEXT_COLUMNS, Error::Column)?;
    Ok(row * TEXT_COLUMNS + col)
}

pub fn glyph_address(row: i64, col: i64) -> Result<usize, Error> {
    Ok(TEXT_BASE + cell_index(row, col)?)
}

pub fn color_address(row: i64, col: i64) -> Result<usize, Error> {
    Ok(COLOR_BASE + cell_index(row, col)?)
}

pub fn write_cell(b: &mut Bank, row: i64, col: i64, glyph: u8, color: u8) -> Result<(), Error> {
    let index = cell_index(row, col)?;
    b[TEXT_BASE + index] = glyph;
    b[COLOR_BASE + index] = color;
    Ok(())
}

/// Writes text from a cell on, over the ends of rows. Text that does not fit
/// is not written at all.
pub fn write_string(
    b: &mut Bank,
    row: i64,
    col: i64,
    text: &[u8],
    fg: i64,
    bg: i64,
) -> Result<(), Error> {
    let color = pack_color(fg, bg)?;
    let start = cell_index(row, col)?;
    if start + text.len() > TEXT_CELLS {
        let bytes = text.len();
        return Err(Error::Fit { bytes, row, col });
    }
    b[TEXT_BASE + start..][..text.len()].copy_from_slice(text);
    b[COLOR_BASE + start..][..text.len()].fill(color);
    Ok(())
}
