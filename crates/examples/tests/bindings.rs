//! The C names of the kernal and the devices, from both compilers (ADR 0123).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::rc::Rc;

use go65_computer::bank::{HIRES_1, HIRES_2};
use go65_computer::rtc::LocalTime;
use go65_computer::sound::snd;
use go65_computer::{Computer, HostedOptions};
use go65_cpu::Stop;
use go65_examples::*;
use go65_sound::*;

/// Runs a program of internal/cc/testdata to its end,
/// from each compiler, and lets a check look at the machine.
fn both(name: &str, check: impl Fn(&mut Computer)) {
    for compiler in COMPILERS {
        let image = compiler.build(&format!("internal/cc/testdata/{name}.c"));
        let mut m = Computer::new().unwrap();
        m.cpu.bus.set_now(|| LocalTime { hour: 9, ..EVENING });
        let core = &mut m.cpu.core;
        core.memory[0x0a00..0x0a00 + image.len() - 2].copy_from_slice(&image[2..]);
        core.pc = 0x0700;
        // Its two marks tell how long something took.
        let marks = Rc::new(RefCell::new(Vec::new()));
        let log = marks.clone();
        let mut trace = move |cpu: &mut go65_cpu::Cpu<_>| {
            if cpu.core.memory[usize::from(cpu.core.pc)..][..3] == [0x8d, 0x00, 0x03] {
                log.borrow_mut().push(cpu.core.cycles);
            }
        };
        let mut options = HostedOptions {
            limit: 20_000_000,
            trace: Some(&mut trace),
            ..HostedOptions::default()
        };
        let got = m.call(0x0a00, &mut options);
        println!("{compiler:?}");
        // Without a shell nobody serves the request to close the files.
        let ended = matches!(got.stop, Stop::Rts | Stop::Pause);
        assert!(ended, "{} at ${:04X}", got.stop, m.cpu.core.pc);
        if name == "blocks" {
            let marks = marks.borrow();
            assert!(marks.len() == 2 && marks[1] - marks[0] <= 3000, "{marks:?}");
        }
        check(&mut m);
    }
}

fn pixel(m: &Computer, bank: u8, x: usize, y: usize) -> u8 {
    m.cpu.bus.bank(bank).unwrap()[y * 320 + x]
}

#[track_caller]
fn assert_pixels(m: &Computer, bank: u8, pixels: &[(usize, usize, u8)]) {
    for &(x, y, want) in pixels {
        assert_eq!(pixel(m, bank, x, y), want, "pixel {x},{y} in bank {bank}");
    }
}

#[track_caller]
fn assert_text(m: &Computer, texts: &[(usize, usize, &str)]) {
    for &(x, y, want) in texts {
        let at = 0x0400 + y * 80 + x;
        let got = &m.cpu.bus.text()[at..at + want.len()];
        assert_eq!(String::from_utf8_lossy(got), want, "column {x}, row {y}");
    }
}

fn finished(m: &Computer) {
    assert_eq!(
        m.cpu.core.memory[0x0301], 1,
        "stopped early with A={:02X}",
        m.cpu.core.a
    );
}

#[test]
fn waiting_spends_cycles_and_keeps_locals() {
    both("wait", |m| {
        assert!(m.cpu.core.cycles >= 34100, "{} cycles", m.cpu.core.cycles);
        assert_eq!(m.cpu.core.memory[0x0300], 9);
    });
}

#[test]
fn hires_characters_and_the_clock() {
    both("hchar", |m| {
        assert_eq!(m.cpu.core.memory[0x0300], 9);
        let mut cell = (8..16).flat_map(|y| (8..16).map(move |x| (x, y)));
        assert!(cell.any(|(x, y)| pixel(m, HIRES_1, x, y) == 7), "no ink");
    });
}

