//! Runs of .asm files.
mod common;

use std::rc::Rc;

use common::*;

/// Runs p.asm with this source.
fn run(world: &World, source: &str) -> Result<go65_computer::Computer, String> {
    world.run(&["-headless", &at(&program(source), "p.asm")])
}

#[test]
fn a_file_runs_and_the_program_ends() {
    let world = World::default();
    for (source, a) in [
        ("* = $A000\nLDA #$42\nRTS\n", 0x42),
        ("* = $A000\nLDA #$07\nBRK\nRTS\n", 0x07),
        ("* = $A000\nLDA #$05\n.byte $02\n", 0x05),
    ] {
        assert_eq!(run(&world, source).unwrap().cpu.core.a, a);
    }
    assert!(!world.output().contains("6502 monitor"));
}

#[test]
fn a_program_gets_keys_until_they_end() {
    let source = "* = $A000\nloop:\nJSR $FD0C\nSTA $3000\nJMP loop\n";
    let computer = run(&World::typing("1\n2"), source).unwrap();
    assert_eq!(computer.cpu.core.memory[0x3000], 0x32);
}

#[test]
fn the_first_file_is_started() {
    let root = go65_testroot::Root::new(&[
        ("a.asm", "* = $A000\nJSR $B000\nRTS\n"),
        ("b.asm", "* = $B000\nLDA #$33\nRTS\n"),
    ]);
    let args = [at(&root, "a.asm"), at(&root, "b.asm")];
    let computer = World::default().run(&["-headless", &args[0], &args[1]]);
    assert_eq!(computer.unwrap().cpu.core.a, 0x33);
}

#[test]
fn what_cannot_run_is_an_error() {
    let world = World::default();
    for (source, want) in [
        ("* = $A000\nZZZ\n", "unknown mnemonic: ZZZ"),
        ("* = $F000\nRTS\n", "p.asm writes firmware at $F000"),
        (
            "* = $A000\nLDA #1\nSTA $93\nJMP $F7F0\n",
            "program stopped: pause",
        ),
    ] {
        let err = run(&world, source).err().unwrap();
        assert!(err.ends_with(want), "{err}");
    }
    let err = world.run(&["-hz", "-5", "x.asm"]).err().unwrap();
    assert_eq!(err, "invalid clock rate: -5");
    let err = world.run(&["no.asm"]).err().unwrap();
    assert!(
        err.contains("open no.asm: no such file or directory"),
        "{err}"
    );
}

#[test]
fn a_headless_run_prints_the_page_once() {
    let page = format!("A{}", "\n".repeat(24));
    for (in_tty, out_tty, env) in [
        (false, false, false),
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let mut world = World {
            in_tty,
            out_tty,
            ..World::default()
        };
        let root = program(PRINT_A);
        let path = at(&root, "p.asm");
        if env {
            world.env.push(("GO65_NO_WINDOW", "1".into()));
            world.run(&[&path]).unwrap();
        } else {
            world.run(&["-headless", &path]).unwrap();
        }
        assert_eq!(world.output(), page, "{in_tty} {out_tty} {env}");
    }
}

#[test]
fn a_terminal_is_painted_live() {
    for headless in ["-headless", "-headless=0"] {
        let world = World {
            in_tty: true,
            out_tty: true,
            ..World::default()
        };
        world
            .run(&[headless, &at(&program(PRINT_A), "p.asm")])
            .unwrap();
        let out = world.output();
        assert!(
            out.starts_with("\x1b[H") && out.matches("\x1b[H").count() == 1,
            "{out:?}"
        );
    }
    // Nothing is painted that did not change.
    let world = World {
        in_tty: true,
        out_tty: true,
        ..World::default()
    };
    run(&world, "* = $A000\nBRK\nBRK\nRTS\n").unwrap();
    assert_eq!(world.output(), "");
}

#[test]
fn a_bitmap_prints_no_page() {
    let world = World::default();
    run(&world, "* = $A000\nLDA #1\nSTA $28\nRTS\n").unwrap();
    assert_eq!(world.output(), "");
}

#[test]
fn cycles_end_an_endless_program_at_the_same_place() {
    // Each loop draws one more letter, so the page depends on where it stopped.
    for brk in ["", "BRK\n"] {
        let source =
            format!("* = $A000\nLDA #$17\nSTA $26\nloop:\nLDA #$41\nJSR $FFD2\n{brk}JMP loop\n");
        let root = program(&source);
        let pages = [(); 2].map(|()| {
            let world = World::default();
            world
                .run(&["-headless", "-cycles", "300000", &at(&root, "p.asm")])
                .unwrap();
            world.output()
        });
        assert!(
            pages[0] == pages[1] && pages[0].contains("AAAA"),
            "{pages:?}"
        );
    }
}

/// A program that only halts is paced and shown, with no BRK and no key.
#[test]
fn a_halt_is_paced_and_shown() {
    let source = "* = $A000\nLDA #$E8\nSTA $0892\nLDA #$03\nSTA $0893\nLDA #1\nSTA $0890\n\
        lp:\nLDA #0\nSTA $28\nSTA $0896\nJMP lp\n";
    let world = World {
        in_tty: true,
        out_tty: true,
        ..World::default()
    };
    let root = program(source);
    world
        .run(&[
            "-headless",
            "-hz",
            "1000",
            "-cycles",
            "5000",
            &at(&root, "p.asm"),
        ])
        .unwrap();
    assert!(world.slept.get());
    assert!(world.output().matches("\x1b[H").count() >= 4);
}

#[test]
fn a_run_leaves_nothing_shared() {
    let world = World::default();
    run(&world, PRINT_A).unwrap();
    assert_eq!(Rc::strong_count(&world.film), 1);
}
