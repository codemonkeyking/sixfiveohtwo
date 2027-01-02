//! The C names of the kernal and the devices (ADR 0123).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::rc::Rc;

use six_computer::bank::{HIRES_1, HIRES_2};
use six_computer::rtc::LocalTime;
use six_computer::sound::snd;
use six_computer::{Computer, HostedOptions};
use six_cpu::Stop;
use six_examples::*;
use six_sound::*;

/// Runs a program of crates/cc/testdata to its end, and lets a check look at
/// the machine.
fn run(name: &str, check: impl Fn(&mut Computer)) {
    let image = image(&format!("crates/cc/testdata/{name}.c"));
    let mut m = Computer::new();
    m.cpu.bus.set_now(|| LocalTime { hour: 9, ..EVENING });
    let core = &mut m.cpu.core;
    core.memory[0x0a00..0x0a00 + image.len() - 2].copy_from_slice(&image[2..]);
    core.pc = 0x0700;
    // Its two marks tell how long something took.
    let marks = Rc::new(RefCell::new(Vec::new()));
    let log = marks.clone();
    let mut trace = move |cpu: &mut six_cpu::Cpu<_>| {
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
    // Without a shell nobody serves the request to close the files.
    let ended = matches!(got.stop, Stop::Rts | Stop::Pause);
    assert!(ended, "{} at ${:04X}", got.stop, m.cpu.core.pc);
    if name == "blocks" {
        let marks = marks.borrow();
        assert!(marks.len() == 2 && marks[1] - marks[0] <= 3000, "{marks:?}");
    }
    check(&mut m);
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
    run("wait", |m| {
        assert!(m.cpu.core.cycles >= 34100, "{} cycles", m.cpu.core.cycles);
        assert_eq!(m.cpu.core.memory[0x0300], 9);
    });
}

#[test]
fn hires_characters_and_the_clock() {
    run("hchar", |m| {
        assert_eq!(m.cpu.core.memory[0x0300], 9);
        let mut cell = (8..16).flat_map(|y| (8..16).map(move |x| (x, y)));
        assert!(cell.any(|(x, y)| pixel(m, HIRES_1, x, y) == 7), "no ink");
    });
}

#[test]
fn sound_names() {
    let [one, two, three] = [0, VOICE_STRIDE, 2 * VOICE_STRIDE];
    run("sound", |m| {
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
    run("blocks", |m| {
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
    run("shapes", |m| {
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
    run("sprites", |m| {
        finished(m);
        assert_pixels(m, HIRES_1, &pixels);
    });
}

#[test]
fn calls() {
    run("calls", |m| {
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

/// A program holds only what it uses of the library (ADR 0164).
#[test]
fn a_library_costs_nothing_until_it_is_used() {
    let size = |include: &str, body: &str| {
        let source = format!("{include}int main(void) {{ {body} return 0; }}\n");
        Workshop::with_source(&source).build("").image().len()
    };
    let least = size("", "");
    assert!(least <= 560, "the smallest program is {least} bytes");
    for name in ["six", "stdio", "string", "stdlib"] {
        assert_eq!(size(&format!("#include <{name}.h>\n"), ""), least, "{name}");
    }
    let one = size("#include <six.h>\n", "k_cls();") - least;
    assert!((1..=200).contains(&one), "a binding costs {one} bytes");
    let print = size("#include <stdio.h>\n", "printf(\"%d\\n\", 7);") - least;
    assert!((1..=1300).contains(&print), "printf costs {print} bytes");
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

/// The names of the registers, with their addresses.
fn registers(text: &str) -> Names {
    let define = |line: &str| {
        let (name, value) = line.strip_prefix("#define ")?.split_once(' ')?;
        let (_, address) = value.strip_prefix("(*(")?.split_once(")0x")?;
        Some((name.to_owned(), address.strip_suffix(')')?.to_owned()))
    };
    text.lines().filter_map(define).collect()
}

/// The functions with their declarations.
fn prototypes(text: &str) -> Names {
    let declaration = |part: &str| {
        let part = squeeze(part);
        let (head, _) = part.split_once('(')?;
        let name = head.rsplit([' ', '*']).next()?.to_owned();
        part.ends_with(')').then_some((name, part))
    };
    text.split(';').filter_map(declaration).collect()
}

/// C has the registers where assembly has them.
#[test]
fn the_registers_agree() {
    let registers = registers(&header("examples/lib/mcc/six.def"));
    assert!(registers.len() > 80, "{} registers", registers.len());
    let names = fs::read_to_string(repository().join("include/kernal.asm")).unwrap();
    let mut known = Names::new();
    for line in names.lines() {
        if let Some((name, value)) = line.split_once('=')
            && let Some(address) = value.trim_start().strip_prefix('$')
        {
            let address = address.split([' ', ';']).next().unwrap();
            known.insert(name.trim().into(), format!("{address:0>4}"));
        }
    }
    let mut missing: Vec<_> = Vec::new();
    for (name, address) in &registers {
        match known.get(name) {
            Some(at) => assert_eq!(at, &format!("{address:0>4}"), "{name}"),
            None => missing.push(name),
        }
    }
    assert_eq!(missing, ["OS_EXITST"], "not in kernal.asm");
}

/// Each function that a header declares is in its library, and docs/six-h.md
/// tells what it does.
#[test]
fn the_functions_are_there() {
    let functions = prototypes(&header("examples/lib/mcc/six.h"));
    assert!(functions.len() > 50, "{functions:?}");
    for small in ["sixsys", "sixpage"] {
        let part = prototypes(&header(&format!("examples/lib/mcc/{small}.h")));
        assert!(!part.is_empty());
        for (name, declared) in &part {
            assert_eq!(functions.get(name), Some(declared), "{small}");
        }
    }
    let macros = header("examples/lib/mcc/six.def");
    for line in header("examples/lib/mcc/sixpage.def").lines() {
        assert!(
            !line.starts_with("#define") || macros.contains(line),
            "{line}"
        );
    }
    let code = header("examples/src/lib/six.asm") + &header("examples/src/lib/sixsys.asm");
    let guide = fs::read_to_string(repository().join("docs/six-h.md")).unwrap();
    for (name, declared) in &functions {
        assert!(code.contains(&format!("\nF_{name}:")), "no F_{name}");
        assert!(
            squeeze(&guide).contains(declared),
            "docs/six-h.md: {declared}"
        );
    }
}
