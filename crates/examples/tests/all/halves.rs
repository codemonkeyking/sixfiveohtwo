//! The two halves of the mini-C compiler and the intermediate form between them
//! (ADR 0206).

use std::fs;

use six_examples::{Workshop, print_form, record_names, repository};

use crate::chain::ECHO;

/// Uses every record of the form, and prints a line for each group.
const ALL: &str = r#"#include <stdio.h>
#include <string.h>
struct pair { char a; int b; };
struct big { int v[40]; };
typedef int (*binary)(int, int);
static int zeroed;
static int number = 258;
static char text[] = "abc";
static char* words[] = { "one", "two" };
static int* at = &number;
static int padded[5] = { 1, 2 };
static struct pair pairs[2] = { { 'x', 7 }, { 'y', 9 } };
static int add(int a, int b) { return a + b; }
static binary how = add;
static struct pair make(int b) { struct pair p; p.a = 'm'; p.b = b; return p; }
static int fast(register char* s) { register int n = 0; while (*s) { n += *s++ - 'a'; } return n; }
static long wide(long v, unsigned char s) { return (v << s) - 1; }
static int pick(int n)
{
    switch (n) {
    case 1: return 10;
    case 300: return 20;
    default: return 30;
    }
}
static int later(int n) { return ~n; }
int main(void)
{
    int i = 5;
    int row[3] = { 4, 5, 6 };
    struct pair p = pairs[1];
    struct big b;
    int* q = row;
    int* self = &i;
    how = i ? add : 0;
    b.v[39] = 3;
    *self += 4; i -= 1; ++i; i--; i <<= 1;
    printf("%d %d %d %d\n", i, row[i - 14], p.b, b.v[39]);
    p = pairs[0];
    p.b = 100 - i;
    printf("%c %d %d\n", p.a, p.b, make(i * 3).b);
    q += 2;
    printf("%d %d %d\n", *q, q - row, *(q - 1));
    printf("%d %d %d\n", i > 3 && *q, !i || zeroed, i ? -i : 1);
    do { --i; } while (i > 7);
    printf("%d %d %d %d\n", pick(1), pick(300), pick(i), how(i, 1));
    printf("%s %s %d %d %d\n", words[1], text, *at, padded[1], padded[4]);
    printf("%d %ld %d\n", fast(text), wide(3L, 4), later(i));
    goto end;
    puts("never");
end:
    return 0;
}
"#;

const SAID: &str = "16 6 9 3\nx 84 48\n6 2 5\n1 0 -16\n10 20 30 8\ntwo abc 258 2 0\n3 47 -8\n";

/// The form of a source, as text.
fn form(source: &str, options: &str) -> String {
    let mut w = Workshop::with_source(source);
    w.wants("cpp bin/prog.c > prog.i", "");
    w.wants(&format!("mcc -i {options} prog.i"), "");
    print_form(&fs::read(w.root.join("prog.ir")).unwrap()).unwrap()
}

#[test]
fn every_record_is_written_and_read() {
    let form = form(&format!("#pragma paged\n{ALL}"), "-g");
    let used: Vec<&str> = form.lines().map(|l| l.split(' ').next().unwrap()).collect();
    // An asm of its own is for programs with a file beside them.
    let missing: Vec<_> = record_names()
        .into_iter()
        .filter(|n| !used.contains(n) && *n != "SOURCE")
        .collect();
    assert_eq!(missing, Vec::<&str>::new());
    for options in ["", "-g", "-overlay -segsize 400"] {
        let mut w = Workshop::with_source(ALL).build(options);
        w.wants("./prog", SAID);
    }
}

#[test]
fn a_negative_char_keeps_its_sign() {
    let mut w = Workshop::with_source(
        r#"#include <stdio.h>
static signed char s;
static signed char* p = &s;
static int show(signed char c) { return c; }
int main(void)
{
    int a = (s = -1);
    int b = (*p = -2);
    signed char l;
    int c = (l = -3) + 1;
    printf("%d %d %d %d %d\n", a, b, c, show(-4), (signed char)-5);
    return 0;
}
"#,
    )
    .build("");
    w.wants("./prog", "-1 -2 -2 -4 -5\n");
}

