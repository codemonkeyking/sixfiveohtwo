# Design

## Context

The monitor (`$F000`–`$F7EF`, YIELD `RTS` at `$F7F0`) is full. Its overflow code `rdkey_cur` already sits at `$EFAD`–`$EFFF`. The kernal at `$F800` has only small gaps (`$FCD5`–`$FD0B`, `$FDA7`–`$FDEC`), and the editor fills `$E400`–`$EFAC`. The free span is `$C100`–`$D7FF`. The bitmap window ends at `$9FFF`, color RAM starts at `$D800`, and soft switches are `$C0xx`. The examples load at `$0C00`.

`internal/monitor` serves these requests at `$28`: 1 GO, 2 S, 3 L, 4 quit, 5 D, 6 line-assemble, 7–10 editor, 11 A, 12 RUN. `applyGoStop` writes `$28 = 0`, and that is the only thing that puts the display back in text mode after a program.

## Goals / Non-Goals

**Goals:**
- The host keeps only what 6502 code cannot do: files, the `.asm` file assembler, GO/RUN execution control, keys, and pacing.
- ROM `D` and line assembly match the current Go output exactly, so the existing features and tests pin them.

**Non-Goals:**
- Moving GO/RUN shadow registers or the stack save into ROM. BRK is a host stop with no vector (ADR 0009/0035), so the host has to catch it.
- Moving the default palette (ADR 0028) or file assembly (ADR 0062) into ROM.
- Removing `cpu.Disassemble` or `internal/assemble`. Both stay as Go APIs.
- Undocumented opcodes and labels or expressions in line assembly.

## Decisions

1. **New image `rom/monext.asm` at `$D000`–`$D7FF`.** It is loaded by `computer.New` after the editor and exposed as `rom.MonExt()`. The monitor reaches it through a small jump table at `$D000` (`DISLINE`, `ASMLINE`, `CLSCMD`) so code can move inside the image. Alternatives: squeezing the code into kernal gaps (too small) or moving the editor (churn). `$D000` leaves `$C100`–`$CFFF` for user programs, and the image can grow down to `$C800` if 2 KiB is not enough.
2. **One shared opcode table.** 256 bytes map opcode to mnemonic index, with `$FF` for undefined. Another 256 bytes hold the mode. The 56 mnemonics take 3 bytes each. The disassembler indexes by opcode, and the assembler scans for (mnemonic, mode). That is about 680 bytes of tables, with the code estimated at 1 KiB. A Go test generates the expected table from `opcode.Lookup` and compares it with the ROM bytes, so the two cannot drift.
3. **Mode choice in the assembler** follows `internal/assemble`: parse up to 4 hex digits with an optional `$`. Values up to `$FF` take the zp, zpx, or zpy form when one exists (never for JMP or JSR). Otherwise the operand takes the absolute form. `#` means immediate, `(…,X)` / `(…),Y` / `(…)` mean the indirect modes, `A` or nothing means accumulator or implied, and the branch mnemonics use relative mode with the offset computed from the target. The listing and line-entry flow (`$1F`, `$20`/`$21`) stays as it is in `monitor.asm`. Only the encode step moves.
4. **The request byte moves to `$93`.** It is the next free zero-page byte after the cursor bytes `$90`–`$92`, and no ROM or example uses it. `computer.HostPause`, `internal/monitor`, `monitor.asm`, and `editor.asm` (`EDREQ`) all switch together. `$28` stays `VIDMOD` only.
5. **The monitor returns to text mode itself.** `go_done` and `cmd_run`'s return path call `KTEXT` (`$FFC0`) before `print_state`. `applyGoStop` stops writing `$28`.
6. **`CLS` command.** `dispatch` matches `CLS` before the hex-address path. `CLS` is not hex, so a bare `C` is unaffected, and it is not a 6502 mnemonic, so the "mnemonic without address" rejection does not fire. The body in monext does `KTEXT`, `PACKCOL = $70`, `KCLS`, then `print_state` (the monitor routine, reached through a JSR into `$F000` space), then CR. It returns to `monitor:`, which prints `* `. `StartWindow` calls the same clear (`COLDCLR`) through the CPU before attaching. The clear is not run on every `$F000` entry, because the text page `$0400`–`$0B7F` is ordinary memory that tests and terminal sessions seed before the monitor starts.
7. **S/L arguments.** The monitor already leaves start at `$29`/`$2A`, end at `$2B`/`$2C`, and the path index at `$3C` after `skipsp`. The host reads those values plus the buffer from `$3C` to `$3B`. `parseAddress` and `splitToken` are deleted, as long as A/RUN path reading can use the same `$3C` offset. If not, they stay for that use.

## Risks / Trade-offs

- [The ROM disassembler or assembler differs subtly from Go] → a table-equality test and an all-opcodes listing test compare ROM output with `cpu.Disassemble`, plus a round-trip test (assemble each listed line in ROM and compare bytes).
- [`$D000`–`$D7FF` taken from user RAM] → no example uses it. A/RUN refuse writes there, and the ADR documents the change.
- [The request-byte move breaks code that pokes `$28` as a request] → there are 29 Go references to `0x28` outside `monitor.go`. Replace them with a named `computer.ReqByte` constant in one pass.
- [Cycle charging] → the monitor's own cycles are not charged to the operator today because the shadow is restored. ROM D and assembly run in the same monitor context, so nothing changes.
