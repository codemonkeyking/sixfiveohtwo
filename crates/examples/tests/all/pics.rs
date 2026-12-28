//! Pictures that are drawn at once, pics.h, and polygons and strokes from tables,
//! shape.h (ADR 0180).

use six_examples::*;

/// Runs a program that draws on page 1 with the library and on page 2 without, and
/// compares the pages.
#[track_caller]
fn assert_same(functions: &str, new: &str, old: &str) {
    let source = format!(
        "#include <six.h>\n#include <pics.h>\n#include <shape.h>\n{functions}
         int main(void) {{ unsigned char i;
           for (i = 2; i < 4; ++i) {{ BANKSEL = i; k_disc(100, 60, 50, 9); k_frect(200, 100, 319, 199, 8); }}
           BANKSEL = 2; {{ {new} }}
           BANKSEL = 3; {{ {old} }} return 0; }}"
    );
    let image = Workshop::with_source(&source).build("").image();
    let mut show = Show::image(&image, EVENING, Disc::default());
    show.finish();
    let differ = (0..64000).find(|&at| show.page()[at] != show.page_2()[at]);
    assert_eq!(differ.map(|at| (at % 320, at / 320)), None, "{new}");
    let blank = show.page().iter().filter(|&&c| c == 5 || c >= 0x30).count();
    assert!(blank > 0, "nothing was drawn");
}

/// A picture without symmetry and with see-through pixels.
const ART: &str = "static unsigned char art[128];
    static void make(void) { unsigned char i; for (i = 0; i < 128; ++i) { art[i] = i * 7 ^ i >> 2; } }\n";

#[test]
fn a_picture_is_that_of_a_sprite() {
    let places = [
        (20, 30),
        (0, 0),
        (304, 184),
        (255, 100),
        (256, 101),
        (240, 7),
    ];
    let draw = |put: &dyn Fn(usize, i32, i32) -> String| -> String {
        let each = places.iter().enumerate();
        each.map(|(i, &(x, y))| put(i & 3, x, y)).collect()
    };
    assert_same(
        ART,
        &format!(
            "make(); for (i = 0; i < 4; ++i) {{ pic_load(i, art, 0x30 + 0x10 * i + i); }} {}",
            draw(&|i, x, y| format!("pic_put({i}, {x}, {y});"))
        ),
        &format!(
            "k_sprput(3, art); {}",
            draw(&|i, x, y| format!("k_sprdraw(3, {x}, {y}, {});", 0x30 + 0x11 * i))
        ),
    );
}

#[test]
fn a_picture_is_cut_at_the_edges() {
    let places = [
        (-5, 30),
        (-15, 60),
        (310, 90),
        (319, 120),
        (50, -3),
        (80, -15),
        (110, 190),
        (140, 199),
        (-7, -9),
        (312, 195),
        (-16, 20),
        (320, 20),
        (20, -16),
        (20, 200),
        (-200, 5),
        (5, -200),
        (600, 5),
        (5, 600),
        (-1, 199),
    ];
    let each = |f: &dyn Fn(i32, i32) -> String| -> String {
        places.iter().map(|&(x, y)| f(x, y)).collect()
    };
    assert_same(
        ART,
        &format!(
            "make(); pic_load(9, art, 0x40); {}",
            each(&|x, y| format!("pic_put(9, {x}, {y});"))
        ),
        &format!(
            "k_sprput(3, art); {}",
            each(&|x, y| {
                // k_sprdraw takes one byte of y, so far away is left to it by hand
                if (-16..200).contains(&y) {
                    format!("k_sprdraw(3, {x}, {y}, 0x40);")
                } else {
                    String::new()
                }
            })
        ),
    );
}

#[test]
fn a_row_can_be_as_tall_as_it_likes() {
    let functions = format!("{ART}static void row(int x, int y, unsigned char n) {{
        unsigned char j; int c;
        for (j = 0; j < 16; ++j) {{
            c = art[j >> 1]; c = j & 1 ? c & 15 : c >> 4;
            if (c && x + j >= 0 && x + j < 320) {{ k_frect(x + j, y < 0 ? 0 : y, x + j, y + n - 1, 0x40 + c); }}
        }} }}\n");
    let calls = |f: &str| {
        format!(
            "{f}30, 20, 50); {f}-4, 100, 30); {f}312, -10, 40); {f}200, 180, 60); {f}100, 90, 1);"
        )
    };
    assert_same(
        &functions,
        &format!(
            "make(); art[3] = 0x10; pic_load(0, art, 0x40); {}",
            calls("pic_tall(0, ")
        ),
        &calls("row("),
    );
}

