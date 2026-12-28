//! Where the ROM images lie, and the shell of /bin.

use six_assemble::assemble;
use six_cpu::Cpu;
use six_osfs::{SHELL_BASE, SHELL_END};
use six_rom::*;
use six_testroot::{repository, shell};

const IMAGES: [(&str, &str); 4] = [
    ("kernal", KERNAL),
    ("monitor", MONITOR),
    ("shell", SHELL),
    ("monitor extension", MON_EXT),
];

/// Assembles a source over two different fills and reports the addresses it
/// writes, so segments that overlap or overflow show up.
fn used(source: &str) -> Vec<bool> {
    let [a, b] = [0xaa, 0x55].map(|fill| {
        let mut c = Cpu::new();
        c.core.memory.fill(fill);
        assemble(&mut c, sorted(source).as_bytes()).unwrap();
        c.core.memory
    });
    a.iter().zip(&b[..]).map(|(a, b)| a == b).collect()
}

fn assembled(source: &str) -> (Cpu, u16) {
    let mut c = Cpu::new();
    let origin = assemble(&mut c, sorted(source).as_bytes()).unwrap();
    (c, origin)
}

#[test]
fn the_image_is_its_sources() {
    let mut c = Cpu::new();
    for source in ALL {
        assemble(&mut c, sorted(source).as_bytes()).unwrap();
    }
    let (below, rom) = c.core.memory.split_at(BASE);
    assert!(
        below.iter().all(|&b| b == 0),
        "a source writes below the ROM"
    );
    let differs = (0..rom.len()).find(|&at| rom[at] != IMAGE[at]);
    let differs = differs.map(|at| format!("${:04X}", BASE + at));
    assert_eq!(
        differs, None,
        "rom/rom.bin is not its sources: run make tools"
    );
}

#[test]
fn the_shell_stays_below_the_monitor() {
    let (c, origin) = assembled(SHELL);
    assert_eq!(origin, 0xd900);
    for (addr, &b) in c.core.memory.iter().enumerate().skip(0xf000) {
        assert!(b == 0, "the shell reaches ${addr:04X}");
    }
}

/// The kernal's shape routines start at $DFD0 (ADR 0118).
#[test]
fn the_loader_ends_below_the_shapes() {
    let last = used(SHELL).iter().rposition(|&used| used).unwrap();
    assert!(last < 0xdfd0, "the loader ends at ${last:04X}");
}

/// What only the shell and the commands of /bin use is in them (ADR 0153).
#[test]
fn the_rom_holds_nothing_of_the_shell() {
    for (name, source) in IMAGES {
        let used = used(source);
        for addr in [0xd8ca, 0xea1c, 0xef33, 0xfc20] {
            assert!(!used[addr], "the {name} writes ${addr:04X}");
        }
        let (c, _) = assembled(source);
        let text = b"misplaced wildcard";
        let rom = &c.core.memory[0xd000..];
        assert!(!rom.windows(text.len()).any(|w| w == text), "{name}");
    }
}

#[test]
fn images_do_not_overlap() {
    let all = IMAGES.map(|(_, source)| used(source));
    for addr in 0..0x10000 {
        let users: Vec<&str> = IMAGES
            .iter()
            .zip(&all)
            .filter(|(_, used)| used[addr])
            .map(|(image, _)| image.0)
            .collect();
        assert!(users.len() < 2, "{users:?} at ${addr:04X}");
        if let 0x0800..=0x09ff = addr {
            assert!(users.is_empty(), "{users:?} in the I/O page");
        }
        if all[1][addr] {
            assert!(addr <= 0xf7f0, "the monitor passes YIELD at ${addr:04X}");
        }
        if all[3][addr] {
            // Its own window, bank lines (ADR 0107), the IRQ handler (ADR
            // 0113) and the beep (ADR 0114).
            let own = matches!(
                addr,
                0xd000..0xd900 | 0xe800..0xee00 | 0xefa0..=0xefae | 0xefb0..0xefc8 | 0xfffe..
            );
            assert!(own, "the monitor extension reaches ${addr:04X}");
        }
    }
    assert!(all[3][0xd000]);
}

