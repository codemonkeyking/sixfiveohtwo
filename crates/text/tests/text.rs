use go65_text::*;

fn bank() -> Box<Bank> {
    Box::new([0; 0x10000])
}

#[test]
fn colors_pack_into_nibbles() {
    assert_eq!(pack_color(0xa, 0x5), Ok(0xa5));
    for (fg, bg, text) in [
        (-1, 0, "invalid text foreground: -1"),
        (16, 0, "invalid text foreground: 16"),
        (0, 16, "invalid text background: 16"),
    ] {
        assert_eq!(pack_color(fg, bg).unwrap_err().to_string(), text);
    }
}

#[test]
fn cell_addresses() {
    assert_eq!(glyph_address(1, 2), Ok(TEXT_BASE + TEXT_COLUMNS + 2));
    assert_eq!(color_address(23, 79), Ok(COLOR_BASE + TEXT_CELLS - 1));
    for (row, col, text) in [
        (-1, 0, "invalid text row: -1"),
        (24, 0, "invalid text row: 24"),
        (0, -1, "invalid text column: -1"),
        (0, 80, "invalid text column: 80"),
    ] {
        assert_eq!(glyph_address(row, col).unwrap_err().to_string(), text);
        assert_eq!(color_address(row, col).unwrap_err().to_string(), text);
    }
}

#[test]
fn a_cell_has_a_glyph_and_a_color() {
    let mut b = bank();
    write_cell(&mut b, 2, 3, b'Q', 0x1f).unwrap();
    let at = 2 * TEXT_COLUMNS + 3;
    assert_eq!((b[TEXT_BASE + at], b[COLOR_BASE + at]), (b'Q', 0x1f));
    assert_eq!(write_cell(&mut b, 24, 0, b'x', 0), Err(Error::Row(24)));
    assert_eq!(write_cell(&mut b, 0, 80, b'x', 0), Err(Error::Column(80)));
}

#[test]
fn a_string_wraps_and_checks_its_arguments() {
    let mut b = bank();
    write_string(&mut b, 0, 78, b"abcd", 2, 1).unwrap();
    assert_eq!(b[TEXT_BASE + 78], b'a');
    assert_eq!(b[TEXT_BASE + TEXT_COLUMNS], b'c');
    assert_eq!(b[COLOR_BASE + TEXT_COLUMNS + 1], 0x21);
    for (row, col, fg, want) in [
        (0, 80, 1, Error::Column(80)),
        (99, 0, 1, Error::Row(99)),
        (0, 0, 16, Error::Foreground(16)),
    ] {
        assert_eq!(write_string(&mut b, row, col, b"x", fg, 0), Err(want));
    }
}

#[test]
fn a_string_past_the_last_cell_is_not_written() {
    let mut b = bank();
    let err = write_string(&mut b, 23, 79, b"ab", 1, 0).unwrap_err();
    assert_eq!(
        err.to_string(),
        "text of 2 bytes does not fit from row 23, column 79"
    );
    assert_eq!(b[TEXT_BASE + TEXT_CELLS - 1], 0);
    write_string(&mut b, 23, 79, b"a", 1, 0).unwrap();
}

#[test]
fn palette_defaults_and_gray_ramp() {
    let mut b = bank();
    init_palette(&mut b);
    for (slot, want) in [
        (0, [0, 0, 0, 255]),
        (15, [255, 255, 255, 255]),
        (16, [16, 16, 16, 255]),
        (128, [128, 128, 128, 255]),
        (255, [255, 255, 255, 255]),
    ] {
        assert_eq!(read_palette(&b, slot), Ok(want));
    }
    for slot in [-1, 256] {
        assert_eq!(read_palette(&b, slot), Err(Error::Palette(slot)));
    }
    assert_eq!(Error::Palette(256).to_string(), "invalid text palette: 256");
    assert_eq!(b[PALETTE_BASE - 1], 0);
    assert_eq!(b[PALETTE_BASE + PALETTE_BYTES], 0);
}

#[test]
fn the_font_is_in_its_place_with_the_left_pixel_in_bit_7() {
    let mut b = bank();
    init_font(&mut b);
    let at = |c: u8| FONT_BASE + usize::from(c - FONT_FIRST) * FONT_ROWS;
    let want = [0x30, 0x78, 0xcc, 0xcc, 0xfc, 0xcc, 0xcc, 0x00];
    assert_eq!(b[at(b'A')..][..8], want);
    for c in 0x20..=0x7f {
        assert_eq!(b[at(c)..][..8], glyph(c), "{c:02X}");
        let blank = glyph(c) == [0; 8];
        assert_eq!(blank, c == 0x20 || c == 0x7f, "{c:02X}");
    }
    b[FONT_BASE..FONT_BASE + FONT_BYTES].fill(0);
    assert!(b.iter().all(|&v| v == 0));
}

#[test]
fn characters_without_a_glyph_are_blank() {
    for c in [0x00, 0x1f, 0x7f, 0xff] {
        assert_eq!(glyph(c), [0; 8]);
    }
}
