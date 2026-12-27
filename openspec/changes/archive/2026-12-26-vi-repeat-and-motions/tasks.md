# Tasks

## 1. Commands

- [x] 1.1 Add tests for `e`, `f`, `t` and `%`; see them fail; build them with the key table in order of motions; verify that they pass
- [x] 1.2 Add tests for operators with each kind of motion, counts, a motion that fails, undo and more than 255 lines; see them fail; replace the nine routines by one; verify that these and the old tests pass
- [x] 1.3 Add tests for `.` after each kind of change, with counts, with typed text, with a change that is too long, and with none; see them fail; build it; verify that they pass and that `vi` ends below `$1F00`

## 2. Documents and integration

- [x] 2.1 Add scenarios to `features/asm-editor.feature` and verify that they pass
- [x] 2.2 Write ADR 0155; update the indexes, README, `docs/os.md`, `docs/memory-map.md`, the backlog and the slides
- [x] 2.3 Run all gates and `openspec validate`; verify that both pass
