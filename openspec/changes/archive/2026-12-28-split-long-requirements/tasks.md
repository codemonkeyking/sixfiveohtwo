# Tasks

## 1. Specs

- [x] 1.1 Sync the deltas of the 18 specs with long requirements into `openspec/specs/`, without `pull-request-checks`; `openspec validate --specs --strict` reports no failure
- [x] 1.2 Compare with `git diff openspec/specs`: every statement of the 23 old texts is in the new ones, and the list of `#### Scenario:` lines lost none (`git diff -U0 openspec/specs | grep '^-#### '` prints nothing)

## 2. The gate, test first

- [x] 2.1 In `crates/testroot/tests/gates.rs`, expect `specs` for `openspec/` alone, `test lint bdd` for code, all four for files that are unknown or define the gates and for an empty list; see it fail with `cargo test -p six-testroot --test gates`
- [x] 2.2 Change the table in `scripts/gates.sh`, and let the hook call `make check CHECKS="$gates"`; the test of 2.1 passes, and the table for macOS gives what it gave
- [x] 2.3 Add a test that the Makefile, `.claude/hooks/install-openspec.sh` and the workflow name the same OpenSpec version, and one that the workflow has a job `specs` that the `changes` job chooses; see both fail
- [x] 2.4 Add `make specs` and `CHECKS` to the Makefile, and the job to `.github/workflows/pull-request-checks.yml`, with `specs` in every list of gates of the `changes` job; the tests of 2.3 pass
- [x] 2.5 Try `make specs`: it passes; it fails and names the spec when a requirement is made longer than 500 characters for the try; it fails with the install line when `openspec` is not on the `PATH`
- [x] 2.6 Sync the delta of `pull-request-checks`; `make specs` passes

## 3. Documents

- [x] 3.1 Write ADR 0199 and its row in `docs/adr/README.md`; the row links to the file
- [x] 3.2 Name `make specs` and the four gates in `AGENTS.md`, `README.md` and `docs/testing.md`; `grep -rn "all three"` in them finds no old text about the gates
- [x] 3.3 Update the slides `glance` (199 ADRs) and `next`, and republish these two files in the artifact; `list_files` or the publish result shows the new version

## 4. Together

- [x] 4.1 `GATES=all scripts/gates.sh` runs all four gates, and they pass

## Workflow follow-up

- Archive with `openspec archive split-long-requirements --skip-specs`, as the specs are synced.
- Tell the owner of the repository that the ruleset of `main` can require `specs`.
