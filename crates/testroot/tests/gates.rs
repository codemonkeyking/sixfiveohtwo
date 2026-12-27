//! The table of scripts/gates.sh (ADR 0142).

use std::io::Write;
use std::process::{Command, Stdio};

use six_testroot::repository;

const ALL: &str = "test lint bdd";

fn classify(files: &[&str]) -> String {
    let mut child = Command::new("sh")
        .arg(repository().join("scripts/gates.sh"))
        .arg("--classify")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for file in files {
        writeln!(input, "{file}").unwrap();
    }
    drop(input);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

#[test]
fn the_changed_files_choose_the_gates() {
    for (files, want) in [
        (
            &[
                "docs/backlog.md",
                "openspec/specs/brk/spec.md",
                "README.md",
                "AGENTS.md",
            ][..],
            "",
        ),
        (&[".agents/skills/x.md", ".claude/skills/y.md"], ""),
        (&["crates/cpu/src/lib.rs"], ALL),
        (&["crates/sound/testdata/mono44100.mp3"], ALL),
        (&["Cargo.toml"], ALL),
        (&["Cargo.lock", "docs/a.md"], ALL),
        (&["mise.toml"], ALL),
        (&["Makefile"], ALL),
        (&["rom/kernal.asm"], "test bdd"),
        (&["include/os.asm"], "test bdd"),
        (&["examples/hello-world.asm", "docs/a.md"], "test bdd"),
        (&["examples/bin/mcc"], "test bdd"),
        (&["features/os-shell.feature"], "bdd"),
        (&["features/c-testsuite.skip"], "bdd"),
        (&["features/os-shell.feature", "rom/shell.asm"], "test bdd"),
        (&["features/os-shell.feature", "crates/rom/src/lib.rs"], ALL),
        (&[".github/workflows/pull-request-checks.yml"], ALL),
        (&["scripts/gates.sh", "docs/a.md"], ALL),
        (&[".husky/pre-commit"], ALL),
        (&["notes.txt"], ALL),
        (&["docs/a.md", "notes.txt"], ALL),
        // An empty list may be one that could not be read.
        (&[], ALL),
    ] {
        assert_eq!(classify(files), want, "{files:?}");
    }
}

/// The owner of a tag can move it to other code (ADR 0163).
#[test]
fn the_actions_are_named_by_commit() {
    let path = repository().join(".github/workflows/pull-request-checks.yml");
    let text = std::fs::read_to_string(path).unwrap();
    let uses: Vec<_> = text.lines().filter(|line| line.contains("uses:")).collect();
    assert!(!uses.is_empty());
    for line in uses {
        let commit = line.split('@').nth(1).unwrap_or("");
        let commit = commit.split_whitespace().next().unwrap_or("");
        let hash = commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit());
        assert!(hash, "{line}");
    }
}
