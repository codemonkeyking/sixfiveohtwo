//! The tests in C and assembly that run in the machine (ADR 0183): those of
//! examples/test pass, and the frameworks and `tdd` tell when one does not.

use std::path::{Path, PathBuf};
use std::{fs, thread};

use six_examples::{Workshop, repository};

/// The files of a directory of examples, and of those in it.
fn files(dir: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(dir).unwrap().map(|e| e.unwrap().path());
    let (dirs, files): (Vec<_>, Vec<_>) = entries.partition(|p| p.is_dir());
    let inner = dirs.iter().flat_map(|dir| self::files(dir));
    files.into_iter().chain(inner).collect()
}

/// A shell with the sources of examples, and these tests of its own.
fn shell(tests: &[(&str, &str)]) -> Workshop {
    let w = Workshop::with_source("int main(void) { return 0; }\n");
    let examples = repository().join("examples");
    for dir in ["bin", "lib", "src"] {
        for path in files(&examples.join(dir)) {
            let name = path.strip_prefix(&examples).unwrap().to_str().unwrap();
            // The commands in assembly are there, with their includes in them.
            let source = [".c", ".h", ".asm"].iter().any(|end| name.ends_with(end));
            if source && !(dir == "bin" && name.ends_with(".asm")) {
                w.root.write(name, fs::read(&path).unwrap());
            }
        }
    }
    for tool in ["run", "cc"] {
        w.root
            .copy(&format!("examples/bin/{tool}"), &format!("bin/{tool}"));
    }
    for (name, text) in tests {
        w.root.write(name, text.as_bytes());
    }
    w
}

/// Runs a line, and gives what it printed without the names of the stages of
/// builds and the prompt.
fn say(w: &mut Workshop, line: &str) -> String {
    let out = w.enter(line);
    let lines = out.lines().skip(1).filter(|line| {
        let stage = line.as_bytes();
        !(stage.len() > 3 && stage[1] == b'/' && stage[0].is_ascii_digit())
    });
    lines.map(|line| format!("{line}\n")).collect()
}

#[test]
fn the_suites_of_examples_pass() {
    let dir = repository().join("examples/test");
    let suites: Vec<_> = files(&dir)
        .into_iter()
        .filter(|path| {
            let name = path.to_str().unwrap();
            name.ends_with("_test.c") || name.ends_with("_test.asm")
        })
        .collect();
    assert!(suites.len() > 3, "{suites:?}");
    let run = |path: &PathBuf| {
        let name = format!("test/{}", path.file_name().unwrap().to_str().unwrap());
        let mut w = shell(&[(&name, &fs::read_to_string(path).unwrap())]);
        let out = say(&mut w, &format!("tdd {name}"));
        (out.contains(", 0 failed"), format!("{name}:\n{out}"))
    };
    let results: Vec<_> = thread::scope(|scope| {
        let runs: Vec<_> = suites.iter().map(|s| scope.spawn(|| run(s))).collect();
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    });
    let failed = results.into_iter().filter(|(passed, _)| !passed);
    let failed: Vec<_> = failed.map(|(_, out)| out).collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

const C_SUITE: &str = r#"#include "../lib/test/test.h"
static void adds(void) { EQ(1 + 1, 2); STREQ("ab", "ab"); OK(3 > 2); }
static void breaks(void) {
    EQ(1 + 1, 3);
    STREQ("ab", "ac");
    OK(2 > 3);
}
int main(void) { RUN(adds); RUN(breaks); RUN(adds); return test_end(); }
"#;

#[test]
fn c_tests_tell_what_is_wrong() {
    let mut w = shell(&[("test/a_test.c", C_SUITE)]);
    let want = "\
ok 1 - adds
# a_test.c:4: 1 + 1: 2, not 3
# a_test.c:5: \"ab\": \"ab\", not \"ac\"
# a_test.c:6: 2 > 3: is not so
not ok 2 - breaks
ok 3 - adds
1..3
";
    // The status is not 0, so the shell goes to lib.
    let out = say(&mut w, "test/a_test.c > /out || cd lib");
    assert_eq!(w.root.read("out"), want);
    assert!(out.ends_with("/lib$ \n"), "{out}");
}

const ASM_SUITE: &str = r#".include "../lib/test/test.asm"
tests:
  test "keeps the registers"
  LDA #5
  LDX #6
  LDY #7
  SEC
  want_a 5
  want_x 6
  want_y 7
  want_c 1
  want_z 0
  want_n 0
  want_a 5
  test "sees memory"
  LDA #$34
  STA $80
  LDA #$12
  STA $81
  want_m $80, $34
  want_w $80, $1234
  want_s word, "word"
  test "tells what is wrong"
  LDA #5
  want_a 5
  want_a 6
  want_w $80, $1235
  want_s word, "work"
  CLC
  want_c 1
  test "goes on"
  RTS
word:
  .text "word"
  .byte 0
"#;

#[test]
fn asm_tests_tell_what_is_wrong() {
    let mut w = shell(&[("test/b_test.asm", ASM_SUITE)]);
    // The status is not 0, so the shell goes to lib.
    let out = say(&mut w, "test/b_test.asm > /out || cd lib");
    let want = "\
ok 1 - keeps the registers
ok 2 - sees memory
# check 2: $0005, not $0006
# check 3: $1234, not $1235
# check 4: \"word\", not \"work\"
# check 5: $0000, not $0001
not ok 3 - tells what is wrong
ok 4 - goes on
1..4
";
    assert_eq!(w.root.read("out"), want);
    assert!(out.ends_with("/lib$ \n"), "{out}");
}

/// `tdd` goes on after a file that fails, does not build or stops early.
#[test]
fn tdd_runs_all_files_and_sums_up() {
    let good = "#include \"../lib/test/test.h\"\nstatic void one(void) { OK(1); }\n\
                int main(void) { RUN(one); return test_end(); }\n";
    let early = "#include <stdlib.h>\n#include \"../lib/test/test.h\"\nstatic void one(void) { exit(0); }\n\
                 int main(void) { RUN(one); return test_end(); }\n";
    let mut w = shell(&[
        ("test/a_test.c", C_SUITE),
        ("test/b_test.asm", ASM_SUITE),
        ("test/c_test.c", "int main(void) { return x; }\n"),
        ("test/d_test.c", early),
        ("test/e_test.c", good),
        ("test/helper.c", "no test"),
    ]);
    let out = say(&mut w, "tdd");
    for part in [
        "test/a_test.c: 3 tests, 1 failed\n",
        "# a_test.c:4: 1 + 1: 2, not 3\n",
        "not ok 2 - breaks\n",
        "test/b_test.asm: 4 tests, 1 failed\n",
        "test/c_test.c: does not build or run\n",
        "test/d_test.c: ended early\n",
        "test/e_test.c: 1 test\n",
        "5 files, 8 tests, 4 failed\n",
    ] {
        assert!(out.contains(part), "no {part:?} in:\n{out}");
    }
    assert!(!out.contains("ok 1 - adds"), "{out}");
    // Again without a build, and with files by name.
    let out = say(&mut w, "tdd test/e_test.c");
    assert!(out.contains("1 file, 1 test, 0 failed\n"), "{out}");
    say(&mut w, "cd lib");
    let out = say(&mut w, "tdd");
    assert_eq!(out, "tdd: no tests here\n/lib$ \n");
}