#[test]
fn wait_and_its_neighbors_have_gaps() {
    let used = used(KERNAL);
    assert!(used[0xfca8] && used[0xfcd8]);
    let end = (0xfca8..0xfd0c).find(|&addr| !used[addr]).unwrap();
    // Its loops must stay in page $FC.
    assert!(end < 0xfcd8, "WAIT reaches ${end:04X}");
    // SLOT (ADR 0127) sits in the gap after WAIT. Free bytes on both sides show
    // that nothing has grown into it, or it into WAIT.
    for gap in [0xfca0..0xfca8, end..0xfcd8, 0xfd00..0xfd0c] {
        assert!(!used[gap.clone()].contains(&true), "{gap:04X?}");
    }
}

/// An image is assembled in one go, so a section that runs into another one of
/// the same image overwrites it without an error. This has the assembler write
/// down where each section ends, and compares them.
#[test]
fn sections_do_not_overlap() {
    for (name, source) in IMAGES {
        let mut starts = Vec::new();
        let mut marked = String::new();
        for line in source.lines() {
            let start = line.strip_prefix("* = $").filter(|hex| hex.len() == 4);
            if let Some(start) = start.and_then(|hex| usize::from_str_radix(hex, 16).ok()) {
                if !starts.is_empty() {
                    marked += &format!("zzend{}:\n", starts.len() - 1);
                }
                starts.push(start);
            }
            marked += line;
            marked += "\n";
        }
        marked += &format!("zzend{}:\n* = $1000\n", starts.len() - 1);
        for i in 0..starts.len() {
            marked += &format!("  .byte <zzend{i}, >zzend{i}\n");
        }
        let (c, _) = assembled(&marked);
        let ends = starts.iter().enumerate().map(|(i, &start)| {
            let at = 0x1000 + 2 * i;
            let end = usize::from(c.core.memory[at]) | usize::from(c.core.memory[at + 1]) << 8;
            // A section up to $FFFF ends at 0.
            if end < start { end + 0x10000 } else { end }
        });
        let mut sections: Vec<_> = starts.iter().copied().zip(ends).collect();
        sections.retain(|(start, end)| start < end);
        sections.sort_unstable();
        for pair in sections.windows(2) {
            assert!(pair[0].1 <= pair[1].0, "{name}: {pair:04X?}");
        }
    }
}

/// The bytes of $D000-$FFFF that no image writes. The minimums only go down
/// with an ADR: 0114, 0116, 0118 to 0120, 0122, 0126 to 0128, 0187. ADR 0153
/// raised them, and so did the change pack-the-rom.
#[test]
fn free_rom_does_not_shrink() {
    let all = IMAGES.map(|(_, source)| used(source));
    let free = |addr: &usize| all.iter().all(|used| !used[*addr]);
    for (name, range, least) in [
        ("ROM", 0xd000..=0xffff, 1105),
        ("monitor extension window", 0xd000..=0xd8ff, 54),
        ("shell window", 0xd900..=0xe7ff, 120),
        ("loader window", 0xe9c2..=0xedff, 93),
    ] {
        let got = range.filter(free).count();
        assert!(got >= least, "{name}: {got} free, want at least {least}");
    }
}

/// The routines the monitor shares sit at fixed addresses (ADR 0109): each is a
/// JMP in the monitor image, and each user names the address in its own source.
#[test]
fn shared_routines_sit_at_fixed_addresses() {
    let (c, _) = assembled(MONITOR);
    for (name, addr) in [
        ("HEXHI", 0xf7c0),
        ("HEXLO", 0xf7c3),
        ("HEXVAL", 0xf7c6),
        ("TOUPPER", 0xf7c9),
    ] {
        let entry = &c.core.memory[addr..addr + 3];
        let target = u16::from_le_bytes([entry[1], entry[2]]);
        assert_eq!(entry[0], 0x4c, "{name}");
        assert!((0xf000..0xf7f0).contains(&target), "{name}: ${target:04X}");
        let lines = MON_EXT.lines().chain(SHELL.lines());
        let mut users = 0;
        for line in lines {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if let [first, _, value, ..] = fields[..]
                && first == name
            {
                users += 1;
                assert!(
                    value.eq_ignore_ascii_case(&format!("${addr:04X}")),
                    "{line}"
                );
            }
        }
        assert!(users > 0, "no image names {name}");
    }
}

