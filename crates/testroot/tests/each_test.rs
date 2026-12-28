//! scripts/each-test.sh stands between cargo and a test binary. This one has
//! two tests, one that is ignored, and those in MORE. It lists them as a Rust
//! one does.
#![cfg(unix)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

use six_testroot::{Root, repository};

const BINARY: &str = r#"#!/bin/sh
case " $* " in *" --ignored "*) echo "slow: test"; exit ;; esac
for arg; do
  [ "$arg" = --list ] && printf 'good: test\nslow: test\nmod::fine: test\n%s' "$MORE" && exit
done
[ "$2" = --exact ] || exit 9
echo "ran $1" >>"$RAN"
[ "$1" != bad ] || { echo "bad failed because"; exit 101; }
"#;

/// Whether the script passed, what it printed, and the tests that ran, sorted.
fn run(more: &str) -> (bool, String, Vec<String>) {
    let root = Root::new(&[("binary", BINARY), ("ran", "")]);
    let binary = root.join("binary");
    fs::set_permissions(&binary, Permissions::from_mode(0o755)).unwrap();
    let out = Command::new("sh")
        .arg(repository().join("scripts/each-test.sh"))
        .args([binary.as_os_str(), "--quiet".as_ref()])
        .env("RAN", root.join("ran"))
        .env("MORE", more)
        .output()
        .unwrap();
    let mut ran: Vec<_> = root.read("ran").lines().map(str::to_owned).collect();
    ran.sort_unstable();
    let text = [out.stdout, out.stderr].concat();
    let text = String::from_utf8(text).unwrap();
    (out.status.success(), text, ran)
}

#[test]
fn each_test_runs_alone() {
    let (passed, out, ran) = run("");
    assert!(passed, "{out}");
    assert_eq!(ran, ["ran good", "ran mod::fine"]);
    assert!(out.contains("2 tests passed"), "{out}");
}

/// A test that began and did not end is the one that is stuck.
#[test]
fn each_test_says_that_it_begins_and_ends() {
    let (_, out, _) = run("bad: test\n");
    let at = |text: &str| {
        out.find(text)
            .unwrap_or_else(|| panic!("no {text:?}: {out}"))
    };
    for (test, end) in [
        ("good", "passed"),
        ("mod::fine", "passed"),
        ("bad", "FAILED"),
    ] {
        let begins = at(&format!("begins binary {test}\n"));
        assert!(begins < at(&format!("{end} binary {test} (")), "{out}");
    }
}

#[test]
fn a_failure_is_shown_and_the_others_run() {
    let (passed, out, ran) = run("bad: test\n");
    assert!(!passed);
    assert_eq!(ran, ["ran bad", "ran good", "ran mod::fine"]);
    assert!(out.contains("bad failed because"), "{out}");
}
