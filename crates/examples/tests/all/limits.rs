//! What mcc took no program with before ADR 0174: large frames, long names,
//! structs by value and extern in a function. And what it warns of.

use six_examples::Workshop;

/// More than any of these take.
const CYCLES: u64 = 500_000_000;

/// Builds the source in both ways and runs it.
fn assert_prints(source: &str, want: &str) {
    for options in ["", "-overlay -segsize 1"] {
        let source = format!("#include <stdio.h>\n{source}");
        let mut workshop = Workshop::with_risky_source(&source, CYCLES).build(options);
        workshop.wants("./prog", want);
    }
}

/// What mcc prints for a source.
fn said(source: &str) -> String {
    let mut workshop = Workshop::with_source(source);
    workshop.enter("mcc bin/prog.c")
}

fn assert_warns(source: &str, warnings: &[&str]) {
    let out = said(source);
    let got: Vec<_> = out.lines().filter(|line| line.contains("prog.c")).collect();
    let want: Vec<_> = warnings.iter().map(|w| format!("prog.c:{w}")).collect();
    assert_eq!(got[1..], want, "{source}");
}

#[test]
fn a_frame_can_be_large() {
    assert_prints(
        "int sum(int n) {
           int i, before = n; int a[200]; int s = 0; char c[300]; int after = 7;
           for (i = 0; i < 200; ++i) a[i] = i + n;
           for (i = 0; i < 300; ++i) c[i] = i;
           if (n > 0) s = sum(n - 1);
           for (i = 0; i < 200; ++i) s += a[i];
           return s + c[299] + before - n + after - 7;
         }
         int one(void) { char big[900]; big[0] = 1; big[899] = 2; return big[0] + big[899]; }
         int main(void) {
           int k; int r = 0;
           for (k = 0; k < 50; ++k) { char t[100]; t[99] = k; r += t[99]; }
           switch (r) { char u[80]; case 1225: u[0] = 5; u[79] = 6; r = one() + u[0] + u[79]; }
           printf(\"%d %u\\n\", r, sum(1));
           return 0;
         }",
        "14 40086\n",
    );
}

#[test]
fn a_large_local_can_have_values() {
    assert_prints(
        "int f(int n) {
           int a[150] = {1, 2, 3}; char s[] = \"text\"; char* w[2] = {\"one\", \"two\"};
           struct { char c; int v[2]; } r = {9, {300, 400}};
           a[0] += n; s[0] += n; ++r.c;
           printf(\"%d %d %d %s %s %s %d %d %d\\n\", a[0], a[2], a[149], s, w[0], w[1], r.c, r.v[1], sizeof(s));
           return n ? f(n - 1) : 0;
         }
         int main(void) { return f(1); }",
        "2 3 0 uext one two 10 400 5\n1 3 0 text one two 10 400 5\n",
    );
}

#[test]
fn names_have_31_characters() {
    assert_prints(
        "struct a_tag_with_as_many_characters_ab { int a_member_with_many_characters_1, a_member_with_many_characters_2; };
         typedef int a_type_with_as_many_characters_;
         enum { a_constant_with_many_characters = 5 };
         int a_global_with_many_characters_1 = 1;
         int a_global_with_many_characters_2;
         a_type_with_as_many_characters_ a_function_with_many_character1(int a_parameter_with_many_characters) {
           return a_parameter_with_many_characters + a_constant_with_many_characters;
         }
         int a_function_with_many_character2(void) { return 2; }
         int main(void) {
           struct a_tag_with_as_many_characters_ab s;
           int (*p)(int) = a_function_with_many_character1;
           s.a_member_with_many_characters_1 = 3; s.a_member_with_many_characters_2 = 4;
           a_global_with_many_characters_2 = 6;
           goto a_label_with_as_many_characters;
         a_label_with_as_many_characters:
           printf(\"%d %d %d %d %d %d\\n\", s.a_member_with_many_characters_1, s.a_member_with_many_characters_2,
             a_global_with_many_characters_1, a_global_with_many_characters_2, p(7), a_function_with_many_character2());
           return 0;
         }"
        .replace("a_tag_with_as_many_characters_ab", "a_tag_with_as_many_characters_a")
        .replace("a_parameter_with_many_characters", "a_parameter_with_many_character")
        .as_str(),
        "3 4 1 6 12 2\n",
    );
    let out = said("int a2345678901234567890123456789012;\nint main(void) { return 0; }\n");
    assert!(out.contains("prog.c:1: name too long"), "{out}");
}

