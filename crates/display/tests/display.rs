use std::cell::RefCell;
use std::rc::Rc;

use go65_display::*;
use go65_text::*;
use go65_video::{MODE_BITMAP, MODE_TEXT};

fn empty() -> Box<Bank> {
    Box::new([0; 0x10000])
}

fn bank() -> Box<Bank> {
    let mut b = empty();
    init_palette(&mut b);
    b
}

fn set(b: &mut Bank, slot: usize, color: [u8; 4]) {
    b[PALETTE_BASE + slot * 4..][..4].copy_from_slice(&color);
}

#[test]
fn cells_have_palette_colors() {
    let mut b = bank();
    (b[TEXT_BASE], b[COLOR_BASE]) = (b'A', 0x17);
    let page = format_cells(&b);
    assert_eq!((page.len(), page[0].len()), (24, 80));
    let (fg, bg) = (slot_color(&b, 1), slot_color(&b, 7));
    assert_eq!(page[0][0], Cell { ch: b'A', fg, bg });
    assert_eq!(page[23][79].ch, b'.');
}

#[test]
fn text_formats() {
    let mut b = bank();
    b[TEXT_BASE..][..8].copy_from_slice(b"hi \x00x\x01  ");
    b[COLOR_BASE] = 0x17;
    let glyphs = format_glyph_page(&b);
    assert_eq!(glyphs.lines().count(), 24);
    assert!(glyphs.starts_with("hi .x.  ....") && !glyphs.contains('\x1b'));
    let plain = format_plain_page(&b);
    let lines: Vec<&str> = plain.split('\n').collect();
    assert_eq!((lines.len(), lines[0], lines[1]), (24, "hi  x.", ""));
    let color = format_text_page(&b);
    assert!(color.starts_with("\x1b[38;2;152;40;40;48;2;170;170;170mh"));
    assert_eq!(color.matches("\x1b[0m").count(), 24);
    assert_eq!(CLEAR_TERMINAL, "\x1b[2J\x1b[H");
}

#[test]
fn pages_blend_by_alpha() {
    let blue = [0, 0, 200, 255];
    for (name, top, under, want) in [
        ("opaque", [200, 100, 0, 255], Some(blue), [200, 100, 0, 255]),
        ("half", [200, 100, 0, 128], Some(blue), [100, 50, 100, 255]),
        ("alpha 0", [200, 100, 0, 0], Some(blue), [0, 0, 200, 255]),
        (
            "over black",
            [200, 100, 0, 0],
            Some([200, 200, 200, 128]),
            [100, 100, 100, 255],
        ),
        ("no other page", [200, 100, 0, 128], None, [100, 50, 0, 255]),
    ] {
        let mut b = bank();
        set(&mut b, 5, top);
        set(&mut b, 6, under.unwrap_or(blue));
        let (mut shown, mut other) = (empty(), empty());
        (shown[0], other[0]) = (5, 6);
        let picture = format_bitmap(&b, Some(&shown), under.map(|_| &*other));
        assert_eq!(picture.pixel(0, 0), want, "{name}");
    }
}

#[test]
fn no_shown_page_is_transparent() {
    let picture = format_bitmap(&bank(), None, None);
    assert_eq!((picture.width, picture.height), (320, 200));
    assert!(picture.rgba.iter().all(|&v| v == 0));
}

#[test]
fn a_text_snapshot_uses_the_font_with_doubled_rows() {
    let mut b = bank();
    (b[TEXT_BASE], b[COLOR_BASE]) = (b'A', 0x17);
    // Not printable, so a dot; and its alpha of 0 is drawn opaque.
    (b[TEXT_BASE + 1], b[COLOR_BASE + 1]) = (0x01, 0x20);
    b[PALETTE_BASE + 2 * 4 + 3] = 0;
    let picture = snapshot(MODE_TEXT, &b, None, None);
    assert_eq!((picture.width, picture.height), (640, 384));
    for (column, ch, fg, bg) in [(0, b'A', 1, 7), (1, b'.', 2, 0)] {
        let [fg, bg] = [fg, bg].map(|slot| {
            let [r, g, b, _] = slot_color(&b, slot);
            [r, g, b, 255]
        });
        for y in 0..16 {
            for x in 0..8 {
                let ink = glyph(ch)[y / 2] & (0x80 >> x) != 0;
                let want = if ink { fg } else { bg };
                assert_eq!(picture.pixel(column * 8 + x, y), want, "{ch} {x},{y}");
            }
        }
    }
}

#[test]
fn a_bitmap_snapshot_is_doubled() {
    let b = bank();
    let mut shown = empty();
    shown[0] = 2;
    let picture = snapshot(MODE_BITMAP, &b, Some(&shown), None);
    assert_eq!((picture.width, picture.height), (640, 400));
    let want = slot_color(&b, 2);
    for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        assert_eq!(picture.pixel(x, y), want);
    }
    assert_ne!(picture.pixel(2, 0), want);
    assert_ne!(picture.pixel(0, 2), want);
}

type Painted = (Vec<Vec<Vec<Cell>>>, Vec<Image>);

/// Keeps what a device paints.
#[derive(Clone, Default)]
struct Record(Rc<RefCell<Painted>>);

impl Sink for Record {
    fn paint(&mut self, page: Vec<Vec<Cell>>) {
        self.0.borrow_mut().0.push(page);
    }

    fn paint_bitmap(&mut self, picture: Image) {
        self.0.borrow_mut().1.push(picture);
    }
}

fn screen(mode: u8, text: &Bank) -> Screen<'_> {
    Screen {
        mode,
        text,
        shown: None,
        other: None,
    }
}

#[test]
fn a_device_paints_once_after_a_video_store() {
    let mut b = bank();
    b[TEXT_BASE] = b'A';
    let mut device = Device::default();
    let mut out = Vec::new();
    device.on_store(0x0400, false);
    device.flush(&screen(0, &b), &mut out).unwrap();
    assert!(out.is_empty());
    for (addr, video) in [(0x2400, true), (0x28, false)] {
        device.on_store(addr, video);
        device.flush(&screen(0, &b), &mut out).unwrap();
        let text = String::from_utf8(std::mem::take(&mut out)).unwrap();
        assert!(text.starts_with("\x1b[H\x1b[38") && text.ends_with("\x1b[0m\n"));
        device.flush(&screen(0, &b), &mut out).unwrap();
        assert!(out.is_empty());
    }
}

#[test]
fn a_sink_gets_pages_and_pictures() {
    let mut b = bank();
    b[TEXT_BASE] = b'A';
    let mut shown = empty();
    shown[0] = 2;
    let record = Record::default();
    let mut device = Device::default();
    device.sink = Some(Box::new(record.clone()));
    let mut out = Vec::new();
    device.mark_dirty();
    device.flush(&screen(0, &b), &mut out).unwrap();
    assert_eq!(record.0.borrow().0[0][0][0].ch, b'A');
    // The bitmap mode without a shown bank paints nothing.
    device.mark_dirty();
    device.flush(&screen(1, &b), &mut out).unwrap();
    device.mark_dirty();
    let bitmap = Screen {
        shown: Some(&shown),
        ..screen(1, &b)
    };
    device.flush(&bitmap, &mut out).unwrap();
    let painted = record.0.borrow();
    assert_eq!((painted.0.len(), painted.1.len(), out.len()), (1, 1, 0));
    assert_eq!(painted.1[0].pixel(0, 0), slot_color(&b, 2));
}