const HELLO: &str = "int main(void) { return 0; }\n";

/// A machine with a source at /hello.c and an old /hello.asm.
fn hello(source: &str) -> Workshop {
    let w = Workshop::with_source(HELLO);
    w.root.write("hello.c", source);
    w.root.write("hello.asm", "old");
    w.root.write("bin/echo.asm", ECHO);
    w
}

fn assembly(w: &Workshop) -> String {
    fs::read_to_string(w.root.join("hello.asm")).unwrap()
}

#[test]
fn mcc_can_stop_at_the_form() {
    let mut w = hello(HELLO);
    w.wants("mcc -i hello.c", "");
    assert!(w.root.exists("hello.ir"));
    assert_eq!(assembly(&w), "old");
    w.wants("mcg65 hello.ir", "");
    assert!(w.root.exists("hello.ir"), "removed without -d");
    let apart = assembly(&w);
    w.wants("mcc hello.c && asm hello.asm", "");
    assert!(!w.root.exists("hello.ir"));
    assert_eq!(assembly(&w), apart);
}

#[test]
fn an_error_leaves_no_form_and_the_old_assembly() {
    let mut w = hello("int main(void)\n{\n    return x;\n}\n");
    w.wants("mcc hello.c", "hello.c:3: undeclared: x\n");
    w.wants("echo $?", "1\n");
    assert!(!w.root.exists("hello.ir"));
    assert_eq!(assembly(&w), "old");
}

#[test]
fn the_second_half_names_the_line_of_an_error() {
    let mut body = "int a;\nstatic void big(void)\n{\n".to_string();
    for _ in 0..900 {
        body += "    a = a * 3 + a;\n";
    }
    let mut w = hello(&(body + "}\nint main(void) { return 0; }\n"));
    let said = w.enter("mcc -overlay hello.c");
    let error = said.lines().nth(1).unwrap();
    assert!(error.starts_with("hello.c:"), "{said}");
    assert!(
        error.ends_with(": function too large for an overlay: big"),
        "{said}"
    );
    w.wants("echo $?", "1\n");
    assert!(!w.root.exists("hello.ir"));
    assert!(!w.root.exists("hello.asm.tmp"));
    assert_eq!(assembly(&w), "old");
}

#[test]
fn a_missing_second_half_is_named() {
    let mut w = hello(HELLO);
    fs::remove_file(w.root.join("bin/mcg65")).unwrap();
    w.wants("mcc hello.c", "mcc: cannot start /bin/mcg65\n");
    w.wants("echo $?", "1\n");
    assert!(!w.root.exists("hello.ir"));
    assert_eq!(assembly(&w), "old");
}

#[test]
fn the_second_half_refuses_what_it_does_not_know() {
    let mut w = hello(HELLO);
    w.wants("mcc -i hello.c", "");
    let form = fs::read(w.root.join("hello.ir")).unwrap();
    let cut = "not a whole intermediate form";
    let mut version = form.clone();
    version[4] += 1;
    let mut record = form.clone();
    record[8] = 255;
    let mut other = form.clone();
    other[0] = b'M';
    for (bytes, error) in [
        (&form[..form.len() - 1], cut),
        (&form[..6], cut),
        (&[], cut),
        (
            &version,
            "an intermediate form of another version or for other sizes",
        ),
        (&record, cut),
        (&other, "not an intermediate form"),
    ] {
        w.root.write("hello.ir", bytes);
        let said = w.enter("mcg65 hello.ir");
        assert!(said.contains(&format!(": {error}\n")), "{said}");
        w.wants("echo $?", "1\n");
        assert!(!w.root.exists("hello.asm.tmp"));
        assert_eq!(assembly(&w), "old");
    }
    w.wants("mcg65 none.ir", "mcg65: cannot open none.ir\n");
    let usage = "usage: mcg65 [-g] [-overlay|-paged] [-segsize bytes] [-65c02] [-d] file.ir\n";
    w.wants("mcg65 hello.c", usage);
}

