mod common;

use std::path::Path;

use common::{parse, parse_to};
use six::{Build, Launch};

#[track_caller]
fn launch(args: &[&str]) -> Launch {
    parse(args).unwrap().unwrap()
}

#[test]
fn options_come_before_files() {
    let l = launch(&["-hz", "1000", "prog.asm", "-root"]);
    assert_eq!(l.hz, 1000);
    assert_eq!(l.files, [Path::new("prog.asm"), Path::new("-root")]);
    assert_eq!(launch(&["x.asm"]).hz, 0);
    assert_eq!(launch(&["--", "-hz"]).files, [Path::new("-hz")]);
    assert_eq!(
        launch(&["-", "-hz"]).files,
        [Path::new("-"), Path::new("-hz")]
    );
    assert_eq!(launch(&[]), Launch::default());
}

#[test]
fn every_option_is_taken() {
    let l = launch(&[
        "-headless",
        "--screenshot",
        "s.png",
        "-wav=a.wav",
        "-video",
        "a.mp4",
        "-cycles",
        "500",
        "-nobeep=true",
        "-nosplash",
        "-build",
        "native",
        "-root=disk",
        "-hz=0x10",
        "-dcc",
        "host:24",
        "-serial",
        "host:23",
        "-ticks=60,5,60",
        "-profile",
        "p.c",
        "-debug",
        ":4711",
    ]);
    let want = Launch {
        debug: Some(4711),
        files: vec![],
        hz: 16,
        root: Some("disk".into()),
        serial: Some("host:23".into()),
        dcc: Some("host:24".into()),
        include: None,
        headless: true,
        screenshot: Some("s.png".into()),
        ticks: vec![5, 60],
        profile: Some("p.c".into()),
        coverage: vec![],
        wav: Some("a.wav".into()),
        video: Some("a.mp4".into()),
        cycles: 500,
        no_beep: true,
        no_splash: true,
        build: Some(Build::Native),
    };
    assert_eq!(l, want);
    // An empty value is as none, and the last one counts.
    let l = launch(&[
        "-headless",
        "-headless=F",
        "-root",
        "x",
        "-root",
        "",
        "-build=",
        "-serial=",
    ]);
    assert_eq!(l, Launch::default());
}

#[test]
fn numbers_are_written_as_in_go() {
    for (text, want) in [
        ("+7", 7),
        ("-0b11", -3),
        ("0o17", 15),
        ("017", 15),
        ("0X_ff", 255),
        ("1_000", 1000),
        ("0", 0),
        ("-9223372036854775808", i64::MIN),
    ] {
        assert_eq!(launch(&["-hz", text]).hz, want, "{text}");
    }
    for text in ["", "x", "08", "0x", "1_", "_1", "1__0", "1.5", "+-1", " 1"] {
        let err = parse(&["-hz", text]).unwrap_err();
        assert_eq!(
            err,
            format!("invalid value {text:?} for flag -hz: parse error")
        );
    }
    let err = parse(&["-hz", "9223372036854775808"]).unwrap_err();
    assert!(err.ends_with("for flag -hz: value out of range"), "{err}");
}

#[test]
fn a_bad_option_prints_its_error_and_the_help() {
    for (args, want) in [
        (&["-nope"][..], "flag provided but not defined: -nope"),
        (&["--nope=1"], "flag provided but not defined: -nope"),
        (&["---hz"], "bad flag syntax: ---hz"),
        (&["-=1"], "bad flag syntax: -=1"),
        (&["-root"], "flag needs an argument: -root"),
        (
            &["-headless=2"],
            "invalid boolean value \"2\" for -headless: parse error",
        ),
    ] {
        let mut out = Vec::new();
        assert_eq!(parse_to(args, &mut out).unwrap_err(), want);
        let out = String::from_utf8(out).unwrap();
        assert!(
            out.starts_with(&format!("{want}\nUsage: six [-hz n] ")),
            "{out}"
        );
    }
}

#[test]
fn options_that_do_not_fit_print_no_help() {
    for (args, want) in [
        (
            &["-build", "gcc"][..],
            "-build must be host or native, got \"gcc\"",
        ),
        (
            &["-cycles", "0", "a.asm"],
            "-cycles must be greater than 0, got 0",
        ),
        (
            &["-cycles", "-1", "a.asm"],
            "-cycles must be greater than 0, got -1",
        ),
        (&["-cycles", "100"], "-cycles needs .asm files or -root"),
        (
            &["-root", "disk", "a.asm"],
            "-root cannot be combined with .asm files",
        ),
    ] {
        let mut out = Vec::new();
        assert_eq!(parse_to(args, &mut out).unwrap_err(), want);
        assert!(out.is_empty());
    }
}

#[test]
fn help_names_every_option() {
    for help in ["-h", "-help", "--help"] {
        let mut out = Vec::new();
        assert_eq!(
            parse_to(&["-headless", help, "-nope"], &mut out).unwrap(),
            None
        );
        let out = String::from_utf8(out).unwrap();
        for want in [
            "[-wav file.wav] [-video file.mp4] [-nobeep] [-nosplash]",
            "\n  -headless\n    \trun without a window (or set SIX_NO_WINDOW)\n",
            "\n  -hz int\n    \tCPU clock Hertz (default 1023000)\n",
            "\n  -root string\n",
        ] {
            assert!(out.contains(want), "no {want:?} in {out}");
        }
        let names = out.lines().filter(|line| line.starts_with("  -"));
        assert_eq!(names.count(), 16);
    }
}

#[test]
fn an_editor_needs_a_port_and_a_root() {
    assert_eq!(launch(&["-root", "d", "-debug=:80"]).debug, Some(80));
    assert_eq!(launch(&["-root", "d", "-debug="]).debug, None);
    for bad in ["host:80", "80", ":", ":0", ":x", ":65536", "0.0.0.0:80"] {
        let err = parse(&["-root", "d", "-debug", bad]).unwrap_err();
        assert_eq!(
            err,
            format!("-debug must be a port such as :4711, got {bad:?}")
        );
    }
    let err = parse(&["-debug", ":80"]).unwrap_err();
    assert_eq!(err, "-debug needs -root");
}
