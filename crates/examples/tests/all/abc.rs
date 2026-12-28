//! abc notation to tables for tune.h (ADR 0178).

use six_examples::*;

/// A machine with the program at /prog.
fn workshop() -> Workshop {
    Workshop::new(&repository().join(bin("abc.c"))).build("")
}

/// The numbers of each table that abc prints for a tune, without the two zeros
/// at the end.
fn tables(w: &mut Workshop, abc: &str) -> Vec<Vec<u32>> {
    w.root.write("t.abc", abc);
    let out = w.enter("./prog t.abc");
    let parts = out.split("[] = {\n").skip(1);
    parts
        .map(|part| {
            let body = part.split('}').next().unwrap();
            let numbers = body.split([',', '\n', ' ']).filter(|n| !n.is_empty());
            let mut all: Vec<u32> = numbers.map(|n| n.parse().unwrap()).collect();
            assert_eq!(all.split_off(all.len() - 2), [0, 0], "{out}");
            all
        })
        .collect()
}

#[test]
fn notes_as_abc_has_them() {
    let mut w = workshop();
    for (what, abc, want) in [
        (
            "octaves",
            "K:C\nC, C c c' z",
            vec![25, 1, 37, 1, 49, 1, 61, 1, 0, 1],
        ),
        (
            "lengths",
            "L:1/8\nK:C\nC3 C/ C// C3/2",
            vec![37, 12, 37, 2, 37, 1, 37, 6],
        ),
        (
            "G major",
            "K:G\n|: F2 G/A/ :|",
            vec![43, 4, 44, 1, 46, 1, 43, 4, 44, 1, 46, 1],
        ),
        (
            "modes",
            "K:D dorian\nF [K:Em] F [K:Bb] BE [K:C lydian] F",
            vec![42, 1, 43, 1, 47, 1, 40, 1, 43, 1],
        ),
        (
            "accidentals",
            "K:C\n^F F =F | F _B, ^^C",
            vec![43, 1, 43, 1, 42, 1, 42, 1, 35, 1, 39, 1],
        ),
        ("a tie", "K:C\n^F2- | F F", vec![43, 3, 42, 1]),
        (
            "broken",
            "L:1/8\nK:C\nC>D E<F G>>A",
            vec![37, 6, 39, 2, 41, 2, 42, 6, 44, 7, 46, 1],
        ),
        (
            "a triplet",
            "L:1/8\nK:C\n(3CDE F",
            vec![37, 2, 39, 2, 41, 2, 42, 3],
        ),
        (
            "endings",
            "K:C\n|: C D |1 E :|2 F |] G",
            vec![37, 1, 39, 1, 41, 1, 37, 1, 39, 1, 42, 1, 44, 1],
        ),
        (
            "two repeats",
            "K:C\nC :: D :| E",
            vec![37, 1, 37, 1, 39, 1, 39, 1, 41, 1],
        ),
        (
            "a chord",
            "K:C\n[CEG]2 \"Am\"!f!{cd}.C (DE) % more",
            vec![37, 2, 37, 1, 39, 1, 41, 1],
        ),
        (
            "a bar of rest",
            "M:3/4\nL:1/4\nK:C\nC Z C",
            vec![37, 1, 0, 3, 37, 1],
        ),
    ] {
        assert_eq!(tables(&mut w, &format!("X:1\n{abc}\n")), [want], "{what}");
    }
}

#[test]
fn voices_and_tunes() {
    let mut w = workshop();
    let two = "X:1\nT:A Tune, No. 2\nM:4/4\nQ:1/4=120\nL:1/4\nK:C\nV:1\nC D |\nV:2\nC,2 |\nV:1\nE F\nw: la la\nV:2\nG,2\n";
    let got = tables(&mut w, two);
    assert_eq!(got, [vec![37, 1, 39, 1, 41, 1, 42, 1], vec![25, 2, 32, 2]]);
    w.wants(
        "./prog t.abc",
        "/* Made from t.abc by abc. */\n#define a_tune_no_2_tempo 30\n\
         static const unsigned char a_tune_no_2_1[] = {\n    37,1, 39,1, 41,1, 42,1,\n    0,0\n};\n\
         static const unsigned char a_tune_no_2_2[] = {\n    25,2, 32,2,\n    0,0\n};\n",
    );
    w.root.write(
        "t.abc",
        "X:1\nT:One\nQ:1/8=100\nK:C\nC\nX:2\nT:Two\nK:G\nF2\n",
    );
    w.wants(
        "./prog -s t.abc",
        "; Made from t.abc by abc.\none_tempo = 36\none:\n  .byte 37,1\n  .byte 0,0\n\n\
         two_tempo = 30\ntwo:\n  .byte 43,1\n  .byte 0,0\n",
    );
}

#[test]
fn mistakes_have_their_line() {
    let mut w = workshop();
    for (abc, want) in [
        ("K:C\nC $", "t.abc:3: unexpected '$'\n"),
        ("K:C\nC\n\"Am C", "t.abc:4: unexpected '\"'\n"),
        ("K:C\nC/0", "t.abc:3: a length of 1/0\n"),
        ("K:C\n,C", "t.abc:3: unexpected ','\n"),
        ("K:C\nV:1\nV:2\nV:3\nV:4\n", "t.abc:6: more than 3 voices\n"),
        ("Q:0\nK:C\nC", "t.abc:2: not a tempo\n"),
    ] {
        w.root.write("t.abc", format!("X:1\n{abc}\n"));
        let out = w.enter("./prog t.abc");
        assert!(out.contains(want), "{abc}: {out}");
        let out = w.enter("./prog t.abc && ./prog");
        assert!(!out.contains("usage"), "{abc}: status 0");
    }
    assert!(w.enter("./prog nope").contains("abc: cannot open nope"));
}

/// The tables of lunar are what abc makes of its tunes.
#[test]
fn the_tunes_of_lunar_come_from_abc() {
    let mut w = workshop();
    let want = std::fs::read_to_string(repository().join("examples/lib/lunar/tunes.h")).unwrap();
    w.enter("./prog lib/lunar/tunes.abc > new.h");
    assert!(
        w.root.read("new.h") == want,
        "enter abc lib/lunar/tunes.abc > lib/lunar/tunes.h"
    );
}
