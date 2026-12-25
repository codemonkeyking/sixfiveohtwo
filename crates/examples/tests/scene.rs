//! The files that examples/bin/xmas.c loads (ADR 0131, ADR 0132), and what it
//! does without them.

mod common;

use std::fs;
use std::io::{Cursor, Read};
use std::thread;

use common::*;
use go65_cpu::Stop;
use go65_examples::*;
use go65_sound::Mp3;

fn xmas(disc: Disc) -> Show {
    Show::image(&Compiler::Cc65.build(&bin("xmas.c")), EVENING, disc)
}

/// The scene file is what its program draws, with either compiler.
#[test]
fn the_scene_file_matches_its_program() {
    let lib = "examples/lib/xmas";
    let want = fs::read(repository().join(lib).join("scene")).unwrap();
    let source = format!("{lib}/scene.c");
    for compiler in COMPILERS {
        let mut w = Workshop::new(&repository().join(&source));
        w.root.write("prog", &compiler.build(&source)[..]);
        w.wants("./prog", "scene: done\n");
        let got = fs::read(w.root.join(&SCENE_FILE[1..])).unwrap();
        assert!(
            got == want,
            "{compiler:?}: enter ./lib/xmas/scene.c in the shell"
        );
    }
}

/// The curtain opens soon after the start, whoever compiled the program.
#[test]
fn it_starts_soon() {
    for compiler in COMPILERS {
        let mut s = Show::built(compiler, "xmas.c");
        while s.result.stop != Stop::Brk {
            s.frame();
        }
        let shown = s.cycles() - s.start;
        s.ready();
        let ready = s.cycles() - s.start;
        assert!(
            2 * shown <= HZ && 2 * ready <= 5 * HZ,
            "{compiler:?}: {shown}, {ready}"
        );
    }
}

#[test]
fn without_the_scene() {
    let whole = Disc::default().scene.unwrap();
    let part = |n: usize| Some(whole[..n].to_vec());
    // A short hem, a short page, short rods.
    for scene in [None, part(5000), part(40000), part(whole.len() - 1)] {
        let mut s = xmas(Disc {
            scene,
            ..Disc::default()
        });
        assert!((0..100).any(|_| !s.frame()), "it goes on");
        assert!(s.text().contains("xmas: cannot read the scene"));
        assert_eq!((s.memory(0x28), s.sounds(0)), (0, false));
    }
}

/// Without the songs the tree is silent, and the show still ends.
#[test]
fn without_the_songs() {
    let mut s = xmas(Disc {
        songs: None,
        ..Disc::default()
    });
    assert!((0..60 * 90).any(|_| !s.frame()), "it goes on");
    assert!(!s.sounds(0) && s.ears.borrow().notes.notes[0].is_empty());
}

/// The build that cc makes keeps the opening and the curtain in its image. It
/// plays the whole show like the cc65 build: the same notes, and the curtain
/// comes down at the end.
#[test]
fn the_paged_build_plays_the_whole_show() {
    let image = Compiler::Mcc.build(&bin("xmas.c"));
    let main = usize::from(u16::from_le_bytes([image[4], image[5]]));
    assert!(
        image[..2] == [0xff, 0xff] && image[8 + main] >= 2,
        "no segments"
    );
    let periods = |s: &Show| {
        let ears = s.ears.borrow();
        ears.notes
            .notes
            .each_ref()
            .map(|v| v.iter().map(|n| n.period).collect::<Vec<_>>())
    };
    let (host, own) = thread::scope(|scope| {
        let host = scope.spawn(|| {
            let mut s = Show::new("xmas.c");
            s.finish();
            periods(&s)
        });
        let mut s = Show::built(Compiler::Mcc, "xmas.c");
        let mut shut = false;
        while s.frame() {
            let played = !s.ears.borrow().notes.notes[0].is_empty() && !s.sounds(0);
            if played && is_curtain(s.page()[0]) {
                shut = s.page().iter().all(|&v| is_curtain(v));
            }
        }
        assert!(shut, "the curtain is not down at the end");
        assert!(
            s.disc.borrow().open.iter().all(Option::is_none),
            "a file is still open"
        );
        (host.join().unwrap(), periods(&s))
    });
    assert!(host.iter().all(|voice| !voice.is_empty()) && host == own);
}

/// The recording in the repository is one WAVPLAY takes, a minute long, with
/// quiet ends.
#[test]
fn the_whistle_recording() {
    let file = fs::read(repository().join("examples/bin/whistle.mp3")).unwrap();
    let mut mp3 = Mp3::open(Cursor::new(file)).unwrap();
    assert_eq!(mp3.rate(), 22050);
    let mut sides = Vec::new();
    mp3.read_to_end(&mut sides).unwrap();
    let left = sides
        .chunks(4)
        .map(|s| i32::from(i16::from_le_bytes([s[0], s[1]])).abs());
    let left: Vec<_> = left.collect();
    assert!(
        (60 * 22050..=60 * 22050 + 22050 / 5).contains(&left.len()),
        "{}",
        left.len()
    );
    let top = |part: &[i32]| part.iter().copied().max().unwrap();
    let ends = (top(&left[..1300]), top(&left[left.len() - 200..]));
    assert!(
        ends.0 <= 330 && ends.1 <= 330 && top(&left) >= 16000,
        "{ends:?}"
    );
}
