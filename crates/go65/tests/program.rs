//! The program as it is started.
use std::io::{Read, Write};
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command, Stdio};

use go65_testroot::{Root, repository};

fn go65(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_go65"));
    command
        .args(args)
        .env("GO65_NO_WINDOW", "1")
        .env("GO65_INCLUDE", repository().join("include"));
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

fn read_until(child: &mut Child, end: &str) -> String {
    let mut text = Vec::new();
    let out = child.stdout.as_mut().unwrap();
    while !text.ends_with(end.as_bytes()) {
        let mut b = [0];
        assert_eq!(
            out.read(&mut b).unwrap(),
            1,
            "{}",
            String::from_utf8_lossy(&text)
        );
        text.push(b[0]);
    }
    String::from_utf8(text).unwrap()
}

fn interrupt(child: &Child) {
    let status = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status();
    assert!(status.unwrap().success());
}

fn type_line(child: &mut Child, line: &str) {
    let input = child.stdin.as_mut().unwrap();
    writeln!(input, "{line}").unwrap();
}

#[test]
fn an_interrupt_stops_the_program_and_then_the_session() {
    let root = Root::with_shell(&[(
        "spin.asm",
        "* = $A000\nLDA #$2B\nJSR $FFD2\nspin:\nJMP spin\n",
    )]);
    let mut child = go65(&[
        "-headless",
        "-nobeep",
        "-root",
        root.path().to_str().unwrap(),
    ])
    .spawn()
    .unwrap();
    read_until(&mut child, "/$ ");
    for _ in 0..2 {
        type_line(&mut child, "./spin.asm");
        read_until(&mut child, "+");
        interrupt(&child);
        let text = read_until(&mut child, "/$ ");
        assert!(text.ends_with("./spin.asm: interrupted\n/$ "), "{text:?}");
    }
    // No program runs, so it has its usual effect.
    interrupt(&child);
    assert_eq!(child.wait().unwrap().signal(), Some(2));
}

#[test]
fn an_output_that_is_gone_ends_the_program() {
    let mut child = go65(&["-headless", "-nobeep"]).spawn().unwrap();
    read_until(&mut child, "*");
    drop(child.stdout.take());
    type_line(&mut child, "A00");
    assert_eq!(child.wait().unwrap().signal(), Some(13));
}

#[test]
fn errors_go_to_standard_error() {
    let ran = go65(&["-build", "x"]).output().unwrap();
    assert_eq!(ran.status.code(), Some(1));
    assert_eq!(ran.stdout, b"");
    assert_eq!(ran.stderr, b"-build must be host or native, got \"x\"\n");
    let ran = go65(&["-h"]).output().unwrap();
    assert!(
        ran.status.success() && ran.stdout.starts_with(b"Usage: go65") && ran.stderr.is_empty()
    );
}
