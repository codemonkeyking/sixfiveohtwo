//! Assembly of a program's own, and interrupt handlers in C (ADR 0177).

use six_examples::Workshop;

const CYCLES: u64 = 500_000_000;

/// Adds to a global of the program, and multiplies with the library.
const ASM: &str = "; int mix(char a, int b): a * b + total, and total grows by one
F_mix:
  LDY #0
  LDA (MCSP),Y
  STA MCAC
  INY
  LDA (MCSP),Y
  STA MCACH
  LDY #2
  LDA (MCSP),Y
  TAX
mix_next:
  DEX
  BMI mix_done
  INC GV_total
  JMP mix_next
mix_done:
  RTS
mix_table:
  .byte 1, 2, 3
";

const C: &str = "#include <stdio.h>
#include \"mix.asm\"
int mix(char a, int b);
int total = 5;
int main(void) { int r = mix(3, 1234); printf(\"%d %d\\n\", r, total); return 0; }
";

#[test]
fn a_program_has_assembly_of_its_own() {
    for options in ["", "-overlay -segsize 1", "-paged"] {
        let w = Workshop::with_risky_source(C, CYCLES);
        w.root.write("bin/mix.asm", ASM);
        w.build(options).wants("./prog", "1234 8\n");
    }
}

/// The path is that of the file with the #include, which may be a header.
#[test]
fn a_header_can_bring_assembly() {
    let source = C.replace("mix.asm", "../kit/mix.h");
    let w = Workshop::with_risky_source(&source, CYCLES);
    w.root.write("kit/mix.h", "#include \"fast/mix.asm\"\n");
    w.root.write("kit/fast/mix.asm", ASM);
    w.build("").wants("./prog", "1234 8\n");
}

#[test]
fn assembly_that_is_missing_is_told() {
    let mut w = Workshop::with_source(C);
    let out = w.enter("cpp bin/prog.c > bin/prog.i");
    assert!(out.contains("prog.c:2: cannot open mix.asm"), "{out}");
}

/// Does all that a handler may interrupt, and prints a sum of it.
const WORK: &str = "
unsigned work(unsigned n) {
  unsigned i, sum = 0; int a[4]; unsigned char c;
  for (i = 1; i < n; ++i) {
    a[i & 3] = i * 7; c = i / 3; sum += a[i & 3] % 11 + c;
    sum = twist(sum, i) ^ (sum >> 3);
  }
  return sum;
}
";

const TWIST: &str = "unsigned twist(unsigned a, unsigned b) { return a * 3 + b; }\n";

#[test]
fn an_interrupt_handler_in_c() {
    let main = |start: &str, stop: &str| {
        format!(
            "#include <stdio.h>\n#include <irq.h>\nunsigned ticks, seen;\n{TWIST}{WORK}
             void tick(void) {{ int k; ++ticks; for (k = 0; k < 3; ++k) seen += twist(ticks, k) / 5; }}
             int main(void) {{ unsigned s, t; {start} s = work(600); {stop}
               t = ticks; work(20); printf(\"%u %u %u\\n\", s, t > 100, ticks - t); return 0; }}\n"
        )
    };
    let run = |start: &str, stop: &str| {
        let w = Workshop::with_risky_source(&main(start, stop), CYCLES);
        w.build("").enter("./prog")
    };
    let sum = |out: &str| out.lines().nth(1).unwrap().to_owned();
    let calm = sum(&run("", ""));
    assert!(calm.ends_with(" 0 0"), "{calm}");
    // The periods have no common factor with any loop, so ticks fall anywhere.
    for period in [9973, 11003, 12007] {
        let got = sum(&run(&format!("irq_every({period}, tick);"), "irq_stop();"));
        assert_eq!(got, calm.replace(" 0 0", " 1 0"), "{period}");
    }
}
