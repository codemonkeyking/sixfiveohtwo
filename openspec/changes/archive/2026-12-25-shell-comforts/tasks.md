# Tasks

## 1. Completion, append and variables

- [x] 1.1 Add tests for Tab in `crates/monitor/tests/shell.rs`; see them fail; build completion in `sh.asm`; verify that they pass
- [x] 1.2 The same for `>>`, with the append flag in `crates/monitor` and `crates/osfs`
- [x] 1.3 The same for variables

## 2. Scripts

- [x] 2.1 Add tests for `sh file`: order, comments, failures, `exit`, nesting, `cd`, Ctrl+C, a long line; see them fail; build it; verify that they pass

## 3. History and editing

- [x] 3.1 Add tests for Home and End in `crates/window` and `crates/monitor`; see them fail; map the keys; verify that they pass
- [x] 3.2 Add tests for the editor and the history; see them fail; build them; verify that they pass

## 4. Documents and integration

- [x] 4.1 Add a scenario for each feature to `features/os-shell.feature` and verify that they pass
- [x] 4.2 Write ADR 0145, update `docs/os.md`, `docs/memory-map.md`, `docs/hardware.md`, README and the backlog, and update and publish the slides
- [x] 4.3 Run `make check` and `openspec validate`. Verify that both pass
