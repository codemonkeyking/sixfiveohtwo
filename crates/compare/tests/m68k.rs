//! The emulator of the 68000 and 68030 beside times from the manuals. Without
//! it (`make target/compare/run`), these tests are skipped.

use std::fs;

use six_compare::m68k::{Model, run, runner};
use six_examples::Root;

/// Runs instructions and an RTS, or gives `None` without the emulator.
fn clocks(code: &[u16], model: Model) -> Option<(u16, u64)> {
    if !runner().exists() {
        eprintln!("skipped: no emulator (run make target/compare/run)");
        return None;
    }
    let root = Root::empty();
    let file = root.join("code.bin");
    let code = code.iter().chain(&[0x4e75]);
    fs::write(
        &file,
        code.flat_map(|word| word.to_be_bytes()).collect::<Vec<_>>(),
    )
    .unwrap();
    Some(run(&file, model).unwrap())
}

#[test]
fn the_68000_takes_the_clocks_of_its_manual() {
    const RTS: u64 = 16;
    for (code, result, want) in [
        // MOVEQ #5,D0 and ADD.W D0,D0: 4 each
        (&[0x7005, 0xd040][..], 10, 4 + 4),
        // MOVEQ #5,D0 and MULU D0,D0: 38, and 2 for each bit that is set in 5
        (&[0x7005, 0xc0c0], 25, 4 + 38 + 2 * 2),
        // MOVEQ #0,D0, MOVEQ #9,D1, and ten times ADDQ.W #1,D0 and DBRA D1: 4
        // and 10, and the last DBRA 14
        (
            &[0x7000, 0x7209, 0x5240, 0x51c9, 0xfffc],
            10,
            4 + 4 + 10 * 4 + 9 * 10 + 14,
        ),
        // MOVE.W #7,$2000.W: 16, and MOVE.W $2000.W,D0: 12
        (&[0x31fc, 7, 0x2000, 0x3038, 0x2000], 7, 16 + 12),
    ] {
        if let Some(got) = clocks(code, Model::M68000) {
            assert_eq!(got, (result, want + RTS), "{code:04x?}");
        }
    }
}

/// The clocks of one more turn of a loop of 1,000 with this body.
fn turn(body: &[u16], caches: bool, clocks_of_bus: u8) -> Option<u64> {
    turn_at(&[], body, caches, clocks_of_bus)
}

/// The same after these words, which move the loop.
fn turn_at(before: &[u16], body: &[u16], caches: bool, clocks_of_bus: u8) -> Option<u64> {
    let model = Model::M68030 {
        caches,
        clocks: clocks_of_bus,
    };
    let of = |turns: u16| {
        // MOVE.W #turns-1,D1, the body, and DBRA D1
        let back = (-2 * (body.len() as i16 + 1)).cast_unsigned();
        let code = [before, &[0x323c, turns - 1], body, &[0x51c9, back]].concat();
        Some(clocks(&code, model)?.1)
    };
    Some((of(2_000)? - of(1_000)?) / 1_000)
}

#[test]
fn the_68030_takes_the_clocks_of_its_manual() {
    // Section 11: DBRA 6 when taken, ADD.L D2,D2 2, and MULU.W D2,D2 28 at most.
    let add = 0xd482;
    let Some(empty) = turn(&[], true, 2) else {
        return;
    };
    assert_eq!(empty, 6);
    assert_eq!(turn(&[add], true, 2), Some(6 + 2));
    assert_eq!(turn(&[add; 5], true, 2), Some(6 + 5 * 2));
    assert_eq!(turn(&[0xc4c2], true, 2), Some(6 + 28));
    // From the caches, the speed of the memory does not matter, and without
    // them it does.
    assert_eq!(turn(&[add; 5], true, 5), Some(6 + 5 * 2));
    let (fast, slow) = (turn(&[add; 5], false, 2), turn(&[add; 5], false, 5));
    assert!(Some(16) < fast && fast < slow);
}

#[test]
fn without_caches_the_68030_takes_the_clocks_of_its_manual() {
    // Section 11, the no-cache case with bus cycles of 2 clocks: DBRA 8, ADD.L
    // and NOP 2, MULU.W 28. The manual gives an average over where the code
    // is. The emulator has it for a loop that begins in the middle of a long
    // word, and a clock less for one that begins with a long word.
    let (add, nop, mulu) = (0xd482, 0x4e71, 0xc4c2);
    for (body, want) in [
        (&[][..], 8),
        (&[add], 8 + 2),
        (&[add; 5], 8 + 5 * 2),
        (&[add; 6], 8 + 6 * 2),
        (&[nop; 5], 8 + 5 * 2),
        (&[mulu], 8 + 28),
    ] {
        let Some(got) = turn_at(&[nop], body, false, 2) else {
            return;
        };
        assert_eq!(got, want, "{body:04x?}");
        assert_eq!(turn_at(&[], body, false, 2), Some(want - 1), "{body:04x?}");
    }
}

#[test]
fn a_program_that_goes_astray_is_an_error() {
    if !runner().exists() {
        return;
    }
    let root = Root::empty();
    let file = root.join("code.bin");
    fs::write(&file, [0x4e, 0x71]).unwrap(); // a NOP and no RTS
    let err = run(&file, Model::M68000).unwrap_err();
    assert_eq!(err, "run: the program left its code");
    assert!(run(&root.join("none"), Model::M68000).is_err());
}
