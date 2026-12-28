use std::fs;
use std::path::{Path, PathBuf};

use six_cpu::{Cpu, RunOptions, Stop};
use six_load::{PROGRAM, file, run, source};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Writes a source beside the build and assembles it as a file.
fn with_file(name: &str, body: &str) -> (Cpu, u16) {
    let path = std::env::temp_dir().join(format!("six-load-{}-{name}.asm", std::process::id()));
    fs::write(&path, body).unwrap();
    let mut c = Cpu::new();
    let origin = file(&mut c, &path);
    fs::remove_file(&path).unwrap();
    let origin = origin.unwrap();
    (c, origin)
}

#[test]
fn run_starts_at_the_origin_or_an_address() {
    let mut c = Cpu::new();
    let got = run(&mut c, "* = $A000\nLDA #$42\nRTS\n", 0).unwrap();
    assert_eq!((got.stop, c.core.a), (Stop::Rts, 0x42));
    let got = run(&mut c, "* = $2000\nBRK\nLDX #$03\nRTS\n", 0x2001).unwrap();
    assert_eq!((got.stop, c.core.x), (Stop::Rts, 3));
    assert!(run(&mut c, "ZZZ\n", 0).is_err());
}

#[test]
fn a_file_loads_at_its_origin() {
    let (mut c, origin) = with_file("round-trip", "* = $0A00\nLDY #$11\nRTS\n");
    assert_eq!(origin, PROGRAM);
    let got = c.call_from_memory(PROGRAM, RunOptions::default());
    assert_eq!((got.stop, c.core.y), (Stop::Rts, 0x11));
    assert_eq!(source(&mut c, "LDA #$01\n"), Ok(PROGRAM));
}

#[test]
fn a_missing_file_is_named() {
    let err = file(&mut Cpu::new(), Path::new("no/such.asm")).unwrap_err();
    assert_eq!(
        err.to_string(),
        "open no/such.asm: no such file or directory"
    );
}

#[test]
fn kernal_names_have_their_addresses() {
    let include = repository().join("include/kernal.asm");
    let include = include.canonicalize().unwrap();
    for (name, lines, want) in [
        ("cls", "JSR KCLS", &[0x20, 0xe7, 0xff][..]),
        ("wrap", "JSR KWRAP", &[0x20, 0xcf, 0xff]),
        (
            "graph",
            "JSR KGRAPH\nLDA BITX",
            &[0x20, 0xc3, 0xff, 0xa5, 0x12],
        ),
        ("udiv", "JSR KUDIV", &[0x20, 0xb6, 0xff]),
        ("foval", "JSR KFOVAL", &[0x20, 0x00, 0xff]),
        ("wait", "JSR KWAIT", &[0x20, 0xa8, 0xfc]),
        (
            "banks",
            "STA BANKSEL\nSTA MMCMD\nLDA #<TXCOLOR\nLDA #>TXPAL\nLDA #MMMOVE\nSTA MMDBANK\nLDA #MMCOPY\nJSR KBCOPY",
            &[
                0x8d, 0x70, 0x08, 0x8d, 0x87, 0x08, 0xa9, 0x80, 0xa9, 0x13, 0xa9, 0x03, 0x8d, 0x8b,
                0x08, 0xa9, 0x04, 0x20, 0xf0, 0xff,
            ],
        ),
        (
            "shapes",
            "JSR KOVAL\nJSR KRECT\nJSR KFRECT\nJSR KPOLY\nJSR KFPOLY\nLDA POLYPTR\nLDA POLYPTRH\nLDA POLYWRK\nLDA POLYWRKH",
            &[
                0x20, 0xf1, 0xe3, 0x20, 0xf4, 0xe3, 0x20, 0xf7, 0xe3, 0x20, 0xfa, 0xe3, 0x20, 0xfd,
                0xe3, 0xa5, 0x16, 0xa5, 0x17, 0xa5, 0x18, 0xa5, 0x19,
            ],
        ),
    ] {
        let body = format!("* = $0A00\n.include \"{}\"\n{lines}\n", include.display());
        let (c, _) = with_file(name, &body);
        assert_eq!(&c.core.memory[0x0a00..0x0a00 + want.len()], want, "{name}");
    }
}

#[test]
fn every_example_loads_at_the_program_address() {
    let mut count = 0;
    for dir in ["examples", "examples/bin"] {
        for entry in fs::read_dir(repository().join(dir)).unwrap() {
            let path = entry.unwrap().path();
            // The shell leaves what it built from C in hidden files.
            let hidden = path.file_name().unwrap().as_encoded_bytes()[0] == b'.';
            if hidden || path.extension().is_none_or(|e| e != "asm") {
                continue;
            }
            count += 1;
            let origin = file(&mut Cpu::new(), &path);
            // The image of the shell starts with its fourth part (ADR 0185).
            let shell = path.ends_with("sh.asm");
            let want = if shell { 0xb400 } else { PROGRAM };
            assert_eq!(origin, Ok(want), "{}", path.display());
        }
    }
    assert!(count > 10);
}

/// The HSV hue in degrees, with pure red at 0.
fn hue([r, g, b]: [u8; 3]) -> f64 {
    let (r, g, b) = (f64::from(r), f64::from(g), f64::from(b));
    let high = r.max(g).max(b);
    let d = high - r.min(g).min(b);
    if d == 0.0 {
        0.0
    } else if high == r && b > g {
        360.0 - 60.0 * (b - g) / d
    } else if high == r {
        60.0 * (g - b) / d
    } else if high == g {
        120.0 + 60.0 * (b - r) / d
    } else {
        240.0 + 60.0 * (r - g) / d
    }
}

/// wheel.asm walks from violet down to red, like visible light from short to
/// long wavelengths.
#[test]
fn the_wheel_is_a_spectrum() {
    let include = repository().join("include/kernal.asm");
    let include = include.canonicalize().unwrap();
    let wheel = fs::read_to_string(repository().join("examples/wheel.asm")).unwrap();
    let wheel = wheel.replacen("../include/kernal.asm", include.to_str().unwrap(), 1);
    let (c, _) = with_file("wheel", &(wheel + "\n* = $2000\n.byte <wheel, >wheel\n"));
    let base = usize::from(c.core.memory[0x2000]) | usize::from(c.core.memory[0x2001]) << 8;
    let rows = c.core.memory[base..base + 32 * 4].as_chunks::<4>().0;
    let hues: Vec<f64> = rows.iter().map(|&[r, g, b, _]| hue([r, g, b])).collect();
    assert!(rows.iter().all(|row| row[3] == 0xff));
    assert!(hues.is_sorted_by(|a, b| a >= b), "{hues:?}");
    assert!(hues[0] >= 260.0 && rows[0][2] != 0);
    let [r, g, b, _] = rows[31];
    assert!(r != 0 && g == 0 && b == 0);
}