#[test]
fn no_register_variable_has_an_address() {
    let mut names = String::new();
    for i in 0..9 {
        names += &format!("    register int r{i} = {i};\n");
    }
    // The ninth one is not in a register, which only the second half knows.
    let mut w = hello(&format!(
        "int main(void)\n{{\n{names}    return *&r8;\n}}\n"
    ));
    w.wants(
        "mcc hello.c",
        "hello.c:12: address of register variable: r8\n",
    );
}

#[test]
fn sizes_come_from_one_place() {
    let sizes = fs::read_to_string(repository().join("examples/src/mcc/sizes.c")).unwrap();
    let wide = sizes
        .replace("PTRSIZE   2", "PTRSIZE   4")
        .replace("ALIGNMENT 1", "ALIGNMENT 2");
    assert_ne!(sizes, wide);
    let mut w = Workshop::new(&repository().join("examples/bin/mcc.c"));
    w.root.write("src/mcc/sizes.c", wide);
    w = w.build("-overlay");
    w.root.write(
        "hello.c",
        "struct s { char c; char* p; };
struct t { char a[3]; struct s in; char z; };
char c;
int after;
int sizes[4] = { sizeof(char*), sizeof(struct s), sizeof(struct t), sizeof(int) };
struct s set = { 1, 0 };
char* step(char** p, struct t* t) { p += 3; t->in.p = 0; return p[1]; }
int main(void) { return 0; }
",
    );
    w.wants("./prog -i hello.c", "");
    let form = print_form(&fs::read(w.root.join("hello.ir")).unwrap()).unwrap();
    for want in [
        "version 1 int 2 pointer 4 alignment 2\n",
        // sizeof, and an int is a number and not two bytes
        "VALUE int 4\nVALUE int 6\nVALUE int 12\nVALUE int 2\n",
        // a filler byte before the pointer, which has four bytes
        "BYTES 1\nZEROS 1\nVALUE pointer 0\n",
        "ASSIGN ADD pointer int 4\n",
        // a member of a member: 4 of the struct in t, and 2 in that
        "OFFSET 4\nOFFSET 2\n",
        "ELEM int 4 0\n",
        // c is at 0, and after at 2
        "GPOS 0 0\nGPOS 1 2\n",
    ] {
        assert!(form.contains(want), "no {want} in\n{form}");
    }
}

#[test]
fn numbers_have_no_order_of_bytes() {
    let form = form("int g = 258;\nint main(void) { return 0; }\n", "");
    assert!(
        form.contains("GDATA \"g\"\nVALUE int 258\nDATAEND\n"),
        "{form}"
    );
}

