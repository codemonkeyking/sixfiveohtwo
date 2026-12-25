# Tasks

## 1. Commands

- [x] 1.1 Add tests for undo in `crates/monitor/tests/vi.rs`; see them fail; build it; verify that they pass
- [x] 1.2 The same for search
- [x] 1.3 The same for substitution, with a full buffer
- [x] 1.4 The same for `dw` `d$` `D` `cw` `c$` `cc` `C` `J`
- [x] 1.5 Add a test that `vi` ends below its row buffers

## 2. Documents and integration

- [x] 2.1 Add scenarios to `features/asm-editor.feature` and verify that they pass
- [x] 2.2 Write ADR 0146, update README, `docs/os.md`, `docs/memory-map.md` and the backlog, and update and publish the slides
- [x] 2.3 Run `make check` and `openspec validate`. Verify that both pass
