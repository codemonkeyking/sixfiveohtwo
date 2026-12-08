# Design

## Context

See proposal.md Why. `handleLine` in `monitor.js` parses every command. `createComputer` assembles `rom/kernal.asm` at `$F800`. The text body ends at `$F9E2`. `$FD0C` is empty (Apple ][ `RDKEY`). `$FFD8`–`$FFE6` is a 15-byte gap; `$F000`–`$F7FF` is free RAM. `runFromMemory` stops on RTS, BRK, an unknown opcode, or `GO_LIMIT` (1048576). It cannot block on stdin. Cucumber calls `handleLine` on a bare `createCpu()`.

## Goals / Non-Goals

**Goals:**

- `rom/monitor.asm` owns command parsing, dumps, deposits, and messages. `monitor.js` is the host adapter. `cpu.js` still does not import readline.
- `RDKEY` works for the monitor and for a program that JSRs `$FD0C`.

**Non-Goals:**

- Apple `L` disassemble, move, verify, hex math, mini-assembler.
- Raw tty mode. The session still reads a line; the adapter feeds those bytes to `RDKEY`.
- Moving the text kernal out of `$F800`–`$FFEF`.

## Decisions

- **`RDKEY` at `$FD0C`.** `LDA $27` / take the key / `AND #$7F` / `STA` zero / `RTS`. `$00` in `$27` means empty. Any other value has bit 7 set and the key in bits 0–6. No echo. Alternative: a JMP at `$FFD8` — rejected; `$FD0C` is free and is the Apple entry. Alternative: spin until the latch fills — rejected; a spin hits `GO_LIMIT`.
- **Pause before the instruction.** `runFromMemory(cpu, resume, options)` gains an optional third argument. `options.pause(cpu)` true means return `{stop: "pause"}` with PC unchanged and the instruction not run. `options.limit` overrides `GO_LIMIT` for that call only. Omitted options keep today’s behavior. `computer.js` runs the loop: pause at `$FD0C` with `$27 == 0` stores `readKey() | $80` and resumes; pause at `$F7F0` with `$28 != 0` performs the host request.
- **`$F7F0` is `RTS`.** The monitor `JSR`s it with a request in `$28` (`1` GO, `2` save, `3` load, `4` quit). The runner pauses before that `RTS`, services the request, clears `$28`, then lets `RTS` return. Addresses for GO and save sit at `$29`/`$2A` and `$2B`/`$2C`.
- **GO stays `callFromMemory`.** The ROM only parses the address and yields. The adapter copies the operator registers in, calls `callFromMemory`, and writes the stop (`$2D`: 0 RTS, 1 BRK, 2 unknown; opcode at `$2E`). Same RTS / BRK / unknown rules as now. A program reached by GO that JSRs `$FD0C` uses the same `readKey`.
- **Operator shadow lives in the adapter.** Printable fields are copied to `$2F`–`$36` (A, N, Z, PC low/high, cycles on 3 bytes) before the ROM prints `R` or the post-GO line. `handleLine` copies the shadow back onto the cpu object before returning, so a non-GO command leaves A, flags, PC, and cycles as they were. Monitor instructions are not added to that total.
- **Line buffer `$0200`.** The ROM calls `RDKEY` until `$0D`, echoes accepted bytes through `$FDED`, stores the rest at `$0200`, length in `$3B`. Backspace (`$08` or `$7F`) drops one byte. CR is not stored. The adapter queues the typed line plus `$0D`, then runs until `$FD0C` pauses with the queue empty (the next prompt).
- **Stdout lines stay the current strings.** The ROM prints dumps as `$AAAA: BB BB` (8 bytes per row, wrapping), `formatState`’s sentence, `invalid command: …`, `BRK stopped execution`, and `unimplemented opcode $xx`, all via `$FDED`. The adapter records A at `$FDED` and `$FFD2`, drops a prompt line that is only `*`, and turns those three error sentences into `result.error`. File failures stay the host exception with empty lines. The readline prompt in `index.js` stays `* `.
- **Images.** `createComputer` assembles `rom/monitor.asm` at `$F000` after the kernal. `handleLine` does the same load, plus the default palette, when `$FD0C` is still `$00`, so a bare cpu can take a command. It does not touch the operator shadow. An alternate kernal path is still the caller’s kernal; the monitor image is always the default one. The monitor must end at or before `$F7EF` so `$F7F0` stays the yield `RTS`.
- **Hosted step budget.** A dump of the whole address space is more than `GO_LIMIT` instructions. The adapter passes a higher `options.limit` while the PC is in the monitor. User GO keeps `GO_LIMIT`.

## Risks / Trade-offs

- [Monitor code overruns `$F7EF`] → Shrink the printer or lower the origin in the same change and update the map. Do not enter `$F800`.
- [COUT capture includes the prompt] → Drop a line that is only `*` before returning `lines`.
- [First command on a bare cpu writes `$E000`, `$F000`, and `$F800`] → Same bytes `createComputer` already writes. Operator registers stay put.
- [Alt kernal fixture has no `RDKEY`] → Only the default kernal image must implement `$FD0C`. The fixture test still only checks `$FFD2` and `$FFFA`.

## Migration Plan

Ship the ROM, `RDKEY`, and the adapter together. ADR 0033 supersedes ADR 0008’s decision that `monitor.js` owns parsing; 0008’s session split stays. Rollback is the previous `monitor.js` parser and an empty `$F000`.
