//! The monitor and the shell on a terminal or a pipe.
mod common;

use std::io::{Read, Write, pipe};
use std::net::{Shutdown, TcpListener};
use std::thread;
use std::time::Duration;

use common::*;
use six_testroot::Root;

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
fn c_programs_need_the_tools_of_the_root() {
    let root = Root::with_shell(&[("hi.c", "int main(void) { return 0; }\n")]);
    let args = ["-headless", "-root", text(root.path())];
    for cache in [None, Some(root.join("cache"))] {
        let mut world = World::typing("./hi.c\nexit\n");
        world.env.extend(cache.map(|dir| ("SIX_CACHE", dir.into())));
        world.run(&args).unwrap();
        let out = world.output();
        assert!(
            out.contains("./hi.c: no C compiler: /bin/cpp is missing"),
            "{out:?}"
        );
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

/// Runs a program or a session while a thread is on the other side of its
/// serial line, and hangs up when it has sent all, or stays. The result is the
/// output and what the other side got.
fn over_the_line(
    world: &World,
    args: &[&str],
    sends: &'static [u8],
    stays: bool,
) -> (String, String) {
    over_a_line("-serial", world, args, sends, stays)
}

/// The same with the line of this flag.
fn over_a_line(
    flag: &str,
    world: &World,
    args: &[&str],
    sends: &'static [u8],
    stays: bool,
) -> (String, String) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let other = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.write_all(sends).unwrap();
        if !stays {
            stream.shutdown(Shutdown::Write).unwrap();
        }
        let mut got = String::new();
        stream.read_to_string(&mut got).unwrap();
        got
    });
    world.run(&[&[flag, &address], args].concat()).unwrap();
    (world.output(), other.join().unwrap())
}

#[test]
fn a_program_polls_the_serial_line() {
    // Sends back three bytes, each one higher.
    let source = "* = $A000\n  LDY #3\nloop:\n  LDA $08F1\n  AND #$08\n  BEQ loop\n  LDX $08F0\n  INX\n\
        \x20 STX $08F0\n  DEY\n  BNE loop\n  RTS\n";
    let root = program(source);
    let file = at(&root, "p.asm");
    let (_, got) = over_the_line(&World::default(), &["-headless", &file], b"HAL", true);
    assert_eq!(got, "IBM");
    let err = World::default().run(&["-headless", "-serial", "127.0.0.1:1", &file]);
    let err = err.err().unwrap();
    assert!(err.starts_with("-serial: 127.0.0.1:1: "), "{err}");
}

#[test]
fn a_program_talks_to_a_railroad() {
    // Closes the turnout that it hears of.
    let source = "* = $A000\nloop:\n  LDA $08D0\n  BPL loop\n  LDA $08D2\n  STA $08D2\n  LDA $08D3\n\
        \x20 STA $08D3\n  LDA #3\n  STA $08D4\n  LDA #1\n  STA $08D5\n  RTS\n";
    let root = program(source);
    let file = at(&root, "p.asm");
    let args = ["-headless", &file];
    let says = b"FF 00 FF\n83 FE 7D # 12 thrown\n";
    let (_, got) = over_a_line("-dcc", &World::default(), &args, says, true);
    assert_eq!(got, "83 FF 7C\n");
    let err = World::default().run(&["-headless", "-dcc", "127.0.0.1:1", &file]);
    let err = err.err().unwrap();
    assert!(err.starts_with("-dcc: 127.0.0.1:1: "), "{err}");
    // In a session too.
    let root = Root::with_shell(&[("p.asm", source)]);
    let args = ["-headless", "-nobeep", "-root", text(root.path())];
    let world = World::typing("./p.asm\nexit\n");
    let (_, got) = over_a_line("-dcc", &world, &args, says, true);
    assert_eq!(got, "83 FF 7C\n");
}

#[test]
fn a_path_to_a_railroad_is_a_serial_device() {
    let root = program("* = $A000\n  RTS\n");
    let file = at(&root, "p.asm");
    for (path, why) in [
        ("/dev/no-such-device", "No such file"),
        (&file, "not a serial device"),
    ] {
        let err = World::default().run(&["-headless", "-dcc", path, &file]);
        let err = err.err().unwrap();
        assert!(
            err.starts_with(&format!("-dcc: {path}: ")) && err.contains(why),
            "{err}"
        );
    }
}

#[test]
fn the_shell_uses_the_serial_line() {
    let root = Root::with_shell(&[("a.txt", "one\ntwo\n"), ("bin/term.asm", &term())]);
    let args = ["-headless", "-nobeep", "-root", text(root.path())];
    let world = World::typing("cat a.txt > /dev/serial\nexit\n");
    let (_, got) = over_the_line(&world, &args, b"", true);
    assert_eq!(got, "one\ntwo\n");
    let world = World::typing("grep t < /dev/serial\nexit\n");
    let (out, _) = over_the_line(&world, &args, b"one\ntwo\nthree", false);
    assert!(out.contains("two\nthree"), "{out}");
    let world = World::typing("term\nexit\n");
    let (out, _) = over_the_line(&world, &args, b"hi\r\n\x07there", false);
    assert!(
        out.contains("hi\nthere\nthe other side has hung up\n"),
        "{out}"
    );
    let world = World::typing("term\nyo\n\u{4}exit\n");
    let (out, got) = over_the_line(&world, &args, b"", true);
    assert_eq!((got.as_str(), out.contains("yo")), ("yo\n", false), "{out}");
    let world = World::typing("term -e\nyo\n\u{4}exit\n");
    let (out, _) = over_the_line(&world, &args, b"", true);
    assert!(out.contains("term -e\nyo\n"), "{out}");
    let world = World::typing("term\nterm -x\ncat < /dev/serial\nexit\n");
    world.run(&args).unwrap();
    let out = world.output();
    for want in [
        "term: no serial line",
        "usage: term [-e]",
        "/dev/serial: I/O error",
    ] {
        assert!(out.contains(want), "{want}: {out}");
    }
}

fn term() -> String {
    six_testroot::program("term")
}
