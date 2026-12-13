# 63. Monitor extension ROM at $D000 and request byte $93

Date: 2026-12-12

## Status

Accepted

Addresses superseded by [ADR 0064](0064-rom-above-d000.md).

## Context

The resident monitor (ADR 0033, 0034) still sent several jobs to Go through YIELD. `D` was disassembled on the host (request 5) and one-line `addr: MNEMONIC` deposits went through the host assembler (request 6). The host parsed `S`/`L` addresses a second time, and `StartWindow` drew the blank start page. The yield request byte was `$28`, which is also `VIDMOD`, so a GO request (1) ran the operator's program with the bitmap value in `$28`. The host's `$28 = 0` at the end of GO was the only thing that put the screen back in text mode. The `$F000` monitor segment is full (ADR 0062).

## Decision

- A fourth firmware image, `rom/monext.asm`, sits at `$D000`–`$D7FF`. It starts with a jump table (`$D000` DISLIST, `$D003` ASMLINE, `$D006` CLSCMD, `$D009` COLDCLR, `$D00C` ASMCONT) and holds the opcode tables (mnemonic index and mode per opcode, with 56 mnemonic names), the disassembler, the one-line assembler, and the screen-clear code. `computer.New` loads it after the editor.
- `D` lists in ROM, with output identical to `cpu.Disassemble`. One-line assembly, line-entry continuation, and hex deposits encode in ROM and follow the file assembler's mode rules: up to `$FF` the zero-page form is used when it exists, a branch operand is a target, and a bare `A` is the accumulator. Requests 5 and 6 are gone.
- The request byte is `$93` (`computer.ReqByte`). `$28` is only `VIDMOD`. When GO or RUN returns, the monitor calls `KTEXT` itself.
- `S`/`L` hand the host the parsed addresses at `$29`–`$2C` and the path from `$3C`.
- The window session runs the firmware clear (`COLDCLR`) instead of writing the page from Go. A terminal attach does not clear, because the text page `$0400`–`$0B7F` is ordinary memory. The new `CLS` command clears the page and prints the register line.
- `A` and `RUN` refuse files that write `$D000`–`$D7FF` as well as `$E400` and above.

## Consequences

- The host keeps only what 6502 code cannot do: files, `.asm` file assembly, GO/RUN execution control (BRK is a host stop), keys, pacing, and the default palette.
- User programs lose `$D000`–`$D7FF`. `$C100`–`$CFFF` stays free.
- Zero page `$93`–`$9F` belongs to the monitor. monext works in `$37`–`$47` and `$94`–`$9F` and saves `$00`–`$09` around kernal output, as the monitor's `COUT` does.
- A listing now costs about 160k cycles per row, mostly in kernal scrolling, as it did when the host printed through COUT. The host runs the monitor in `MonSlice` slices (`HostedOptions.Slice`), so a long `D` range never reaches `HostLimit`.
- monext fills `$D000`–`$D7F9`. The mode table is packed two to a byte to fit. The monitor segment ends at `$F7E3`.
- `try_addr_g` now keeps the line length in `$3F`. `$38`, where it used to keep it, is overwritten by `parse_addr`, so a line ending in `G` that was not `addrG` lost its text.
- `cpu.Disassemble` and `internal/assemble` stay as Go APIs. Tests compare the ROM listing and encoding with them.