#[test]
fn sound_names() {
    let [one, two, three] = [0, VOICE_STRIDE, 2 * VOICE_STRIDE];
    both("sound", |m| {
        for (reg, want) in [
            (one + REG_PERIOD, 0x15),
            (one + REG_PERIOD_H, 9),
            (one, 0x41),
            (two + REG_DUTY, 0x40),
            (two + REG_PERIOD, 0x35),
            (two + REG_PERIOD_H, 7),
            (two + REG_ATTACK, 0x29),
            (two + REG_SUSTAIN, 0xa8),
            (two, 0x21),
            (three + REG_PERIOD, 0x46),
            (three + REG_PERIOD_H, 0x0f),
            (three, 0x15),
            (REG_CUTOFF, 0xe8),
            (REG_CUTOFF_H, 3),
            (REG_RESONANT, 8),
            (REG_FILTER, 0x11),
            (REG_VOLUME, 12),
            (REG_ROOM, 0xc6),
            (REG_SAMPLE_VOLUME, 4),
            (REG_SAMPLE_PERIOD, 0xc8),
            (REG_SAMPLE_PERIOD_H, 0x5c),
            (REG_SAMPLE_BLOCK, 0x56),
            (REG_SAMPLE_BLOCK + 1, 0x34),
            (REG_SAMPLE_LENGTH, 2),
            (REG_SAMPLE_LENGTH + 1, 1),
            (REG_SAMPLE_SIZE, 4),
            (REG_SAMPLE_SIZE + 3, 1),
            (REG_SAMPLE_CONTROL, 3),
            (REG_SAMPLE_HANDLE, 38),
            (REG_SAMPLE_COMMAND, 0),
        ] {
            assert_eq!(m.load(snd(reg)), want, "register {reg:02X}");
        }
    });
}

#[test]
fn blocks() {
    both("blocks", |m| {
        finished(m);
        assert_text(
            m,
            &[
                (0, 0, "the quick brown"),
                (0, 1, "ab"),
                (0, 2, "cd12"),
                (0, 3, "end"),
            ],
        );
        for y in 0..16 {
            for x in 0..16 {
                let want = if x == y { 5 } else { 3 };
                let got = (pixel(m, HIRES_1, x + 20, y + 10), pixel(m, HIRES_2, x, y));
                assert_eq!(got, (want, want), "{x},{y}");
            }
        }
    });
}

#[test]
fn shapes() {
    let pixels = [
        (100, 100, 0),
        (120, 100, 5),
        (80, 100, 5), // k_circle
        (40, 40, 6),
        (50, 40, 6),
        (50, 50, 0), // k_disc
        (200, 40, 0),
        (230, 40, 7),
        (200, 50, 7), // k_oval
        (0, 150, 8),
        (10, 160, 8),
        (5, 155, 0), // k_rect, clipped on the left
        (25, 155, 9),
        (30, 160, 9),
        (31, 160, 0), // k_frect
        (200, 110, 10),
        (200, 120, 0), // k_poly
        (260, 120, 11),
        (260, 105, 0), // k_fpoly
        (0, 0, 0),     // 17 points are too many
    ];
    both("shapes", |m| {
        finished(m);
        assert_pixels(m, HIRES_1, &pixels);
    });
}

#[test]
fn sprites() {
    let pixels = [
        (99, 50, 0),
        (100, 50, 0x29),
        (115, 65, 0x29),
        (116, 65, 0),
        (100, 66, 0),
        (100, 0, 9),
        (100, 11, 9),
        (100, 12, 0), // from the top
        (0, 100, 9),
        (11, 115, 9),
        (12, 100, 0), // from the left
        (200, 0, 0),
        (200, 44, 0),
        (200, 56, 0),
        (200, 199, 0), // off the page
        (160, 150, 0x19),
        (175, 165, 0x16),
        (170, 162, 0), // plotted and flipped
        (0, 199, 0x36),
        (1, 199, 0x39),
        (2, 199, 0), // MMRECTP
        (240, 50, 0),
        (247, 47, 0x29),
        (248, 47, 0x29),
        (246, 47, 0), // turned by 32
        (250, 0, 0x49),
        (250, 1, 0), // the bottom of a picture from the top
    ];
    both("sprites", |m| {
        finished(m);
        assert_pixels(m, HIRES_1, &pixels);
    });
}

