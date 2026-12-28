//! Fast text on the hires pages, text.h (ADR 0179).

use six_examples::*;

const HEAD: &str = "#include <six.h>\n#include <text.h>\n
    static void old(unsigned x, unsigned char y, const char* s, unsigned char color) {
      HCHINK = color; for (; *s; ++s) { k_hchar(x, y, *s); x += 8; } }\n";

/// Runs a program behind HEAD to its end.
fn run(source: &str) -> Show {
    let image = Workshop::with_source(&format!("{HEAD}{source}"))
        .build("")
        .image();
    let mut show = Show::image(&image, EVENING, Disc::default());
    show.finish();
    show
}

/// Draws with text.h on page 1 and with k_hchar on page 2, over the same
/// picture, and compares the pages.
#[track_caller]
fn assert_same(text: &str, old: &str) {
    let show = run(&format!(
        "int main(void) {{ unsigned char i;
           for (i = 2; i < 4; ++i) {{ BANKSEL = i; k_disc(100, 60, 50, 9); k_frect(200, 100, 319, 199, 8); }}
           text_load(); BANKSEL = 2; {text}
           BANKSEL = 3; {old} return 0; }}"
    ));
    let differ = (0..64000).find(|&at| show.page()[at] != show.page_2()[at]);
    assert_eq!(differ.map(|at| (at % 320, at / 320)), None, "{text}");
}

const ALL: &str = "static const char a[] = \" !\\\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFG\";
    static const char b[] = \"HIJKLMNOPQRSTUVWXYZ[\\\\]^_`abcdefghijklmn\";
    static const char c[] = \"opqrstuvwxyz{|}~\\x7f\\x05\\xe9\";\n";

#[test]
fn text_over_a_picture_is_that_of_hchar() {
    let draw = |f: &str| {
        format!("{f}(0, 0, a, 5); {f}(3, 50, b, 6); {f}(101, 120, c, 6); {f}(5, 192, a, 1);")
    };
    assert_same_with(ALL, &draw("text_put"), &draw("old"));
}

#[test]
fn text_on_paper_is_that_of_hchar() {
    let new = "text_paper(7); text_put(0, 0, a, 5); text_put(3, 50, b, 6);
               text_paper(0); text_put(101, 120, c, 6); text_paper(7); text_put(5, 192, a, 0);";
    let old = "HCHFLAG = 0x80; HCHBACK = 7; old(0, 0, a, 5); old(3, 50, b, 6);
               HCHBACK = 0; old(101, 120, c, 6); HCHBACK = 7; old(5, 192, a, 0);";
    assert_same_with(ALL, new, old);
}

/// assert_same with declarations in front.
#[track_caller]
fn assert_same_with(before: &str, new: &str, old: &str) {
    // The function old() cuts a character at the edge, where text_put stops.
    let cut = "k_frect(317, 50, 319, 57, 3); k_frect(317, 192, 319, 199, 3);";
    let new = format!("{{ {before} {new} }} {cut}");
    let old = format!("{{ {before} {old} }} {cut}");
    assert_same(&new, &old);
}

#[test]
fn keys_have_a_color_of_their_own() {
    assert_same(
        "text_keys(4); text_put(16, 8, \"{M}ove, {End}\", 6); text_keys(0); text_put(16, 24, \"{a}\", 6);",
        "old(16, 8, \"M\", 4); old(24, 8, \"ove, \", 6); old(64, 8, \"End\", 4); old(16, 24, \"{a}\", 6);",
    );
    assert_same(
        "text_paper(2); text_keys(4); text_put(16, 8, \"{M}ove{}\", 6);",
        "HCHFLAG = 0x80; HCHBACK = 2; old(16, 8, \"M\", 4); old(24, 8, \"ove\", 6);",
    );
}

#[test]
fn what_does_not_fit_is_left_out() {
    assert_same(
        "text_put(320, 0, \"a\", 6); text_put(313, 0, \"a\", 6); text_put(0, 193, \"a\", 6);",
        "",
    );
    assert_same(
        "text_put(300, 192, \"abcd\", 6);",
        "old(300, 192, \"ab\", 6);",
    );
}

#[test]
fn a_width_is_that_of_what_shows() {
    let show = run(
        "int main(void) { unsigned a = text_width(\"12345678901234567890123456789012345\"), b;
           text_keys(1); b = text_width(\"{a}b\");
           SNDPER = a; SNDPER2 = b; return 0; }",
    );
    let mut show = show;
    let mut word = |at: u16| u16::from_le_bytes([show.load(at), show.load(at + 1)]);
    assert_eq!([word(0x902), word(0x912)], [280, 16]);
}

/// A line of 40 characters takes less than a third of a tick, where k_hchar
/// takes five ticks.
#[test]
fn a_line_is_fast() {
    let mut show = run(
        "int main(void) { static const char s[] = \"1234567890123456789012345678901234567890\";
           TMRPER = 1; text_load(); text_paper(1);
           TMRCTL = TMRRUN; text_put(0, 0, s, 2); TMRCTL = 0; SNDPER = TMRCNT + (TMRCNTH << 8);
           return 0; }",
    );
    let took = u16::from_le_bytes([show.load(0x902), show.load(0x903)]);
    assert!((1000..5600).contains(&took), "{took} cycles");
}