#[test]
fn structs_go_by_value() {
    assert_prints(
        "struct p { int x; char c; int y; };
         struct big { char b[120]; };
         struct p g = {1, 2, 3};
         struct p make(int x, int y) { struct p r; r.x = x; r.c = 'c'; r.y = y; return r; }
         struct p same(struct p v) { return v; }
         struct p global(void) { return g; }
         struct p* where(void) { return &g; }
         struct p turned(int n, struct p v, char c) {
           int t = v.x; v.x = v.y * n; v.y = t; v.c = c; return n > 1 ? turned(n - 1, v, c) : v;
         }
         int far(struct p a, struct p b) { return (a.x - b.x) * 10 + a.y - b.y; }
         struct big fill(struct big v, int at, char c) { v.b[at] = c; return v; }
         int main(void) {
           struct p a, b; struct p t[3]; int i = 1; struct big z;
           struct p (*q)(struct p) = same;
           a = make(5, 6);
           b = same(a);
           printf(\"%d %c %d|%d\\n\", b.x, b.c, b.y, sizeof(make(1, 2)));
           t[i] = turned(3, a, 'z');
           printf(\"%d %c %d %d\\n\", t[1].x, t[1].c, t[1].y, a.x);
           printf(\"%d %d\\n\", make(7, 8).y + make(9, 10).x, far(make(9, 9), make(4, 2)));
           a = b = global();
           a.x = 100;
           printf(\"%d %d %d %d\\n\", g.x, a.x, b.x, (i ? make(1, 11) : a).y);
           *where() = q(make(20, 21));
           printf(\"%d %d %d\\n\", g.x, g.y, same(same(g)).y);
           for (i = 0; i < 120; ++i) z.b[i] = i;
           z = fill(fill(z, 0, 77), 119, 88);
           printf(\"%d %d %d %d\\n\", z.b[0], z.b[1], z.b[118], z.b[119]);
           { struct p n = make(30, 31); same(n); printf(\"%d %d\\n\", n.x, n.y); }
           return 0;
         }",
        "5 c 6|5\n18 z 10 5\n17 57\n1 100 1 11\n20 21 21\n77 1 118 88\n30 31\n",
    );
}

#[test]
fn extern_in_a_function() {
    assert_prints(
        "int later(void);
         int main(void) { extern int g; extern char t[]; int n = g; { extern int g; ++g; }
           printf(\"%d %d %c\\n\", n, later(), t[1]); return 0; }
         int g = 4; char t[] = \"xyz\";
         int later(void) { return g; }",
        "4 5 y\n",
    );
}

#[test]
fn a_missing_return_is_told() {
    assert_warns(
        "int g;
         int a(int n) { if (n) { return 1; } }
         int b(int n) { if (n) return 1; else return 2; }
         int c(int n) { while (1) { if (n) return 1; } }
         int d(int n) { for (;;) { if (n) break; } }
         int e(int n) { switch (n) { case 1: return 1; default: return 2; } }
         int f(int n) { switch (n) { case 1: return 1; } }
         int h(int n) { switch (n) { case 1: break; default: return 2; } }
         int i(int n) { do { return n; } while (0); }
         int j(int n) { again: if (n) return 1; n = g; goto again; }
         void k(int n) { g = n; }
         int l(int n) { exit(n); }
         int m(int n) { while (n) { return 1; } }
         int main(void) { k(1); }\n"
            .replace("int g;", "#include <stdlib.h>\nint g;")
            .as_str(),
        &[
            "3: warning: no return at the end of a",
            "6: warning: no return at the end of d",
            "8: warning: no return at the end of f",
            "9: warning: no return at the end of h",
            "14: warning: no return at the end of m",
        ],
    );
}

#[test]
fn an_unused_variable_is_told() {
    assert_warns(
        "int f(int p) {
           int a, b = 1;
           static int s;
           { int c; int d; d = 2; }
           for (a = 0; a < 3; ++a) { int e; }
           return sizeof(b);
         }
         int main(void) { return f(1); }\n",
        &[
            "4: warning: unused variable: c",
            "5: warning: unused variable: e",
            "3: warning: unused variable: s",
        ],
    );
}

#[test]
fn a_value_that_an_assignment_cuts_is_told() {
    assert_warns(
        "char c; int i; char* p = &c; struct { char m; } s;
         int main(void) {
           c = 255; c = -1; c = -128; i = 65535; i = -32768; c = (char)300; c += 300;
           c = 256;
           *p = 300;
           s.m = -200;
           return c + i;
         }\n",
        &[
            "4: warning: 256 does not fit",
            "5: warning: 300 does not fit",
            "6: warning: -200 does not fit",
        ],
    );
}