const SHAPE: &str =
    "static const signed char s[] = { -22, -22, -8, -26, 6, -4, 2, 14, -14, 12, -18, -4 };\n";

#[test]
fn a_shape_is_a_polygon_at_a_place() {
    assert_same(
        SHAPE,
        "shape_fill(s, 6, 100, 80, 5); shape_fill(s, 6, 300, 190, 6); shape_fill(s, 0, 9, 9, 6);",
        "static int p[12]; for (i = 0; i < 12; i += 2) { p[i] = s[i] + 100; p[i + 1] = s[i + 1] + 80; }
         k_fpoly(p, 6, 5); for (i = 0; i < 12; i += 2) { p[i] += 200; p[i + 1] += 110; } k_fpoly(p, 6, 6);",
    );
}

#[test]
fn a_shape_has_a_size() {
    assert_same(
        SHAPE,
        "shape_size(32); shape_fill(s, 6, 100, 80, 5); shape_size(-24); shape_fill(s, 6, 230, 110, 6);
         shape_size(5); shape_fill(s, 6, 30, 30, 6);",
        "static int p[12]; for (i = 0; i < 12; i += 2) { p[i] = 2 * s[i] + 100; p[i + 1] = 2 * s[i + 1] + 80; }
         k_fpoly(p, 6, 5); for (i = 0; i < 12; i += 2) { p[i] = -3 * s[i] / 2 + 230; p[i + 1] = -3 * s[i + 1] / 2 + 110; }
         k_fpoly(p, 6, 6); for (i = 0; i < 12; i += 2) { p[i] = 5 * s[i] / 16 + 30; p[i + 1] = 5 * s[i + 1] / 16 + 30; }
         k_fpoly(p, 6, 6);",
    );
}

/// The brush that lunar had.
const LINE: &str = "static const unsigned char c[] = { 6, 1, 7, 2,  2, 4, 11, 4,  9, 16, 11, 19,  21, 2, 15, 4,
      15, 14, 13, 22,  7, 10, 7, 23,  7, 23, 7, 10,  20, 5, 12, 5,  5, 16, 2, 20,  3, 3, 3, 3, 255 };
    static void line(int x0, int y0, int x1, int y1, unsigned char color) {
      static int p[8];
      if (x0 == x1 || y0 == y1) { k_frect(x0 - 1, y0 - 1, x1 + 1, y1 + 1, color); return; }
      p[0] = p[6] = x0; p[1] = p[7] = y0; p[2] = p[4] = x1; p[3] = p[5] = y1;
      if ((x1 > x0 ? x1 - x0 : x0 - x1) > (y1 > y0 ? y1 - y0 : y0 - y1)) { --p[1]; --p[3]; ++p[5]; ++p[7]; }
      else { --p[0]; --p[2]; ++p[4]; ++p[6]; }
      k_fpoly(p, 4, color); }\n";

#[test]
fn strokes_are_three_pixels_wide() {
    assert_same(
        LINE,
        "const unsigned char* p = c; while (p) { p = shape_stroke(p, 60, 70, 5); }
         shape_size(32); for (p = c; p; p = shape_stroke(p, 250, 120, 6)) { }",
        "const unsigned char* p;
         for (p = c; *p != 255; p += 4) {
           if (p[0] == p[2] && p[1] > p[3]) { line(60 + p[0], 70 + p[3], 60 + p[0], 70 + p[1], 5); }
           else if (p[1] == p[3] && p[0] > p[2]) { line(60 + p[2], 70 + p[1], 60 + p[0], 70 + p[1], 5); }
           else { line(60 + p[0], 70 + p[1], 60 + p[2], 70 + p[3], 5); } }
         for (p = c; *p != 255; p += 4) {
           if (p[0] == p[2] && p[1] > p[3]) { line(250 + 2 * p[0], 120 + 2 * p[3], 250 + 2 * p[0], 120 + 2 * p[1], 6); }
           else if (p[1] == p[3] && p[0] > p[2]) { line(250 + 2 * p[2], 120 + 2 * p[1], 250 + 2 * p[0], 120 + 2 * p[1], 6); }
           else { line(250 + 2 * p[0], 120 + 2 * p[1], 250 + 2 * p[2], 120 + 2 * p[3], 6); } }",
    );
}
