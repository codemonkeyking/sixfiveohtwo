//! How fast the code of mcc is, and how large (ADR 0203).

use std::thread;

use six_examples::{Workshop, repository};

/// The cycles of one run of a loop of speed.c, which has to give `result`.
fn cycles(workshop: &mut Workshop, name: &str, result: &str) -> u64 {
    let mut run = |times: u64| {
        let start = workshop.cycles();
        workshop.wants(&format!("./prog {name} {times:02}"), &format!("{result}\n"));
        workshop.cycles() - start
    };
    (run(11) - run(1)) / 10
}

#[test]
fn loops_are_fast() {
    let source = repository().join("examples/mcc/speed.c");
    let mut workshop = Workshop::new(&source).build("");
    let mut slow = Vec::new();
    for (name, result, most) in [
        ("sieve", "172", 450_000),
        ("quick", "188", 12_000),
        ("plain", "188", 41_000),
    ] {
        let took = cycles(&mut workshop, name, result);
        println!("{name}: {took} cycles");
        if took > most {
            slow.push(format!("{name} takes {took} cycles, not {most}"));
        }
    }
    assert!(slow.is_empty(), "{slow:?}");
}

/// Cycles and bytes, without and with `register`.
type Costs = [(u64, usize); 2];

/// The benchmarks of examples/mcc/bench: their result, then the cycles and the
/// bytes of the image, as they are and with `register` for REGISTER.
const BENCH: [(&str, &str, Costs); 8] = [
    ("calls", "98", [(146_327, 2_498), (144_327, 2_744)]),
    ("crc", "533", [(317_119, 2_638), (199_580, 2_768)]),
    ("matrix", "300", [(1_057_324, 2_759), (1_017_637, 2_852)]),
    ("queens", "4", [(251_835, 2_641), (229_286, 2_773)]),
    ("records", "546", [(64_420, 2_623), (34_221, 2_745)]),
    ("sieve", "172", [(1_798_846, 2_548), (279_799, 2_594)]),
    ("sort", "1527", [(867_705, 3_169), (459_111, 3_422)]),
    ("strings", "421", [(122_407, 2_843), (15_515, 2_927)]),
];

/// Builds a benchmark and gives its result, the cycles of a run, and its bytes.
fn bench(name: &str, class: &str) -> (String, u64, usize) {
    let path = repository().join(format!("examples/mcc/bench/{name}.c"));
    let source = std::fs::read_to_string(path).unwrap();
    let source = source.replace("REGISTER ", class);
    let mut workshop = Workshop::with_source(&source).build("");
    let bytes = workshop.image().len();
    let mut run = |times: u64| {
        let start = workshop.cycles();
        let out = workshop.enter(&format!("./prog {times}"));
        let result = out.lines().nth(1).unwrap_or_default().to_owned();
        (result, workshop.cycles() - start)
    };
    let ((result, one), (again, three)) = (run(1), run(3));
    assert_eq!(result, again, "{name}");
    (result, (three - one) / 2, bytes)
}

/// Prints a table. Neither number may get worse by more than 2%.
#[test]
fn benchmarks_keep_their_speed_and_size() {
    let worse: Vec<_> = thread::scope(|scope| {
        let start = |(name, want, known): (&'static str, &'static str, Costs)| {
            scope.spawn(move || {
                let mut worse = Vec::new();
                for (class, (cycles, bytes)) in ["", "register "].into_iter().zip(known) {
                    let (result, took, size) = bench(name, class);
                    println!("{name:8} {class:9} {took:9} cycles {size:6} bytes, gives {result}");
                    if result != want || took > cycles + cycles / 50 || size > bytes + bytes / 50 {
                        worse.push(format!(
                            "{name} {class}gives {result}, not {want}, in {took} cycles, \
                             not {cycles}, with {size} bytes, not {bytes}"
                        ));
                    }
                }
                worse
            })
        };
        let runs: Vec<_> = BENCH.into_iter().map(start).collect();
        let ended = runs.into_iter().map(|run| run.join().unwrap());
        ended.flatten().collect()
    });
    assert!(worse.is_empty(), "{}", worse.join("\n"));
}

/// The programs that are near the end of their memory have not grown since
/// before ADR 0203. A change of their source changes the number.
#[test]
fn large_programs_have_not_grown() {
    let sizes = [
        ("chess", 28_578),
        ("lunar", 27_524),
        ("rails", 40_422),
        ("sudoku", 28_815),
        ("xmas", 19_268),
    ];
    let grown: Vec<_> = thread::scope(|scope| {
        let start = |(name, most): (&'static str, usize)| {
            scope.spawn(move || {
                let source = repository().join(format!("examples/bin/{name}.c"));
                let size = Workshop::new(&source).build("").image().len();
                println!("{name}: {size} bytes");
                (size > most).then(|| format!("{name} has {size} bytes, not {most}"))
            })
        };
        let builds: Vec<_> = sizes.into_iter().map(start).collect();
        let ended = builds.into_iter().map(|build| build.join().unwrap());
        ended.flatten().collect()
    });
    assert!(grown.is_empty(), "{grown:?}");
}

/// The cycles of `mcc` with its second half, from the command to the prompt.
fn compiling(name: &str) -> u64 {
    let mut workshop = Workshop::new(&repository().join(name));
    workshop.enter("cpp bin/prog.c > bin/.prog.i");
    let start = workshop.cycles();
    workshop.wants("mcc bin/.prog.i", "");
    workshop.cycles() - start
}

/// As one program, `mcc` took these cycles; as two it may take 10% more for a
/// large source (ADR 0206). For a small one the second load counts more, and the
/// number is only shown.
#[test]
fn compiling_takes_little_longer_than_in_one_program() {
    let small = compiling("examples/mcc/hello.c");
    println!("hello.c: {small} cycles");
    let large = compiling("examples/bin/xmas.c");
    println!("xmas.c: {large} cycles");
    assert!(
        large <= 297_326_179 / 10 * 11,
        "xmas.c takes {large} cycles"
    );
}
