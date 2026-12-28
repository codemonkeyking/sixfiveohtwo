//! Programs whose functions wait in a file (ADR 0130, ADR 0131).

use std::fs;
use std::thread;

use six_computer::filedev::*;
use six_examples::*;
use six_osfs::HANDLES;

/// Each function in a segment of its own.
const ALONE: &str = "-paged -segsize 1";
/// What a program prints when it cannot read a segment.
const LOST: &str = "mcc: cannot read the program's segments\n";

fn paged(options: &str, source: &str) -> Workshop {
    Workshop::with_source(source).build(options)
}

/// A paged program has both hires pages to itself.
#[test]
fn a_paged_program_draws_in_hires() {
    let mut w = paged(
        ALONE,
        "#include <stdio.h>
#include <six.h>
static unsigned char row[8];
void left(unsigned char y) { k_hplot(3, y, 7); }
void right(unsigned char y) { left(y); k_hplot(300, y, 9); }
int sum(unsigned y) {
  int n = 0;
  mm_fetch(row, 2, y * 320 + 3, 1);
  n = row[0];
  mm_fetch(row, 2, y * 320 + 300, 1);
  return n + row[0];
}
int main(void) {
  unsigned char y;
  int n = 0;
  for (y = 0; y < 5; ++y) { right(y); n += sum(y); }
  printf(\"%d\\n\", n);
  return 0;
}
",
    );
    let bus = &mut w.host.computer.cpu.bus;
    let mut want = [2, 3].map(|n| {
        let bank = bus.bank_mut(n).unwrap();
        for (i, b) in bank.iter_mut().enumerate() {
            *b = (i * 7) as u8 ^ n;
        }
        bank.to_vec()
    });
    for y in 0..5 {
        want[0][y * 320 + 3] = 7;
        want[0][y * 320 + 300] = 9;
    }
    w.wants("./prog", "80\n");
    let bus = &w.host.computer.cpu.bus;
    assert!(bus.bank(2).unwrap()[..] == want[0] && bus.bank(3).unwrap()[..] == want[1]);
}

/// The file port, for a program that uses it past the runtime.
const PORT: &str = "#include <stdio.h>
#include <stdlib.h>
#define CMD (*(volatile unsigned char*)0x08C0)
#define PTHL (*(volatile unsigned char*)0x08C4)
#define PTHH (*(volatile unsigned char*)0x08C5)
int seven(void) { return 7; }
";

#[test]
fn a_paged_program_keeps_its_image() {
    for (body, want) in [
        (
            "int main(void) {
  PTHL = (unsigned)\"bin\" & 255; PTHH = (unsigned)\"bin\" >> 8;
  printf(\"%d\\n\", seven());
  CMD = 7;
  printf(\"%d\\n\", seven());
  return 0;
}",
            "7\n7\n",
        ),
        (
            "int main(void) {
  if (rename(\"bin/.prog.asm\", \"prog\") != 0) { puts(\"no rename\"); }
  printf(\"%d\\n\", seven());
  return 0;
}",
            "7\n",
        ),
        (
            "int main(void) {
  int n = 0;
  while (n < 4 && fopen(\"bin/.prog.i\", \"r\") != NULL) { ++n; }
  printf(\"%d %d\\n\", n, seven());
  return 0;
}",
            "3 7\n",
        ),
    ] {
        let got = paged(ALONE, &format!("{PORT}{body}")).enter("./prog");
        // The first one is in another directory at the end.
        let (shown, prompt) = got.rsplit_once('\n').unwrap();
        assert_eq!(format!("{shown}\n"), format!("./prog\n{want}"));
        assert!(prompt.ends_with("$ "), "{prompt:?}");
    }
}

/// Return and exit give the handle back: a program that calls main again and
/// again, without the shell between, does not run out of them.
#[test]
fn a_paged_program_gives_the_handle_back() {
    for end in ["return 0;", "exit(0); return 0;"] {
        let main = format!("{PORT}int main(void) {{ printf(\"%d\\n\", seven()); {end} }}\n");
        let mut w = paged(ALONE, &main);
        assert!(
            w.root.read("bin/.prog.asm").contains("ovfile.asm"),
            "no segment in the file"
        );
        w.wants("./prog", "7\n");
        let m = &mut w.host.computer;
        m.cpu.core.memory[0x3000..0x300e].copy_from_slice(b"bin/.prog.asm\0");
        for (addr, value) in [(FILE_PATH, 0), (FILE_PATH + 1, 0x30), (FILE_MODE, 0)] {
            m.store(addr, value);
        }
        for i in 0..HANDLES {
            m.store(FILE_CMD, F_OPEN);
            assert_eq!(m.load(FILE_ERR), 0, "handle {i} is taken");
        }
    }
}

#[test]
fn a_paged_program_that_cannot_read_its_image() {
    let main = "int main(int argc, char** argv) {
  six_queue(\"cd /\");
  puts(\"in\");
  if (argc > 1) { CMD = 5; }
  printf(\"%d\\n\", seven());
  return 0;
}";
    let mut w = paged(ALONE, &format!("#include <six.h>\n{PORT}{main}"));
    w.wants("./prog", "in\n7\ncd /\n");
    // Status 1 drops the queued line.
    w.wants("./prog x", &format!("in\n{LOST}"));
}

#[test]
fn a_paged_program_from_the_monitor() {
    let main = "int main(void) { printf(\"%d\\n\", seven()); return 0; }";
    let mut w = paged(ALONE, &format!("{PORT}{main}"));
    w.enter("mon prog");
    // A program started by GO prints on the screen only.
    let mut run = |path: Option<&str>| {
        let cpu = &mut w.host.computer.cpu;
        if let Some(path) = path {
            cpu.core.memory[0x0400..0x0400 + path.len()].copy_from_slice(path.as_bytes());
            cpu.core.memory[0x0400 + path.len()] = 0;
        }
        cpu.core.memory[0x28] = 0;
        cpu.bus.text_mut()[0x0400..0x0b80].fill(b' ');
        w.enter("A00G");
        let page = &w.host.computer.cpu.bus.text()[0x0400..0x0b80];
        String::from_utf8_lossy(page).into_owned()
    };
    assert!(run(None).contains(" 7 ") || run(None).contains("7 "));
    for path in ["", "nope", "bin", "bin/.prog.asm", "bin/mcc"] {
        assert!(run(Some(path)).contains(LOST.trim_end()), "{path:?}");
    }
}

/// Main and 84 more calls between segments fit in the page where they wait.
#[test]
fn too_many_calls_between_segments() {
    let source = "#include <stdio.h>
#include <stdlib.h>
int odd(int n);
int even(int n) { if (n == 0) { return 1; } return odd(n - 1) + 1; }
int odd(int n) { if (n == 0) { return 1; } return even(n - 1) + 1; }
int main(int argc, char** argv) { printf(\"%d\\n\", even(atoi(argv[1]))); return 0; }
";
    for option in [ALONE, "-overlay -segsize 1"] {
        let mut w = paged(option, source);
        w.wants("./prog 83", "84\n");
        let deep = "mcc: too many calls between segments\n";
        w.wants("./prog 84", deep);
        w.wants("./prog 300 && echo no", deep);
        // The next run starts with an empty page.
        w.wants("./prog 83", "84\n");
    }
}

/// What a call to another segment costs: 100 calls between two functions of
/// about 16 KB are 200 loads.
#[test]
fn the_cost_of_loading_a_segment() {
    let work = "g = g + n;\n".repeat(600);
    let source = format!(
        "#include <stdio.h>\nint g;\n\
         int far(int n) {{\nif (n == 0) {{ return 1; }}\n{work} return 0;\n}}\n\
         int near(int n) {{\nint i; for (i = 0; i < n; ++i) {{ far(0); }} if (n != 0) {{ return 1; }}\n{work} return 0;\n}}\n\
         int main(void) {{ near(100); puts(\"done\"); return 0; }}\n"
    );
    let cost = |option: &str| {
        let mut w = paged(&format!("{option} -segsize 1"), &source);
        let start = w.cycles();
        w.wants("./prog", "done\n");
        w.cycles() - start
    };
    let (banks, file) = (cost("-overlay"), cost("-paged"));
    let each = file.saturating_sub(banks) / 200;
    assert!(each <= 5000, "{each} cycles more for a load from the file");
}

/// mcc compiled by itself writes what the cc65 build of it writes, with its
/// segments in the banks and with all of them in the file.
#[test]
fn mcc_compiles_itself() {
    let run = |option: &str| {
        let mut w = Workshop::new(&repository().join(bin("mcc.c")));
        w.root.copy("examples/mcc/hello.c", "hello.c");
        w = w.build(option);
        w.wants("mcc hello.c", "");
        let want = w.root.read("hello.asm");
        fs::remove_file(w.root.join("hello.asm")).unwrap();
        w.wants("./prog hello.c", "");
        assert!(
            w.root.read("hello.asm") == want,
            "{option}: it writes something else"
        );
    };
    thread::scope(|scope| {
        scope.spawn(|| run("-overlay"));
        scope.spawn(|| run("-paged"));
    });
}

/// #pragma paged and #pragma resident say which functions wait in the file.
/// Calls work in every direction, and only the marked ones are loaded.
#[test]
fn pragmas_page_some_functions() {
    let mut w = paged(
        "",
        "#pragma resident
#include <stdio.h>
int late(int n);
int twice(int n) { return 2 * n; }
#pragma paged
static const char name[] = \"one\";
int one(int n) { return twice(n) + 1; }     /* calls what stays */
int both(int n) { return one(n) + late(n); } /* and another segment */
#pragma resident
int calls_paged(int n) { return one(n); }
#pragma paged
int late(int n) { return calls_paged(n) * 100; }  /* through what stays */
#pragma resident
#pragma unheard of
int main(void) {
  int i;
  for (i = 0; i < 3; ++i) { printf(\"%d %s\\n\", both(i), name); }
  return 0;
}
",
    );
    w.wants("./prog", "101 one\n303 one\n505 one\n");
    let asm = w.root.read("bin/.prog.asm");
    for want in [
        "FSEG_one = 6\n",
        "FSEG_both = 6\n",
        "FSEG_late = 7\n",
        "FSEG_main = 255\n",
        "FSEG_twice = 255\n",
        "  JSR F_printf\n",
        "  JSR F_twice\n",
    ] {
        assert!(asm.contains(want), "no {want:?}");
    }
    // both to late, calls_paged to one, late to it, main to both.
    assert_eq!(asm.matches("JSR MCFAR").count(), 4);
}

#[test]
fn pragmas_come_before_the_first_function() {
    let source = "int f(void) { return 1; }\n#pragma paged\nint main(void) { return 0; }\n";
    let mut w = Workshop::with_source(source);
    w.enter("cpp bin/prog.c > bin/.prog.i");
    let got = w.enter("mcc bin/.prog.i");
    assert!(
        got.contains("prog.c:2: #pragma after the first function"),
        "{got:?}"
    );
}
