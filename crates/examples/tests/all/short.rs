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

/// What mcc writes for a body of f with bytes, words and tables (ADR 0203).
fn fast(body: &str) -> String {
    let source = format!(
        "unsigned char ga, gb, gt[200]; int gw; int gi[128];\n\
         struct s {{ char a; int n; }};\n\
         int f(unsigned char a, unsigned char b, register char* p, register int i) {{\n\
         unsigned char c = 0; int n = 0; register unsigned char r = 1;\n\
         register unsigned u = 2; register struct s* q = 0;\n\
         here: {body}\n return n + c + r + u + i + p[0] + q->a; }}\n\
         int main(void) {{ return 0; }}\n"
    );
    let workshop = Workshop::with_source(&source).build("");
    let text = workshop.root.read("bin/.prog.asm");
    let start = text.find("\nL_0:\n").expect("the label here") + 5;
    let end = text[start..].find("\nE_f:").unwrap();
    text[start..start + end].to_string()
}

/// The statement alone, without the return behind it.
fn assert_fast(body: &str, has: &[&str], not: &[&str]) {
    let all = fast(body);
    let rest = fast("");
    let code = all.strip_suffix(&rest[1..]).unwrap_or(&all);
    for part in has {
        assert!(code.contains(part), "{body}: no {part:?} in\n{code}");
    }
    for part in not {
        assert!(!code.contains(part), "{body}: {part:?} in\n{code}");
    }
}

#[test]
fn bytes_are_worked_on_in_place() {
    for op in ["+", "-", "&", "|", "^"] {
        for (left, right) in [("a", "b"), ("ga", "gb"), ("r", "ga"), ("a", "7")] {
            assert_fast(&format!("c = {left} {op} {right};"), &["STA"], &["JSR"]);
        }
    }
    assert_fast("c = r >> 4;", &["LSR A"], &["JSR"]);
}

#[test]
fn a_test_of_bytes_is_a_compare() {
    for op in ["==", "!=", "<", "<=", ">", ">="] {
        for (left, right) in [("a", "b"), ("ga", "200"), ("r", "a"), ("200", "a")] {
            let body = format!("if ({left} {op} {right}) {{ ga = 9; }}");
            assert_fast(&body, &["CMP"], &["JSR"]);
        }
    }
    assert_fast("while (c < 200) { ++ga; }", &["CMP #$C8"], &["JSR"]);
    assert_fast(
        "if (a < 5 && gb > 3 || !(r == 2)) { ga = 9; }",
        &[],
        &["JSR"],
    );
}

#[test]
fn a_variable_is_counted_in_place() {
    for (body, how) in [
        ("++ga;", "INC GV_ga"),
        ("ga--;", "DEC GV_ga"),
        ("gw += 1;", "INC GV_gw"),
        ("--gw;", "DEC GV_gw"),
        ("r++;", "INC $6"),
        ("i -= 1;", "DEC $6"),
        ("p++;", "INC $6"),
    ] {
        assert_fast(body, &[how], &["JSR"]);
    }
    // A device would see both stores of an INC.
    let device = "++*(unsigned char*)0x0900;";
    assert_fast(device, &["LDA $0900", "STA $0900"], &["INC"]);
}

#[test]
fn a_byte_is_an_index() {
    assert_fast("c += gt[a];", &["LDA GV_gt+0,Y"], &["JSR"]);
    assert_fast("c = gt[r];", &["LDA GV_gt+0,Y"], &["JSR"]);
    assert_fast("gt[a] = c;", &["STA GV_gt+0,Y"], &["JSR"]);
    assert_fast("gt[r] = 7;", &["STA GV_gt+0,Y"], &["JSR"]);
    assert_fast(
        "gi[r] = i;",
        &["STA GV_gi+0,Y", "STA GV_gi+1,Y"],
        &["MCADAX"],
    );
    assert_fast("i = gi[r];", &["GV_gi+0,Y", "GV_gi+1,Y"], &["MCADAX"]);
    assert_fast("c = p[r];", &["LDA ($6"], &["JSR"]);
    assert_fast("i = gi[i];", &["(MCT0),Y"], &["JSR"]);
    assert_fast("gi[i] = u;", &["(MCT0),Y"], &["JSR"]);
    assert_fast("p[a] = c;", &["STA ($6"], &["JSR"]);
}

#[test]
fn a_register_word_is_worked_on_in_place() {
    for op in ["==", "!=", "<", "<=", ">", ">="] {
        for (left, right) in [
            ("i", "5"),
            ("i", "1000"),
            ("u", "7"),
            ("u", "u"),
            ("i", "i"),
        ] {
            let body = format!("if ({left} {op} {right}) {{ ga = 9; }}");
            assert_fast(&body, &[], &["JSR"]);
        }
    }
    assert_fast("i = i + 300;", &["ADC #$2C"], &["JSR"]);
    assert_fast("u -= i;", &["SBC $6"], &["JSR"]);
    assert_fast("c = *p++;", &["LDA ($6", "INC $6"], &["JSR"]);
    assert_fast("*p++ = c;", &["STA ($6", "INC $6"], &["JSR"]);
    assert_fast("q->n = i;", &["LDY #$01", "STA ($6"], &["JSR"]);
    assert_fast("c = q->a;", &["LDA ($6"], &["JSR"]);
}