/// The shell and the extension reach the monitor's routines, so the monitor
/// image must never need them to run.
#[test]
fn the_monitor_does_not_call_the_shell() {
    for line in MONITOR.lines() {
        let upper = line.to_uppercase();
        let code = upper.split(';').next().unwrap();
        let fields: Vec<&str> = code.split_whitespace().collect();
        let names = fields.len() == 3 && fields[0] == "SYSOPEN";
        let calls = upper.contains("JSR $D9") || upper.contains("JMP $D9");
        assert!(!names && !calls, "{line}");
    }
}

/// The third part of /bin/sh, which starts the image (ADR 0156), ends below the
/// resident one, that inside its region (ADR 0110), and the second part below the
/// ROM (ADR 0144). The assembler lets a part run into the next, so this puts a
/// mark in place of the origins between them.
#[test]
fn the_shell_of_bin_fits() {
    let source = shell();
    let fourth = used(&source).iter().position(|&used| used).unwrap();
    assert_eq!(fourth, 0xb400);
    let mut marked = source;
    let bounds = [
        0xb800,
        usize::from(SHELL_BASE),
        usize::from(SHELL_END),
        0xd000,
    ];
    for at in &bounds[..3] {
        let origin = format!("\n* = ${at:04X}\n");
        assert_eq!(marked.matches(&origin).count(), 1);
        marked = marked.replace(&origin, "\n  .byte $FB, $F3, $FB, $F3\n");
    }
    let mut c = Cpu::new();
    assemble(&mut c, marked.as_bytes()).unwrap();
    let image = &c.core.memory[fourth..0xe000];
    let end = image.iter().rposition(|&b| b != 0).unwrap() + 1;
    let mut parts = vec![];
    let mut rest = &image[..end];
    while let Some(at) = rest.windows(4).position(|w| w == [0xfb, 0xf3, 0xfb, 0xf3]) {
        parts.push(at);
        rest = &rest[at + 4..];
    }
    parts.push(rest.len());
    println!("the fourth, third, resident and second part of the shell are {parts:?} bytes");
    let mut start = fourth;
    for (size, end) in parts.into_iter().zip(bounds) {
        assert!(start + size <= end, "{size} bytes at ${start:04X}");
        start = end;
    }
}

/// The shell's region is named in places that must agree (ADR 0110): SHBASE and
/// SHEND in the ROM, `SHELL_BASE` and `SHELL_END`, the origin of
/// examples/bin/sh.asm, and the end of programs in crt.asm.
#[test]
fn the_region_of_the_shell_is_pinned() {
    let words = |line: &str| line.split_whitespace().collect::<Vec<_>>().join(" ");
    for (name, want) in [("SHBASE", SHELL_BASE), ("SHEND", SHELL_END)] {
        let mut lines = SHELL.lines().map(words);
        assert!(
            lines.any(|line| line.starts_with(&format!("{name} = ${want:04X}"))),
            "{name}"
        );
    }
    let startup = repository().join("examples/src/lib/start.asm");
    for (text, want) in [
        (shell(), format!("* = ${SHELL_BASE:04X}")),
        (
            std::fs::read_to_string(startup).unwrap(),
            format!("MCSHELL = ${SHELL_BASE:04X}"),
        ),
    ] {
        assert!(
            text.lines().map(words).any(|line| line.starts_with(&want)),
            "{want}"
        );
    }
}
