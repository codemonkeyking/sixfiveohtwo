# 49. Documented assembly sources, includes, and named constants

Date: 2026-12-11

## Status

Accepted

## Context

Example programs repeated kernal jump-table and zero-page hex. The assembler can splice another source file with `.include "path"`. Three-letter `=` names are rejected because they match mnemonics (`CLS`, `INK`, `RND`). Firmware lives in `rom/kernal.asm`; user programs need a comment-and-constant file, not those instruction bodies.

## Decision

`examples/` and `include/` 6502 sources must:

- Start with comments that say what the file is for. Named routines and data tables in examples get a comment that states their role.
- `.include` shared files such as `include/kernal.asm` instead of repeating kernal JSR addresses and kernal zero-page locations.
- Define `=` names for immediates and addresses they use, and use those names at instruction sites. Hex belongs on the `=` lines.

`=` labels that match `^[A-Za-z]{3}$` stay illegal. Use `KCLS` for CLS, `KRND` for RND, `FGINK` rather than `INK`.

`rom/kernal.asm` and `rom/monitor.asm` remain firmware images. They are not required to include `include/kernal.asm`.

## Consequences

- New example programs include `../include/kernal.asm` and name their own constants.
- Changing a kernal vector or ZP slot is done in firmware and in `include/kernal.asm` together.
- AGENTS.md points at this record when writing `.asm`.
