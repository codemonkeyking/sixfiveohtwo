# Proposal

## Why

Printing costs about 300 cycles a character (a 74-character line: 21,994 through COUT, 29,151 through WRAP), because every glyph goes to the text bank alone. Drawing has the same problem: a hires character takes 9,526 to 18,634 cycles, and the train in `xmas` needs 38 separate row copies a step. The memory manager could do this work in blocks, but it cannot copy or clear main memory, or move a rectangle.

## What Changes

- The memory manager gains four commands: move main memory, fill main memory, copy a rectangle, and copy a rectangle but skip one see-through color. Four new registers at `$0860`–`$0865` hold the row count, a stride for each side and the skipped color. A rectangle's source can be main memory or any bank.
- The kernal gains four entries in a second jump table at `$E400`: `PRINT` (NUL-terminated string), `PRINTN` (string with a length), `MCOPY` and `MFILL`. They are kernal entries, not OS syscalls, so they work without a mounted root.
- `PRINT` and `PRINTN` print a run of plain characters with one copy and one fill. They wrap, scroll, color, handle control characters and follow redirection as COUT does, and also take a line feed as a new line.
- CHROUT, WRAP and HCHAR do the same as before in far fewer cycles.
- The shell, `echo`, C `write()` (so `printf` and `puts`) and mini-C `puts` print through the new entries. `xmas` moves its train with one command a step.
- `include/kernal.asm` and `include/go65.h` name the new entries, registers and helpers.
- Cycle costs are measured before and after, and tests hold the new limits.

Not included: sprites (backlog item 1), filled shapes and FOVAL (item 11), and moving the train over scenery.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `memory-manager`: main-memory move and fill, rectangle copy with an optional see-through color, their registers, and which commands are refused; the MCOPY and MFILL entries.
- `kernal-text`: PRINT and PRINTN, cycle limits for printing, and where kernal code may live.
- `hires-font`: a cycle limit for HCHAR.
- `c-runtime`: C bindings, and console output in blocks.
- `christmas-demo`: the train moves with one command a step.
- `firmware-rom`: the free-ROM rule allows for the new kernal routines.

## Impact

- Code: `internal/computer/mm.go` and `bank.go`, `rom/kernal.asm`, `rom/free_test.go`, `include/`, `lib/go65/`, `examples/bin/{sh,echo}.asm`, `examples/bin/xmas.c`, `examples/lib/mcc/stdio.asm`.
- Memory map: I/O slot `$0860` and ROM from `$E400` are taken, so `docs/memory-map.md`, `docs/hardware.md`, `docs/kernal.md` and the deck change. ADR 0116 records the decisions.
- Compatibility: existing entries keep their addresses and results. Programs that pace themselves on printing or HCHAR run faster.
- No new dependency.