/// What becomes of a statement, with the rest of these around it.
fn code(statement: &str, options: &str) -> Vec<String> {
    let source = format!(
        "char c; int i; long l; char* q; struct {{ char a[300]; }} s, t;
int f(register char* p, register int n)
{{
    int first; char room;
    n = 7;
    {statement}
    n = 8;
    return n + first + room;
}}
int main(void) {{ return f(\"\", 0); }}
"
    );
    let mut w = hello(&source);
    w.wants(&format!("mcc {options} hello.c"), "");
    let text = assembly(&w);
    let lines = text.lines().map(|l| l.trim().replace("GV_", ""));
    let inside = lines.skip_while(|l| l != "LDA #$07").skip(1);
    inside.take_while(|l| l != "LDA #$08").collect()
}

/// Checks the code on both processors, with / between the lines.
#[track_caller]
fn both(statement: &str, nmos: &str, cmos: &str) {
    for (options, want) in [("", nmos), ("-65c02", cmos)] {
        let got = code(statement, options).join("/");
        assert!(got.contains(want), "{statement} {options}: {got}");
    }
}

#[test]
fn the_65c02_stores_zeros() {
    both("c = 0;", "LDA #$00/STA c+0", "STZ c+0");
    both("i = 0;", "LDA #$00/STA i+0/STA i+1", "STZ i+0/STZ i+1");
    both("i = 5;", "LDA #$00/STA i+1", "LDA #$05/STA i+0/STZ i+1");
    both(
        "i = 256;",
        "LDA #$00/STA i+0/LDA #$01",
        "STZ i+0/LDA #$01/STA i+1",
    );
    both("i = c;", "LDA #$00/STA i+1", "LDA c+0/STA i+0/STZ i+1");
    both(
        "*(char*)0xC010 = 0; *(int*)0x300 = 7;",
        "LDA #$00/STA $C010/LDA #$07/STA $0300/LDA #$00/STA $0301",
        "STZ $C010/LDA #$07/STA $0300/STZ $0301",
    );
    both("l = 1L;", "LDA #$00/STA MCHI/", "STZ MCHI/STZ MCHI+1");
    both(
        "s = t;",
        "LDA #$2C/STA MCT1/LDA #$01",
        "LDA #$2C/STA MCT1/LDA #$01",
    );
}

#[test]
fn the_65c02_follows_a_pointer_without_y() {
    both("c = *p;", "LDY #$00/LDA ($60),Y", "LDA ($60)/STA c+0");
    both(
        "*p = 5;",
        "LDY #$00/LDA #$05/STA ($60),Y",
        "LDA #$05/STA ($60)",
    );
    both("c = *p++;", "LDY #$00/LDA ($60),Y", "LDA ($60)");
    both(
        "i = *(int*)p;",
        "LDY #$00/LDA ($60),Y/TAX/INY",
        "LDA ($60)/TAX/LDY #$01/LDA ($60),Y",
    );
    both("c = p[3];", "LDY #$03/LDA ($60),Y", "LDY #$03/LDA ($60),Y");
    both(
        "c = p[n];",
        "LDY #$00/LDA (MCT0),Y",
        "STA MCT0+1/LDA (MCT0)",
    );
    both(
        "first = 5;",
        "LDY #$00/STA (MCFP),Y/INY",
        "LDA #$05/STA (MCFP)/LDY #$01",
    );
    both(
        "room = 1;",
        "LDY #$02/STA (MCFP),Y",
        "LDY #$02/STA (MCFP),Y",
    );
}

#[test]
fn the_65c02_jumps_as_short_as_it_can() {
    both("while (c) { c = 1; }", "JMP L_", "JRA L_");
    both("if (c) { return 3; }", "JMP E_f", "JRA E_f");
}

/// The instructions that only the 65C02 has, in the program's own lines.
fn own(text: &str) -> usize {
    let own = |l: &&str| {
        let l = l.trim();
        let pointer = l.contains(" (") && l.ends_with(')') && !l.starts_with("JMP");
        ["STZ ", "JRA "].iter().any(|name| l.starts_with(name)) || pointer
    };
    text.lines().filter(own).count()
}

#[test]
fn the_plain_code_has_nothing_of_the_65c02() {
    let mut w = hello(ALL);
    w.wants("cpp hello.c > bare.i", "");
    let mut forms = Vec::new();
    for (options, any) in [("", false), ("-65c02", true)] {
        w.wants(&format!("mcc {options} bare.i"), "");
        let text = fs::read_to_string(w.root.join("bare.asm")).unwrap();
        assert_eq!(own(&text) > 0, any, "{options}");
        w.wants(&format!("mcc -i {options} bare.i"), "");
        forms.push(fs::read(w.root.join("bare.ir")).unwrap());
    }
    assert!(forms[0] == forms[1], "the form knows the processor");
}

#[test]
fn the_plan_for_the_68000_has_every_record() {
    let plan = fs::read_to_string(repository().join("docs/mcc-68000.md")).unwrap();
    let table = plan.split_once("## Each record of the form").unwrap().1;
    for name in record_names() {
        let rows = table.lines().filter(|line| {
            let first = line.split('|').nth(1).unwrap_or_default();
            first.contains(&format!("`{name}`"))
        });
        assert_eq!(rows.count(), 1, "{name}");
    }
}
