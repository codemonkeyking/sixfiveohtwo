//! The table of scripts/gates.sh (ADR 0142), and the workflows (ADR 0184).

use std::io::Write;
use std::process::{Command, Stdio};

use six_testroot::repository;

const ALL: &str = "test lint bdd";

fn classify(files: &[&str]) -> String {
    ask("scripts/gates.sh", files)
}

/// What a script answers to `--classify` and these lines.
fn ask(script: &str, lines: &[&str]) -> String {
    let mut child = Command::new("sh")
        .arg(repository().join(script))
        .arg("--classify")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for line in lines {
        writeln!(input, "{line}").unwrap();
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

/// Lines are the conclusion of a job, its number of steps and its name.
#[test]
fn a_run_is_repeated_only_when_runners_were_missing() {
    let runner = "cancelled 0 macos";
    for (jobs, want) in [
        (
            &["success 5 changes", "success 9 lint", runner][..],
            "rerun",
        ),
        (&["skipped 0 lint", runner], "rerun"),
        (&["failure 0 macos", "cancelled 0 test"], "rerun"),
        // One that ran and failed keeps the run red anyway.
        (&["failure 13 test", runner], ""),
        (&["cancelled 3 macos"], ""),
        (&["success 5 changes", "skipped 0 macos"], ""),
        (&[], ""),
    ] {
        assert_eq!(ask("scripts/rerun.sh", jobs), want, "{jobs:?}");
    }
}

/// It may start runs, so it must not run what a pull request brings.
#[test]
fn the_rerun_uses_the_code_of_main_only() {
    let text = workflow("rerun-without-runner.yml");
    assert!(text.contains("workflow_run:"));
    assert!(text.contains("run_attempt < 3"));
    assert!(!text.contains("ref:") && !text.contains("head_"), "{text}");
}

fn workflow(name: &str) -> String {
    let path = repository().join(".github/workflows").join(name);
    std::fs::read_to_string(path).unwrap()
}

/// The owner of a tag can move it to other code (ADR 0163).
#[test]
fn the_actions_are_named_by_commit() {
    for name in ["pull-request-checks.yml", "rerun-without-runner.yml"] {
        let text = workflow(name);
        let uses: Vec<_> = text.lines().filter(|line| line.contains("uses:")).collect();
        assert!(!uses.is_empty());
        for line in uses {
            let commit = line.split('@').nth(1).unwrap_or("");
            let commit = commit.split_whitespace().next().unwrap_or("");
            let hash = commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit());
            assert!(hash, "{line}");
        }
    }
}