#[test]
fn calls() {
    both("calls", |m| {
        finished(m);
        let memory = &m.cpu.core.memory;
        let result =
            |i: usize| u16::from_le_bytes([memory[0x0310 + 2 * i], memory[0x0311 + 2 * i]]);
        for (i, want) in [
            (0, 0x21),
            (1, 4),
            (2, 1 + 2 * 16 + 3 * 256 + 1),
            (5, 1),
            (6, 0),
            (7, 0xfffe),
            (8, 1),
            (9, 0xfffe),
            (10, 300),
            (11, 1),
            (12, 14),
            (13, 0xffff),
            (14, 77),
            (15, 0xff9c),
            (16, 1),
            (17, 255), // SDIV gives the remainder without its sign
            (18, 0),
            (19, 9 * 256 + 2),
            (20, 0xff),
            (21, 0xff),
            (22, 0xff),
            (23, 0xff),
        ] {
            assert_eq!(result(i), want, "result {i}");
        }
        assert_ne!(result(3), result(4), "k_rnd");
        // The page went up, down and up again, a row in all.
        assert_text(
            m,
            &[
                (5, 2, "P"),
                (0, 22, "Z"),
                (70, 9, "one two"),
                (70, 10, "three"),
            ],
        );
        let pixels = [
            (319, 199, 5),
            (256, 0, 6),
            (300, 2, 9),
            (307, 2, 2),
            (308, 2, 0),
            (10, 10, 4),
            (300, 10, 4),
            (301, 10, 0),
            (270, 100, 3),
            (282, 100, 3),
            (283, 100, 0),
            (270, 107, 0),
        ];
        assert_pixels(m, HIRES_1, &pixels);
        assert_pixels(m, HIRES_2, &pixels);
    });
}

/// Every program that includes <go65.h> holds all of go65.asm, so it stays
/// small.
#[test]
fn the_bindings_are_small() {
    let size = |include: &str| {
        let source = format!("{include}int main(void) {{ return 0; }}\n");
        Workshop::with_source(&source).build("").image().len()
    };
    let got = size("#include <go65.h>\n") - size("");
    assert!((1..=1500).contains(&got), "go65.asm is {got} bytes");
}

/// The text of a header without its comments.
fn header(path: &str) -> String {
    let text = fs::read_to_string(repository().join(path)).unwrap();
    let mut parts = text.split("/*");
    let mut out = parts.next().unwrap().to_owned();
    for part in parts {
        out += part.split_once("*/").unwrap().1;
    }
    out
}

type Names = BTreeMap<String, String>;

fn squeeze(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The macros, with what they stand for, but those that only go65_sys needs.
fn macros(text: &str) -> Names {
    let own = |name: &str| {
        let os = name.strip_prefix("OS_").unwrap_or("");
        let port = [
            "PATHPTR", "FD", "OMODE", "COUNT", "DFLAG", "IOBUF", "CWDBUF",
        ]
        .contains(&os);
        name != "GO65_H" && !port && !name.starts_with("SYS")
    };
    let define = |line: &str| {
        let rest = line.strip_prefix("#define")?.trim_start();
        let end = rest
            .find(|c: char| !c.is_alphanumeric() && c != '_')
            .unwrap_or(rest.len());
        let args = rest[end..]
            .starts_with('(')
            .then(|| rest[end..].find(')').unwrap() + 1);
        let (name, value) = rest.split_at(end + args.unwrap_or(0));
        own(name).then(|| (name.to_owned(), squeeze(value)))
    };
    text.lines().filter_map(define).collect()
}

/// The functions with their declarations.
fn prototypes(text: &str) -> Names {
    let text: String = text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|l| format!("{l}\n"))
        .collect();
    let declaration = |part: &str| {
        let part = squeeze(&part.replace("__fastcall__ ", ""));
        let (head, _) = part.split_once('(')?;
        let name = head.rsplit([' ', '*']).next()?.to_owned();
        let function = part.ends_with(')') && !part.contains(['{', '}']) && name != "go65_sys";
        function.then_some((name, part))
    };
    text.split(';').filter_map(declaration).collect()
}

/// A C source sees the same names from both compilers.
#[test]
fn the_headers_agree() {
    let host = header("include/go65.h");
    let native = header("examples/lib/mcc/go65.h");
    let (known, own) = (macros(&host), macros(&header("examples/lib/mcc/go65.def")));
    assert!(known.len() > 50, "{} macros", known.len());
    assert_eq!(known, own);
    let functions = prototypes(&native);
    assert!(functions.len() > 20, "{functions:?}");
    assert_eq!(prototypes(&host), functions);
    let tools = prototypes(&header("include/go65sys.h"));
    assert!(!tools.is_empty());
    assert_eq!(tools, prototypes(&header("examples/lib/mcc/go65sys.h")));
    let code = header("examples/lib/mcc/go65.asm") + &header("examples/lib/mcc/go65sys.asm");
    for name in functions.keys() {
        assert!(code.contains(&format!("\nF_{name}:")), "no F_{name}");
    }
}
