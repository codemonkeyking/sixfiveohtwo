//! The monitor and the shell on a terminal or a pipe.
mod common;

use std::io::{Write, pipe};
use std::thread;
use std::time::Duration;

use common::*;
use go65_testroot::Root;

#[test]
fn the_monitor_starts_without_files() {
    for (in_tty, banner) in [(true, "6502 monitor\n"), (false, "")] {
        let world = World {
            in_tty,
            ..World::typing("R\nA00.A02\n")
        };
        world.run(&["-headless", "-nobeep"]).unwrap();
        let out = world.output();
        assert!(
            out.starts_with(&format!("{banner}*"))
                && out.contains("PC=$F000")
                && out.contains("0A00: 00 00 00"),
            "{out:?}"
        );
    }
}

#[test]
fn a_session_waits_for_its_input() {
    let (reader, mut writer) = pipe().unwrap();
    let typing = thread::spawn(move || {
        thread::sleep(Duration::from_millis(50));
        writer.write_all(b"A00\n").unwrap();
    });
    let world = World::default();
    let mut system = world.system();
    system.input = Box::new(reader);
    parse(&["-headless"]).unwrap().unwrap().run(system).unwrap();
    typing.join().unwrap();
    assert!(world.output().contains("0A00: 00"));
}

#[test]
fn a_root_boots_the_shell() {
    let root = Root::with_shell(&[("a.txt", "hi\n")]);
    let world = World {
        in_tty: true,
        ..World::typing("cat a.txt\nmkdir src\nexit\n")
    };
    world.run(&["-root", text(root.path())]).unwrap();
    let out = world.output();
    assert!(
        out.contains("/$ cat a.txt\nhi\n/$ ") && !out.contains("6502 monitor"),
        "{out:?}"
    );
    assert!(root.join("src").is_dir());
}

#[test]
fn a_root_that_is_none_is_an_error() {
    let root = Root::empty();
    let missing = at(&root, "nope");
    let err = World::default().run(&["-root", &missing]).err().unwrap();
    assert_eq!(
        err,
        format!("-root: stat {missing}: no such file or directory")
    );
}

#[test]
fn the_shell_compiles_c_with_the_toolchain() {
    let root = Root::with_shell(&[("hi.c", "int main(void) { return 0; }\n")]);
    let args = ["-headless", "-cc65", "/nowhere", "-root", text(root.path())];
    for cache in [None, Some(root.join("cache"))] {
        let mut world = World::typing("./hi.c\nexit\n");
        world
            .env
            .extend(cache.map(|dir| ("GO65_CACHE", dir.into())));
        world.run(&args).unwrap();
        let out = world.output();
        assert!(out.contains("./hi.c: cc65 not found: /nowhere"), "{out:?}");
    }
}

#[test]
fn only_a_headless_shell_builds_on_the_host() {
    // These tools return at once, so a native build prints nothing.
    let tool = "\0\x0a\x60";
    let root = Root::with_shell(&[
        ("p.asm", PRINT_A),
        ("bin/run", tool),
        ("bin/cc", tool),
        ("bin/asm", tool),
    ]);
    let run = |args: &[&str]| {
        let world = World::typing("./p.asm\nexit\n");
        world
            .run(&[args, &["-nobeep", "-root", text(root.path())]].concat())
            .unwrap();
        world.output().contains("./p.asm\nA")
    };
    assert!(run(&["-headless"]));
    assert!(run(&["-build", "host"]));
    assert!(!run(&["-headless", "-build", "native"]));
    assert!(!run(&[]));
}

/// A program that ends on any key runs to the bound: the end of piped input is
/// not a key.
#[test]
fn cycles_bound_a_session() {
    let source = "* = $A000\nLDA #$41\nJSR $FFD2\nlp:\nBRK\nLDA $27\nBPL lp\nLDA #$42\nJMP $FFD2\n";
    let root = Root::with_shell(&[("p.asm", source)]);
    let world = World::typing("./p.asm\n");
    let args = [
        "-headless",
        "-cycles",
        "2000000",
        "-root",
        text(root.path()),
    ];
    let cycles = world.run(&args).unwrap().cpu.core.cycles;
    assert!((2_000_000..2_200_000).contains(&cycles), "{cycles}");
    assert!(world.output().ends_with("p.asm\nA"), "{:?}", world.output());
}
