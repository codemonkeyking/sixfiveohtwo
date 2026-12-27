//! What the window shows, without one.
use six_display::{Image, format_cells};
use six_text::{Bank, COLOR_BASE, PALETTE_BASE, TEXT_BASE, init_palette, slot_color};
use six_window::{Canvas, Picture, place};

fn bank() -> Box<Bank> {
    let mut bank: Box<Bank> = vec![0; 0x10000].try_into().unwrap();
    init_palette(&mut bank);
    bank
}

fn rgb([r, g, b, _]: [u8; 4]) -> u32 {
    u32::from_be_bytes([0, r, g, b])
}

fn draw(picture: &Picture, width: usize, height: usize) -> Vec<u32> {
    // What was there before does not show.
    let mut out = vec![0x0012_3456; width * height];
    Canvas::new().unwrap().draw(Some(picture), width, &mut out);
    out
}

/// The pixels of one cell, row by row.
fn cell(out: &[u32], width: usize, (x, y): (usize, usize), size: usize) -> Vec<u32> {
    let rows = (y..y + size * 2).flat_map(|y| &out[y * width + x..y * width + x + size]);
    rows.copied().collect()
}

#[test]
fn a_cell_shows_its_character_in_its_colors() {
    let mut b = bank();
    b[TEXT_BASE] = b'A';
    b[COLOR_BASE] = 0x17;
    b[TEXT_BASE + 81] = b'A';
    b[COLOR_BASE + 81] = 0x17;
    let (ink, paper) = (rgb(slot_color(&b, 1)), rgb(slot_color(&b, 7)));
    let page = Picture::Text(format_cells(&b));
    let at_one = draw(&page, 640, 400);
    let at_two = draw(&page, 1280, 800);
    // Eight points of black are above the page.
    assert!(at_two[..16 * 1280].iter().all(|&p| p == 0));
    for (out, width, size) in [(&at_one, 640, 8), (&at_two, 1280, 16)] {
        let first = cell(out, width, (0, size), size);
        let inked = first.iter().filter(|&&p| p != paper).count();
        let bare = first.iter().filter(|&&p| p == paper).count();
        assert!(inked > size && bare > size * size / 2, "{inked} {bare}");
        assert_eq!(first, cell(out, width, (size, size * 3), size));
    }
    assert!(at_two.contains(&ink));
    // Drawn at twice the size, not enlarged.
    let large = cell(&at_two, 1280, (0, 16), 16);
    let enlarged = (0..16 * 32).all(|i| {
        let (x, y) = (i % 16, i / 16);
        large[i] == large[y / 2 * 2 * 16 + x / 2 * 2]
    });
    assert!(!enlarged);
}

#[test]
fn every_character_is_different_and_the_space_is_empty() {
    let mut b = bank();
    for ch in b' '..=b'~' {
        let at = usize::from(ch - b' ');
        b[TEXT_BASE + at] = ch;
        b[COLOR_BASE + at] = 0x10;
    }
    let paper = rgb(slot_color(&b, 0));
    let out = draw(&Picture::Text(format_cells(&b)), 1280, 800);
    let glyph = |i: usize| cell(&out, 1280, (i % 80 * 16, 16 + i / 80 * 32), 16);
    assert!(glyph(0).iter().all(|&p| p == paper));
    for i in 0..95 {
        for other in 0..i {
            assert_ne!(glyph(i), glyph(other), "{i} and {other}");
        }
    }
}

#[test]
fn a_color_without_alpha_is_opaque() {
    let mut b = bank();
    b[TEXT_BASE] = b' ';
    b[COLOR_BASE] = 0x12;
    b[PALETTE_BASE + 8..PALETTE_BASE + 12].copy_from_slice(&[10, 20, 30, 0]);
    let mut page = |alpha| {
        b[PALETTE_BASE + 11] = alpha;
        draw(&Picture::Text(format_cells(&b)), 640, 400)[8 * 640]
    };
    assert_eq!(page(0), 0x000a_141e);
    assert_eq!(page(255), 0x000a_141e);
    assert_eq!(page(128), 0x0005_0a0f);
}

/// A bitmap of 4×2 pixels, all different.
fn small() -> (Picture, Vec<u32>) {
    let colors: Vec<[u8; 4]> = (1..=8).map(|n| [n, n * 2, n * 3, 255]).collect();
    let image = Image {
        width: 4,
        height: 2,
        rgba: colors.concat(),
    };
    (
        Picture::Bitmap(image),
        colors.into_iter().map(rgb).collect(),
    )
}

#[test]
fn a_bitmap_is_enlarged_and_centered() {
    let (picture, p) = small();
    let same = draw(&picture, 4, 2);
    assert_eq!(same, p);
    // Twice as large in a window that is too wide, and in one too high.
    let row = |i: usize| {
        [
            p[i],
            p[i],
            p[i + 1],
            p[i + 1],
            p[i + 2],
            p[i + 2],
            p[i + 3],
            p[i + 3],
        ]
    };
    let rows = [row(0), row(0), row(4), row(4)];
    let wide = rows.map(|r| [&[0][..], &r, &[0]].concat()).concat();
    assert_eq!(draw(&picture, 10, 4), wide);
    let high = [vec![0; 8], rows.concat(), vec![0; 8]].concat();
    assert_eq!(draw(&picture, 8, 6), high);
}

#[test]
fn a_window_too_small_or_empty_is_black() {
    let page = Picture::Text(format_cells(&bank()));
    let (bitmap, _) = small();
    for (picture, width, height) in [
        (&page, 79, 400),
        (&page, 640, 47),
        (&page, 0, 0),
        (&bitmap, 0, 0),
        (&bitmap, 1, 1),
    ] {
        let out = draw(picture, width, height);
        assert!(out.iter().all(|&p| p == 0), "{width}×{height}");
    }
    let mut out = [7; 6];
    Canvas::new().unwrap().draw(None, 3, &mut out);
    assert_eq!(out, [0; 6]);
    // The smallest page has one pixel for the width of a character.
    draw(&page, 80, 48);
}

#[test]
fn a_point_of_the_window_is_a_place_in_the_picture() {
    let page = Picture::Text(format_cells(&bank()));
    let image = Picture::Bitmap(Image {
        width: 320,
        height: 200,
        rgba: vec![0; 320 * 200 * 4],
    });
    let empty = Picture::Bitmap(Image {
        width: 0,
        height: 0,
        rgba: Vec::new(),
    });
    let size = (640, 400);
    for (picture, size, at, want) in [
        // Eight points of black are above the page.
        (&page, size, (0.0, 8.0), Some((0.0, 0.0))),
        (&page, size, (320.0, 200.0), Some((0.5, 0.5))),
        (&page, size, (0.0, 7.9), None),
        (&page, size, (0.0, 392.0), None),
        (&page, size, (640.0, 200.0), None),
        (&image, size, (320.0, 0.0), Some((0.5, 0.0))),
        // Black on both sides, and above and below.
        (&image, (840, 400), (100.0, 100.0), Some((0.0, 0.25))),
        (&image, (840, 400), (99.0, 100.0), None),
        (&image, (640, 600), (0.0, 100.0), Some((0.0, 0.0))),
        (&image, (640, 600), (0.0, 501.0), None),
        (&image, size, (-1.0, 5.0), None),
        (&empty, size, (1.0, 1.0), None),
        (&page, (0, 0), (0.0, 0.0), None),
    ] {
        assert_eq!(place(picture, size, at), want, "{size:?} {at:?}");
    }
}
