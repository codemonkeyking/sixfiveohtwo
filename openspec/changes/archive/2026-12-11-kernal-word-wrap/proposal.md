# Proposal

## Why

Programs print strings with CHROUT, which wraps at column 80 onto column 0 and treats `$0A` as a glyph. There is no kernal call that word-wraps a text block to a left margin and a last column.

## What Changes

- Add WRAP: NUL-terminated text, `$0A` starts a new line at the original start column, spaces are wrap points, wrap resumes at that start column. Last column defaults to 79 (the 80th column).
- Jump-table stub `$FFCF` (three bytes before CHROUT; `$FFED` already occupies the last kernal bytes). Pointer in `$0E`/`$0F`, start column in X, start row in Y, last column in A (`$00` means 79).
- Document in `include/kernal.asm`, `docs/kernal.md`, README. ADR 0050. Example print (lorem) uses WRAP.

## Capabilities

### New Capabilities

- (none)

### Modified Capabilities

- `kernal-text`: WRAP entry, calling convention, wrap rules; include file names `KWRAP` and the text pointer.
- `project-readme`: README names WRAP `$FFCF`.

## Impact

`rom/kernal.asm` (body + JMP at `$FFCF`). `include/kernal.asm`. `docs/kernal.md`. ADR 0050 and index. README. `examples/lorem.asm` (and tests that assemble it). Unit tests via `cpu.CallFromMemory` / kernal load, not the monitor session.
