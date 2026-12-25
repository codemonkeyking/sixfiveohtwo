use go65_text::{Bank, PALETTE_BASE, PALETTE_ENTRY_BYTES, TEXT_COLUMNS, TEXT_ROWS, glyph};
use go65_video::{HEIGHT, MODE_BITMAP, WIDTH};

use crate::format_cells;

/// Snapshot sizes (ADR 0084): each text cell is the 8×8 font with its rows
/// doubled, and each bitmap pixel is doubled both ways.
const CELL_WIDTH: usize = 8;
const CELL_HEIGHT: usize = 16;

pub const TEXT_SNAPSHOT_WIDTH: usize = TEXT_COLUMNS * CELL_WIDTH;
pub const TEXT_SNAPSHOT_HEIGHT: usize = TEXT_ROWS * CELL_HEIGHT;
pub const BITMAP_SNAPSHOT_WIDTH: usize = WIDTH * 2;
pub const BITMAP_SNAPSHOT_HEIGHT: usize = HEIGHT * 2;

/// Rows of pixels from the top, each red, green, blue and alpha.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

impl Image {
    /// A picture whose pixels are given by column and row.
    fn draw(width: usize, height: usize, pixel: impl Fn(usize, usize) -> [u8; 4]) -> Self {
        let mut rgba = Vec::with_capacity(width * height * 4);
        for y in 0..height {
            for x in 0..width {
                rgba.extend(pixel(x, y));
            }
        }
        Image {
            width,
            height,
            rgba,
        }
    }

    pub fn pixel(&self, x: usize, y: usize) -> [u8; 4] {
        let at = (y * self.width + x) * 4;
        let p = &self.rgba[at..at + 4];
        [p[0], p[1], p[2], p[3]]
    }
}

/// Lays `top` over `under` by `alpha`: (top·a + under·(255−a) + 127) / 255.
fn blend(top: u8, under: u8, alpha: u8) -> u8 {
    let (top, under, alpha) = (u32::from(top), u32::from(under), u32::from(alpha));
    ((top * alpha + under * (255 - alpha) + 127) / 255) as u8
}

/// Rasterizes the shown hires bank through the text bank's palette, blended
/// over the other hires bank by palette alpha (ADR 0070). The other bank is
/// first composited over opaque black with its own alpha, then the shown bank
/// over that. The result is always opaque, and an alpha of 255 shows the shown
/// pixel unchanged. No other bank counts as black, and no shown bank gives a
/// transparent picture.
pub fn format_bitmap(b: &Bank, shown: Option<&Bank>, other: Option<&Bank>) -> Image {
    let Some(shown) = shown else {
        return Image::draw(WIDTH, HEIGHT, |_, _| [0; 4]);
    };
    let palette = b[PALETTE_BASE..].as_chunks::<PALETTE_ENTRY_BYTES>().0;
    let color = |bank: &Bank, at: usize| palette[usize::from(bank[at])];
    Image::draw(WIDTH, HEIGHT, |x, y| {
        let at = y * WIDTH + x;
        let [r, g, b, a] = color(shown, at);
        if a == 255 {
            return [r, g, b, 255];
        }
        let [ur, ug, ub] = other.map_or([0; 3], |other| {
            let [r, g, b, a] = color(other, at);
            [r, g, b].map(|c| blend(c, 0, a))
        });
        [blend(r, ur, a), blend(g, ug, a), blend(b, ub, a), 255]
    })
}

/// Draws the screen without a window: the shown hires bank in the mode
/// `MODE_BITMAP`, else the text page.
pub fn snapshot(mode: u8, b: &Bank, shown: Option<&Bank>, other: Option<&Bank>) -> Image {
    if mode == MODE_BITMAP {
        let small = format_bitmap(b, shown, other);
        return Image::draw(BITMAP_SNAPSHOT_WIDTH, BITMAP_SNAPSHOT_HEIGHT, |x, y| {
            small.pixel(x / 2, y / 2)
        });
    }
    let cells = format_cells(b);
    Image::draw(TEXT_SNAPSHOT_WIDTH, TEXT_SNAPSHOT_HEIGHT, |x, y| {
        let cell = &cells[y / CELL_HEIGHT][x / CELL_WIDTH];
        let bits = glyph(cell.ch)[y % CELL_HEIGHT / 2];
        let ink = bits & (0x80 >> (x % CELL_WIDTH)) != 0;
        opaque(if ink { cell.fg } else { cell.bg })
    })
}

/// A palette color as the window draws it: alpha 0 is opaque, and the colors
/// are multiplied by any other alpha, in 16 bits as Go's `color` package does.
pub fn opaque([r, g, b, a]: [u8; 4]) -> [u8; 4] {
    let a = if a == 0 { 255 } else { a };
    let scale = |c: u8| ((u32::from(c) * 0x101 * u32::from(a) / 0xff) >> 8) as u8;
    [scale(r), scale(g), scale(b), a]
}
