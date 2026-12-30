//! `register` variables in zero page, and the values of the code that mcc
//! writes in place (ADR 0203).

use six_examples::Workshop;

#[track_caller]
fn prints(options: &str, source: &str, want: &str) {
    let mut workshop = Workshop::with_source(source).build(options);
    workshop.wants("./prog", want);
}

#[test]
fn values_at_the_edges() {
    prints(
        "",
        r#"#include <stdio.h>
unsigned char a, b; int gn; int t[128]; unsigned char u[256]; int side[2];
void show(int n) { printf("%d ", n); }
int main(void) {
    register int i; register unsigned w; unsigned char c; int n;
    a = 200; b = 100; n = a + b; show(n); gn = a + b; show(gn);
    a = 1; b = 2; n = a - b; show(n); gn = a - b; show(gn); i = a - b; show(i);
    if (a - b < 0) { show(7); }
    c = 199; n = c < 200; show(n); c = 200; n = c < 200; show(n);
    c = 255; show(c > 255); show(c <= 255); show(c >= 0); show(c < 0); show(c == 255);
    printf("\n");
    i = -32767 - 1; show(i < 1); show(i > 1); show(i <= -1); show(i >= 0); show(i == 0);
    w = 65535U; show(w < 1); show(w > 1); show(w >= 65535U); show(w <= 0);
    gn = 255; ++gn; show(gn); --gn; show(gn); gn = 0; gn--; show(gn);
    i = 5; n = i++; show(n); n = ++i; show(n); show(i--); show(i);
    printf("\n");
    c = 0; t[0] = 1; t[1] = 2; t[126] = 3; t[127] = 4; side[0] = 9;
    t[c] = 1000; c = 127; t[c] = -1000; show(t[0]); show(t[1]); show(t[126]); show(t[127]); show(side[0]);
    show(t[c] + t[0]); u[254] = 3; u[0] = 4; c = 255; u[c] = 77; show(u[255]); show(u[254]); show(u[0]);
    c = 5; show((c && a) + 1); show(!(c > 4 && b)); n = c > 9 || a; show(n);
    c = 3; while (c--) { show(c); }
    printf("\n");
    return 0;
}
"#,
        "300 300 -1 -1 -1 7 1 0 0 1 1 0 1 \n\
         1 0 1 0 0 0 1 1 0 256 255 -1 5 7 7 6 \n\
         1000 2 3 -1000 9 0 77 3 4 2 0 1 2 1 0 \n",
    );
}

#[test]
fn more_registers_than_there_are() {
    let names: Vec<_> = (0..9).map(|n| format!("r{n}")).collect();
    let set: String = (0..9).map(|n| format!("r{n} = {};", 1 << n)).collect();
    let source = format!(
        "#include <stdio.h>\nint main(void) {{ register int {}; {set}\n\
         {{ register char c = 7; r0 += c; }} {{ register long l = 100000L; r1 += l / 50000L; }}\n\
         printf(\"%d\\n\", {}); return 0; }}\n",
        names.join(", "),
        names.join(" + ")
    );
    prints("", &source, "520\n");
}

#[test]
fn a_register_parameter() {
    prints(
        "",
        "#include <stdio.h>\nint length(register char* p) { register int n = 0; while (*p++) ++n; return n; }\n\
         int main(void) { register char* s = \"seven b\"; int n = length(s); printf(\"%d %s\\n\", n, s); return 0; }\n",
        "7 seven b\n",
    );
}

const CALLS: &str = "#include <stdio.h>
int (*hook)(int);
int fact(register int n) { register int less = n - 1; if (n < 2) return 1; less = fact(less); return n * less; }
int twice(int n) { register int m = n; register char k = 2; return m * k; }
int main(void) {
    register int i; register int sum = 0; register unsigned char c = 9;
    hook = twice;
    for (i = 1; i < 6; ++i) { sum += fact(i) + (*hook)(i); }
    printf(\"%d %d\\n\", sum, c); return 0; }
";

#[test]
fn registers_survive_calls() {
    prints("", CALLS, "183 9\n");
}

#[test]
fn registers_survive_calls_between_segments() {
    prints("-overlay -segsize 100", CALLS, "183 9\n");
}

#[test]
fn registers_survive_interrupts() {
    let source = |on: &str| {
        format!(
            "#include <stdio.h>\n#include <irq.h>\nint ticks;\n\
             void tick(void) {{ register int a; register unsigned char b = 3; register int c = 0;\n\
             for (a = 0; a < 5; ++a) c += b; if (c == 15) ++ticks; }}\n\
             int main(void) {{ register int i; register unsigned sum = 0; register unsigned char c = 0;\n\
             {on} for (i = 0; i < 8000; ++i) {{ sum += i; ++c; sum ^= c; }} irq_stop();\n\
             printf(\"%u %d\\n\", sum, ticks > 5); return 0; }}\n"
        )
    };
    let run = |on| {
        let mut workshop = Workshop::with_source(&source(on)).build("");
        workshop.enter("./prog")
    };
    let (with, without) = (run("irq_every(5000, tick);"), run(""));
    assert!(
        with.contains(" 1\n") && without.contains(" 0\n"),
        "{with}{without}"
    );
    assert_eq!(with.replace(" 1\n", " 0\n"), without);
}

#[test]
fn a_register_variable_has_no_address() {
    let source =
        "int f(int* p) { return *p; }\nint main(void) {\n register int r = 1; return f(&r); }\n";
    let mut workshop = Workshop::with_source(source);
    let said = workshop.enter("mcc bin/prog.c");
    assert!(
        said.contains("prog.c:3: address of register variable: r"),
        "{said}"
    );
}

/// The notes for a debugger are comments (ADR 0191).
#[test]
fn notes_of_registers_leave_the_image_as_it_is() {
    let image = |options: &str| {
        let mut workshop = Workshop::with_source(CALLS);
        workshop.enter("cpp bin/prog.c > bin/.prog.i");
        workshop.enter(&format!("mcc {options} bin/.prog.i"));
        let text = workshop.root.read("bin/.prog.asm");
        workshop.enter("asm -o prog bin/.prog.asm");
        (text, workshop.image())
    };
    let (plain, with_notes) = (image(""), image("-g"));
    assert!(
        with_notes.0.contains(";@r 1 less i 98\n"),
        "{}",
        with_notes.0
    );
    assert!(with_notes.0.contains(";@q 0 n i 96\n"));
    assert!(with_notes.0.contains("RS_fact = 2\n"));
    assert_eq!(plain.1, with_notes.1);
}
