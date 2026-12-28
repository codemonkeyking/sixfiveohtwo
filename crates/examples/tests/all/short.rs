//! The code that mcc writes for what programs do most (ADR 0173).

use six_examples::Workshop;

/// What mcc writes for a body of f, which has the locals and globals below.
fn code(body: &str) -> String {
    let source = format!(
        "char gb; int gw;\n\
         int f(int w, unsigned char b) {{ {body} return 7; }}\n\
         int main(void) {{ return f(1, 2); }}\n"
    );
    let workshop = Workshop::with_source(&source).build("");
    let text = workshop.root.read("bin/.prog.asm");
    let start = text.find("\nF_f:").expect("the function f");
    let end = text[start..].find("\nF_main:").expect("main after it");
    text[start..start + end].to_string()
}

fn assert_code(body: &str, has: &[&str], not: &[&str]) {
    let code = code(body);
    for part in has {
        assert!(code.contains(part), "{body}: no {part:?} in\n{code}");
    }
    for part in not {
        assert!(!code.contains(part), "{body}: {part:?} in\n{code}");
    }
}

#[test]
fn a_test_uses_the_flags_there_are() {
    let load = "ORA MCACH";
    assert_code("if (w < 5) { gw = 9; }", &["JSR MCLTC\n  JEQ"], &[load]);
    assert_code("if (!(w < 5)) { gw = 9; }", &["JSR MCLTC\n  JNE"], &[load]);
    assert_code("if (w == gw) { gw = 9; }", &["JSR MCEQD\n  JEQ"], &[load]);
    assert_code("if (w == 0) { gw = 9; }", &["ORA MCACH\n  JNE"], &["MCEQ"]);
    assert_code("if (b) { gw = 9; }", &["LDA (MCFP),Y\n  JEQ"], &[load]);
    assert_code("if (gb) { gw = 9; }", &["LDA GV_gb+0\n  JEQ"], &[load]);
    assert_code(
        "if (!gw) { gb = 9; }",
        &["LDA GV_gw+0\n  ORA GV_gw+1\n  JNE"],
        &[load],
    );
    // Both ways to L have the value of the test in MCAC.
    assert_code("gw = w < 5 || b;", &["JSR MCLTC\n  JNE"], &[]);
}

#[test]
fn a_small_constant_is_short() {
    assert_code("gw = w ? 5 : 300;", &["LDA #$05\n  JSR MCKB"], &[]);
    assert_code("return 0;", &["JSR MCKZ"], &["STA MCACH"]);
    assert_code(
        "gw = 0;",
        &["LDA #$00\n  STA GV_gw+0\n  STA GV_gw+1"],
        &["MCAC"],
    );
}

#[test]
fn a_global_is_an_operand() {
    assert_code("w = w - gw;", &["JSR MCMVA\n  JSR MCSUBD"], &["MCPUSH"]);
    assert_code("w = w + gw;", &["LDX GV_gw+1\n  JSR MCADAX"], &["MCPUSH"]);
    assert_code("w = w & gb;", &["LDX #$00\n  JSR MCMVA"], &["MCPUSH"]);
}

/// A switch on small numbers looks at one byte once.
#[test]
fn a_case_is_a_compare_and_a_branch() {
    assert_code(
        "switch (w) { case 3: gw = 1; break; case 200: gw = 2; }",
        &["LDA MCAC\n  CMP #$03\n  JEQ", "  CMP #$C8\n  JEQ"],
        &["K_"],
    );
    assert_code(
        "switch (w) { case 300: gw = 1; }",
        &["CMP #$2C\n  BNE K_"],
        &[],
    );
}

/// Tables and strings have 32 values on a line, as asm reads line by line.
#[test]
fn a_line_has_many_values() {
    let source = "char t[40] = {1, 2, 255}; int w[2] = {258, 3};\n\
                  char* p = \"ab\"; struct { char c; char* s; } r = {7, \"\"};\n\
                  int main(void) { return t[2] + w[1] + *p + r.c; }\n";
    let workshop = Workshop::with_source(source).build("");
    let text = workshop.root.read("bin/.prog.asm");
    let zeros = |n| ",$00".repeat(n);
    let first = format!("GV_t:\n  .byte $01,$02,$FF{}\n", zeros(29));
    let second = format!("  .byte $00{}\nGV_w:\n", zeros(7));
    for part in [
        &first,
        &second,
        "GV_w:\n  .byte $02,$01,$03,$00\n",
        "GV_r:\n  .byte $07\n  .byte <S_",
        ":\n  .byte $61,$62,$00\n",
    ] {
        assert!(text.contains(part), "no {part:?} in\n{text}");
    }
}
