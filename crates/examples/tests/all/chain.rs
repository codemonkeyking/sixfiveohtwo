//! A C program that starts another in its place (six_chain in sixsys.h).

use std::fs;

use six_examples::Workshop;

const FIRST: &str = r#"#include <stdio.h>
#include <sixsys.h>
int main(int argc, char* argv[])
{
    if (argc > 1) { puts("first"); }
    if (six_chain("/second", "second one two\001b") != 0) { puts("none"); }
    return 3;
}
"#;

const SECOND: &str = r#"#include <stdio.h>
static int say(int argc, char* argv[])
{
    int i;
    for (i = 0; i < argc; ++i) { printf("[%s]", argv[i]); }
    puts("");
    return argc;
}
int main(int argc, char* argv[]) { return say(argc, argv) + 4; }
"#;

/// Prints the rest of its line, without what the real one includes.
pub const ECHO: &str = "* = $0A00
  LDY #0
next:
  LDA ($AE),Y
  BEQ done
  JSR $FDED
  INY
  BNE next
done:
  LDA #$0D
  JMP $FDED
";

/// A machine with /first and /second, compiled with these options for mcc.
fn both(first: &str, second: &str) -> Workshop {
    let mut w = Workshop::with_source(SECOND);
    w = w.build(second);
    fs::rename(w.root.join("prog"), w.root.join("second")).unwrap();
    w.root.write("bin/prog.c", FIRST);
    w = w.build(first);
    fs::rename(w.root.join("prog"), w.root.join("first")).unwrap();
    w.root.write("bin/echo.asm", ECHO);
    w
}

#[test]
fn the_second_program_takes_the_place_of_the_first() {
    for (first, second) in [
        ("", ""),
        ("", "-overlay -segsize 100"),
        ("-overlay", "-overlay"),
        ("-paged", "-paged -segsize 100"),
    ] {
        let mut w = both(first, second);
        w.wants("./first x", "first\n[second][one][two b]\n");
        w.wants("echo $?", "7\n");
        // What follows on the line waits for the second one, and sees its status.
        w.wants("./first ; echo $?", "[second][one][two b]\n7\n");
        w.wants("./first || echo no", "[second][one][two b]\nno\n");
    }
}

#[test]
fn the_first_goes_on_when_there_is_no_second() {
    let mut w = both("-overlay", "");
    fs::remove_file(w.root.join("second")).unwrap();
    w.wants("./first x ; echo $?", "first\nnone\n3\n");
    w.root.write("second", "no");
    let said = w.enter("./first ; echo $?");
    assert!(said.contains("none\n3\n"), "{said}");
}
