use std::fs;

use go65_features::suite::{SKIP_LIST, TESTS, Tally, c89_tests, check, parse_skips, printed, same};
use go65_testroot::{Root, repository};

#[test]
fn the_skip_list_needs_reasons() {
    let got = parse_skips("# a comment\n\n00033 && skips a call\n00168  32-bit int\n").unwrap();
    let want = [("00033", "&& skips a call"), ("00168", "32-bit int")];
    assert_eq!(got, want.map(|(id, why)| (id.into(), why.into())).into());
    for bad in ["00033\n", "00033 \n", "00001 a\n00001 b\n"] {
        assert!(parse_skips(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn a_program_prints_between_its_command_and_the_prompt() {
    assert_eq!(printed("./t.asm\r\nhello\r\n/$ ", "./t.asm"), "hello");
    assert_eq!(printed("./t.asm\n/$ ", "./t.asm"), "");
    assert!(same("a\nb", "a\r\nb\n\n"));
    assert!(!same("a", "b"));
}

#[test]
fn tests_are_chosen_by_their_tag() {
    let root = Root::new(&[
        ("00002.c.tags", "portable\nc89\n"),
        ("00001.c.tags", "c89\n"),
        ("00003.c.tags", "c99\n"),
    ]);
    assert_eq!(c89_tests(root.path()), ["00001", "00002"]);
}

#[test]
fn the_list_has_to_match_the_results() {
    let names = ["1", "2", "3", "4"].map(String::from);
    let bad = || Some("output differs".to_owned());
    let results = [None, None, bad(), bad()];
    let skips = parse_skips("2 a\n3 b\n5 c\n").unwrap();
    let tally = check(&names, &results, &skips);
    assert_eq!((tally.passed, tally.skipped), (1, 1));
    let starts = ["2 passes now", "4: output differs", "5 is in the skip list"];
    assert_eq!(tally.failures.len(), starts.len());
    for (failure, start) in tally.failures.iter().zip(starts) {
        assert!(failure.starts_with(start), "{failure}");
    }
}

/// Without the suite it does nothing, unless C_TESTSUITE_REQUIRED is set.
#[test]
fn the_suite_passes_but_for_the_skip_list() {
    let dir = repository().join(TESTS);
    let names = c89_tests(&dir);
    if names.is_empty() {
        let required = std::env::var_os("C_TESTSUITE_REQUIRED").is_some();
        assert!(!required, "c-testsuite is not fetched");
        println!("c-testsuite is not fetched (run make c-testsuite-fetch)");
        return;
    }
    let skips = parse_skips(&fs::read_to_string(repository().join(SKIP_LIST)).unwrap()).unwrap();
    let results =
        go65_features::run::on_all_cores(&names, |name| go65_features::suite::run(&dir, name));
    let Tally {
        passed,
        skipped,
        failures,
    } = check(&names, &results, &skips);
    let failed = failures.len();
    println!("c-testsuite: {passed} passed, {skipped} skipped, {failed} failed");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
