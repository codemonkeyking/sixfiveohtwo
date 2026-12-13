# Proposal

## Why

ADR 0033/0034 made the monitor a resident 6502 routine, but `internal/monitor` still does monitor work in Go behind YIELD. It disassembles `D` (request 5), assembles one-line `addr: MNEMONIC` deposits with the host assembler (request 6), parses `S`/`L` addresses a second time, and clears the window page before the monitor starts. Each of these is a second implementation of something the firmware should own. The yield mailbox at `$28` is also `VIDMOD`, so every request byte doubles as a video mode, and GO (request 1) runs the operator's program with `$28 = 1`, the bitmap value.

## What Changes

- `D addr` / `D start.end` lists instructions with a 6502 disassembler in ROM. YIELD request 5 and `serviceDisassemble` are removed.
- `addr: MNEMONIC operand`, line-entry continuation, and hex deposits are encoded by a 6502 mini-assembler in ROM. YIELD request 6, `serviceAssemble`, and `hexifyAsmOperand` are removed. The monitor no longer calls `internal/assemble` for a line.
- A new firmware image `rom/monext.asm` at `$D000`–`$D7FF` holds the shared opcode tables, the disassembler, and the mini-assembler. `A` and `RUN` refuse to assemble into it, as they refuse `$E400` and above. The `$F000` monitor segment is full.
- `S` and `L` pass the addresses the monitor already parsed (`$29`–`$2C`) and the path offset (`$3C`). The host reads them and no longer parses hex.
- The window session runs the firmware's clear routine (`COLDCLR`, `$D009`) instead of writing the text page from Go. A terminal session does not clear, because the page `$0400`–`$0B7F` is also ordinary memory.
- **BREAKING** (firmware ABI): the YIELD request byte moves from `$28` to `$93`. `$28` is only `VIDMOD`. A monitor command, GO, or RUN no longer changes the video mode by making a request. When GO or RUN stops, the monitor itself selects text mode, which the host does today by clearing `$28`.
- New monitor command `CLS`. It selects text mode, restores the monitor text color `$70`, clears the page, homes the cursor, and prints the register line, a newline, and the `* ` prompt. It runs entirely in ROM. A bare `C` stays a hex address.

Host services that stay in Go: file I/O (`S`, `L`, editor open/write), `.asm` file assembly for `A`/`RUN`, GO/RUN execution control (BRK is a host stop, with no vector), key input, clock pacing, and the default palette.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `hex-monitor`: a new `CLS` command; D and one-line assembly run in ROM; a new monitor-extension ROM region that A/RUN protect; S/L use addresses the monitor parsed; the firmware draws the blank window start page; the yield request byte is separate from `VIDMOD`, and the monitor returns to text mode after GO/RUN.

## Impact

- `rom/monitor.asm`, `rom/editor.asm` (request byte), new `rom/monext.asm`, `rom/firmware.go`, `rom/firmware_test.go`.
- `internal/computer` (load the new image), `internal/monitor` (drop requests 5/6 and the address parser; read `$93`; `StartWindow` no longer draws), `internal/monitor` tests that poke `$28` as a request.
- `internal/cpu` `Disassemble` stays the exported Go API (tests, tooling). The ROM output must match it byte for byte.
- `features/` monitor scenarios for D and one-line assembly should pass unchanged.
- New ADR 0063 (memory map: `$D000`–`$D7FF` firmware, request byte `$93`), README index, and AGENTS.md record list.
