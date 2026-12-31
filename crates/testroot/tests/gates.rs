//! The table of scripts/gates.sh (ADR 0142, 0197, 0199), and the workflows (ADR 0184).

use std::io::Write;
use std::process::{Command, Stdio};

use six_testroot::repository;

const ALL: &str = "test lint bdd specs";
const CODE: &str = "test lint bdd";

fn classify(files: &[&str]) -> String {
    ask("scripts/gates.sh", "--classify", files)
}

/// Whether these files need the check on macOS (ADR 0197).
fn macos(files: &[&str]) -> bool {
    match ask("scripts/gates.sh", "--macos", files).as_str() {
        "true" => true,
        "false" => false,
        other => panic!("{files:?}: {other:?}"),
    }
}

/// What a script answers to an option and these lines.
fn ask(script: &str, option: &str, lines: &[&str]) -> String {
    let mut child = Command::new("sh")
        .arg(repository().join(script))
        .arg(option)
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
        (&["docs/backlog.md", "README.md", "AGENTS.md"][..], ""),
        (&["docs/processors.md", "docs/a.md"], "test"),
        (&["openspec/specs/brk/spec.md"], "specs"),
        (&["openspec/changes/x/tasks.md", "docs/a.md"], "specs"),
        (
            &["openspec/specs/brk/spec.md", "rom/kernal.asm"],
            "test bdd specs",
        ),
        (
            &["openspec/specs/brk/spec.md", "crates/cpu/src/lib.rs"],
            ALL,
        ),
        (&[".agents/skills/x.md", ".claude/skills/y.md"], ""),
        (&["crates/cpu/src/lib.rs"], CODE),
        (&["crates/sound/testdata/mono44100.mp3"], CODE),
        (&["Cargo.toml"], CODE),
        (&["Cargo.lock", "docs/a.md"], CODE),
        (&["mise.toml"], ALL),
        (&["Makefile"], ALL),
        (&["rom/kernal.asm"], "test bdd"),
        (&["include/os.asm"], "test bdd"),
        (&["examples/hello-world.asm", "docs/a.md"], "test bdd"),
        (&["examples/bin/mcc"], "test bdd"),
        (&["features/os-shell.feature"], "bdd"),
        (&["features/c-testsuite.skip"], "bdd"),
        (&["features/os-shell.feature", "rom/shell.asm"], "test bdd"),
        (
            &["features/os-shell.feature", "crates/rom/src/lib.rs"],
            CODE,
        ),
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

#[test]
fn only_what_macos_builds_differently_needs_its_check() {
    for (files, want) in [
        (&["crates/window/src/dock.rs"][..], true),
        (&["crates/speaker/src/lib.rs"], true),
        (&["crates/sound/src/lib.rs"], true),
        (&["crates/bundle/src/main.rs"], true),
        (&["crates/six/src/install.rs"], true),
        (&["crates/tty/src/lib.rs"], true),
        (&["scripts/dmg.sh"], true),
        (&["Cargo.toml"], true),
        (&["Cargo.lock", "docs/a.md"], true),
        (&["crates/cpu/Cargo.toml"], true),
        (&["Makefile"], true),
        (&["mise.toml"], true),
        (&[".github/workflows/pull-request-checks.yml"], true),
        (&["notes.txt"], true),
        (&["crates/cpu/src/lib.rs", "crates/window/src/run.rs"], true),
        (&["crates/cpu/src/lib.rs"], false),
        (&["crates/soundtest/src/lib.rs"], false),
        (&["rom/kernal.asm", "include/os.asm"], false),
        (&["examples/bin/mcc", "features/os-shell.feature"], false),
        (&["docs/a.md", "README.md", ".claude/skills/y.md"], false),
        // The app has a copy of these, whatever they say.
        (&["NOTICE", "LICENSE"], false),
        // An empty list may be one that could not be read.
        (&[], true),
    ] {
        assert_eq!(macos(files), want, "{files:?}");
    }
}

/// A crate that gets code of its own for macOS must get into the table.
#[test]
fn every_crate_with_code_for_macos_needs_its_check() {
    let out = Command::new("git")
        .args([
            "grep",
            "-lE",
            r#"cfg\(.*target_os = "macos""#,
            "--",
            "crates/*/src/*.rs",
        ])
        .current_dir(repository())
        .output()
        .unwrap();
    let files = String::from_utf8(out.stdout).unwrap();
    assert!(files.contains("crates/window/src/lib.rs"), "{files:?}");
    for file in files.lines() {
        assert!(macos(&[file]), "{file} has code for macOS only");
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
        assert_eq!(
            ask("scripts/rerun.sh", "--classify", jobs),
            want,
            "{jobs:?}"
        );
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

/// The check on macOS asks its own part of the table (ADR 0197).
#[test]
fn the_check_on_macos_has_a_choice_of_its_own() {
    let text = workflow("pull-request-checks.yml");
    let job = text.split("\n  macos:\n").nth(1).unwrap();
    assert!(job.contains("if: needs.changes.outputs.macos == 'true'"));
    assert!(text.contains("macos: ${{ steps.gates.outputs.macos }}"));
    assert!(text.contains("scripts/gates.sh --macos"));
}

/// Another version may know other rules, so all places name one (ADR 0199).
#[test]
fn one_version_of_openspec_is_pinned() {
    let pin = |file: &str, before: &str| {
        let text = std::fs::read_to_string(repository().join(file)).unwrap();
        let line = text
            .lines()
            .find_map(|line| line.trim().strip_prefix(before));
        let line = line.unwrap_or_else(|| panic!("{file} has no {before:?}"));
        line.trim().trim_matches('"').to_owned()
    };
    let version = pin(".claude/hooks/install-openspec.sh", "OPENSPEC_VERSION=");
    assert!(
        version.starts_with(|c: char| c.is_ascii_digit()),
        "{version}"
    );
    assert_eq!(pin("Makefile", "OPENSPEC_VERSION :="), version);
    let workflow = ".github/workflows/pull-request-checks.yml";
    assert_eq!(pin(workflow, "OPENSPEC_VERSION:"), version);
}

#[test]
fn the_check_of_the_specs_follows_the_table() {
    let text = workflow("pull-request-checks.yml");
    let job = text.split("\n  specs:\n").nth(1).expect("no job specs");
    assert!(job.contains("if: needs.changes.outputs.specs == 'true'"));
    assert!(job.contains("make specs"));
    assert!(text.contains("specs: ${{ steps.gates.outputs.specs }}"));
    // When the files cannot be read, and in the loop that hands on the choice.
    assert!(!text.contains("\"test lint bdd\""), "a list without specs");
    assert!(text.contains("for g in test lint bdd specs; do"));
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
