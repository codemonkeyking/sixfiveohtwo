use fontdue::{Font, FontSettings};
use go65_display::{Cell, Image, opaque};
use go65_text::{TEXT_COLUMNS, TEXT_ROWS};

use crate::Picture;

/// JetBrains Mono Regular, under the SIL Open Font License in `fonts/OFL.txt`.
const FONT: &[u8] = include_bytes!("../fonts/JetBrainsMono-Regular.ttf");

/// A color as softbuffer takes it: 0RGB.
fn packed([r, g, b, _]: [u8; 4]) -> u32 {
    u32::from_be_bytes([0, r, g, b])
}

/// Lays the ink over the paper by how much of the pixel it covers.
fn blend(ink: [u8; 4], paper: [u8; 4], coverage: u8) -> [u8; 4] {
    let a = u32::from(coverage);
    let mix =
        |i: usize| ((u32::from(ink[i]) * a + u32::from(paper[i]) * (255 - a) + 127) / 255) as u8;
    [mix(0), mix(1), mix(2), 255]
}

/// The printable characters for cells of one size: how much ink covers each
/// pixel of a cell.
struct Glyphs {
    width: usize,
    cells: Vec<Vec<u8>>,
}

const GLYPHS: std::ops::RangeInclusive<u8> = b' '..=b'~';

impl Glyphs {
    /// Cells are twice as high as wide, as in a screenshot.
    fn new(font: &Font, width: usize) -> Self {
        let height = width * 2;
        // The font's characters are all as wide as this one.
        let advance = font.metrics('M', 1.0).advance_width;
        let size = width as f32 / advance;
        let (above, below) = font
            .horizontal_line_metrics(size)
            .map_or((size, 0.0), |line| (line.ascent, line.descent));
        let baseline = ((height as f32 - (above - below)) / 2.0 + above).round() as i32;
        let cell = |b: u8| {
            let (glyph, coverage) = font.rasterize(b.into(), size);
            let mut cell = vec![0; width * height];
            let top = baseline - glyph.ymin - glyph.height as i32;
            for (i, &c) in coverage.iter().enumerate() {
                let x = glyph.xmin + (i % glyph.width) as i32;
                let y = top + (i / glyph.width) as i32;
                // What sticks out of the cell is cut off.
                if let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y))
                    && x < width
                    && y < height
                {
                    cell[y * width + x] = c;
                }
            }
            cell
        };
        Glyphs {
            width,
            cells: GLYPHS.map(cell).collect(),
        }
    }

    fn coverage(&self, ch: u8) -> &[u8] {
        let at = GLYPHS
            .contains(&ch)
            .then(|| usize::from(ch - GLYPHS.start()));
        &self.cells[at.unwrap_or(0)]
    }
}

/// Draws pictures into a window of any size.
pub struct Canvas {
    font: Font,
    glyphs: Option<Glyphs>,
}

impl Canvas {
    pub fn new() -> Result<Self, String> {
        let font = Font::from_bytes(FONT, FontSettings::default())?;
        Ok(Canvas { font, glyphs: None })
    }

    /// Fills `out`, rows of `width` pixels, with the picture as large as it
    /// fits, centered on black.
    pub fn draw(&mut self, picture: Option<&Picture>, width: usize, out: &mut [u32]) {
        out.fill(0);
        let height = out.len().checked_div(width).unwrap_or(0);
        match picture {
            Some(Picture::Text(page)) => self.text(page, width, height, out),
            Some(Picture::Bitmap(image)) => bitmap(image, width, height, out),
            None => {}
        }
    }

    fn text(&mut self, page: &[Vec<Cell>], width: usize, height: usize, out: &mut [u32]) {
        let cell = (width / TEXT_COLUMNS).min(height / (TEXT_ROWS * 2));
        if cell == 0 {
            return;
        }
        if self
            .glyphs
            .as_ref()
            .is_none_or(|glyphs| glyphs.width != cell)
        {
            self.glyphs = Some(Glyphs::new(&self.font, cell));
        }
        let Some(glyphs) = &self.glyphs else { return };
        let left = (width - cell * TEXT_COLUMNS) / 2;
        let top = (height - cell * 2 * TEXT_ROWS) / 2;
        for (row, cells) in page.iter().take(TEXT_ROWS).enumerate() {
            for (column, &Cell { ch, fg, bg }) in cells.iter().take(TEXT_COLUMNS).enumerate() {
                let (ink, paper) = (opaque(fg), opaque(bg));
                let corner = (top + row * cell * 2) * width + left + column * cell;
                for (y, line) in glyphs.coverage(ch).chunks(cell).enumerate() {
                    let at = corner + y * width;
                    for (pixel, &coverage) in out[at..at + cell].iter_mut().zip(line) {
                        *pixel = packed(blend(ink, paper, coverage));
                    }
                }
            }
        }
    }
}

/// Enlarges the pixels without smoothing them.
fn bitmap(image: &Image, width: usize, height: usize, out: &mut [u32]) {
    if image.width == 0 || image.height == 0 {
        return;
    }
    let (wide, high) = if width * image.height <= height * image.width {
        (width, width * image.height / image.width)
    } else {
        (height * image.width / image.height, height)
    };
    if wide == 0 || high == 0 {
        return;
    }
    let (left, top) = ((width - wide) / 2, (height - high) / 2);
    let columns: Vec<usize> = (0..wide).map(|x| x * image.width / wide).collect();
    for y in 0..high {
        let from = y * image.height / high;
        let at = (top + y) * width + left;
        for (pixel, &x) in out[at..at + wide].iter_mut().zip(&columns) {
            *pixel = packed(image.pixel(x, from));
        }
    }
}
