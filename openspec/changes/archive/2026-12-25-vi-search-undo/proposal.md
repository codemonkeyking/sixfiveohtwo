# Proposal

## Why

`vi` cannot find text, change a word everywhere, or take back a mistake. A review against a small vi ranks what is missing by use, against about 1,600 free bytes below its row buffers.

| Missing | Use | Cost, estimated | |
| --- | --- | --- | --- |
| Search: `/` `?` `n` `N` | constantly | 280 bytes | built here |
| Replace: `:s` `:%s` with `g` | often | 300 | built here |
| Undo: `u` | after each mistake | 170 | built here |
| `dw` `d$` `D` `cw` `c$` `cc` `C` `J` | constantly | 230 | built here |
| `.` repeats the last change | often | 100, and a buffer for typed text | backlog |
| `e` `f` `t` `%` and `d` with any motion | often | 200 | backlog |
| Visual mode, marks, named registers | now and then | 400 and up | not planned |
| Regular expressions | now and then | 600 and up | not planned |

## What Changes

- `/text` and `?text` search forward and back, around the ends of the file; `n` and `N` repeat.
- `:s/old/new/` replaces the first match in the line, `:%s/old/new/` in every line, and a `g` at the end all of them. Text is taken literally.
- `u` takes back the last change, and `u` again brings it back.
- `dw`, `d$`, `D`, `cw`, `c$`, `cc`, `C` and `J`, with counts.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `asm-editor`: search, replace, undo, and the new edit commands.

## Impact

`examples/bin/vi.asm`, `crates/monitor/tests/vi.rs`, `features/asm-editor.feature`, README, `docs/os.md`, `docs/memory-map.md`, the backlog, the slides `vi`, `viinside`, `glance` and `next`, ADR 0146.
