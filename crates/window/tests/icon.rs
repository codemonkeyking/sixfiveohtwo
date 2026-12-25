//! The icon of the window, without one.
use six_window::icon;

const GROUND: [u8; 4] = [0x06, 0x0a, 0x13, 0xff];
const CYAN: [u8; 4] = [0x2c, 0xe6, 0xf2, 0xff];
const ORANGE: [u8; 4] = [0xff, 0x9a, 0x3c, 0xff];

/// The icon as rows of pixels.
fn rows(size: usize, margin: f32) -> Vec<Vec<[u8; 4]>> {
    let pixels = icon(size, margin);
    assert_eq!(pixels.len(), size * size * 4);
    let (pixels, _) = pixels.as_chunks::<4>();
    pixels.chunks(size).map(<[_]>::to_vec).collect()
}

/// The first and last row with this color.
fn span(rows: &[Vec<[u8; 4]>], color: [u8; 4]) -> (usize, usize) {
    let has = |row: &Vec<[u8; 4]>| row.contains(&color);
    let first = rows.iter().position(has).expect("the color is there");
    (first, rows.iter().rposition(has).unwrap())
}

/// Whether some row below the horizon has more than one color, away from the
/// round corners.
fn has_grid(rows: &[Vec<[u8; 4]>]) -> bool {
    let size = rows.len();
    let below = &rows[size * 3 / 4..size - 1];
    below.iter().any(|row| {
        let middle = &row[size / 4..size * 3 / 4];
        middle.iter().any(|pixel| *pixel != middle[0])
    })
}

#[test]
fn a_large_icon_has_every_part_in_its_place() {
    let rows = rows(512, 0.0);
    for (x, y) in [(0, 0), (511, 0), (0, 511), (511, 511)] {
        assert_eq!(rows[y][x][3], 0, "corner {x},{y}");
    }
    assert_eq!(rows[12][256], GROUND);
    let (top, bottom) = span(&rows, CYAN);
    let (line, line_end) = span(&rows, ORANGE);
    assert!(top > 50 && bottom < line, "65 in {top}..={bottom}");
    assert!(line > 300 && line_end < 384, "line in {line}..={line_end}");
    assert_eq!(rows[line][4], ORANGE);
    assert_eq!(rows[line][507], ORANGE);
    assert!(has_grid(&rows));
}

#[test]
fn the_characters_are_two_and_glow() {
    let rows = rows(512, 0.0);
    let (top, bottom) = span(&rows, CYAN);
    let middle = &rows[usize::midpoint(top, bottom)];
    let left = middle[..256].iter().filter(|p| **p == CYAN).count();
    let right = middle[256..].iter().filter(|p| **p == CYAN).count();
    assert!(left > 20 && right > 20, "{left} and {right}");
    // Above the first character it gets darker away from the stroke.
    let x = rows[top].iter().position(|p| *p == CYAN).unwrap();
    let green: Vec<u8> = (0..top).map(|y| rows[y][x][1]).collect();
    assert!(green.is_sorted());
    assert!(green[top - 6] > GROUND[1] && green[top - 6] < CYAN[1]);
}

#[test]
fn a_small_icon_has_no_grid() {
    let small = rows(32, 0.0);
    let (_, bottom) = span(&small, CYAN);
    let (line, _) = span(&small, ORANGE);
    assert!(bottom < line);
    assert!(!has_grid(&small));
    assert!(!has_grid(&rows(63, 0.0)));
    assert!(has_grid(&rows(64, 0.0)));
}

#[test]
fn a_margin_is_transparent() {
    let rows = rows(100, 0.1);
    for (y, row) in rows.iter().enumerate() {
        for (x, pixel) in row.iter().enumerate() {
            let outside = !(10..90).contains(&x) || !(10..90).contains(&y);
            assert!(!outside || pixel[3] == 0, "{x},{y}");
        }
    }
    assert_eq!(rows[12][50], GROUND);
}

#[test]
fn every_size_has_the_characters_and_the_line() {
    for size in (16..=128).chain([1024]) {
        let rows = rows(size, 0.0);
        assert!(span(&rows, CYAN).1 < span(&rows, ORANGE).0, "{size}");
    }
}
