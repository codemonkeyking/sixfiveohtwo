# Tasks

## 1. Compact output

- [x] 1.1 Add the pending operand and `g_flush` to `gen.c`; flush at every label, jump, call, and store.
- [x] 1.2 Add the fused helpers to `crt.asm` (push zero, one, byte, 16-bit; load and store local; load global word and byte; jump if false and true; binary operators with a byte constant) and emit them.
- [x] 1.3 Fold the cast of a constant, and compile every sample before and after; the output must match.
- [x] 1.4 Measure the self-compile size with a Go test and record it (target: code about 54 KB).

## 2. Overlays

- [x] 2.1 `.overlay n` in `internal/assemble`: segments in the result, the window check, tests for both scenarios.
- [x] 2.2 `PutBank` hook: osfs applies segments with the main-memory check; the computer stashes them in the overlay store; test the failed-load case.
- [x] 2.3 `crt.asm`: the far-call stub `MCFAR` and the overlay manager (current segment, load and restore).
- [x] 2.4 `mcc -overlay`: segment accounting by lines, `.overlay` output, `FSEG_` constants, far calls, plain `JSR` inside a segment, the too-large error.
- [x] 2.5 Move `mcc`'s own bank use below the overlay store: pool limit, macro text 4 KB, name tables down.

## 3. The self-compiled compiler

- [x] 3.1 Compile `mcc` with `-overlay`; fix what stops it from loading or running.
- [x] 3.2 Run it on `hello.c` and compare with the cc65-built output; count segment loads and reorder functions if they pass 20,000.

## 4. Finish

- [x] 4.1 `features/mini-c.feature` scenarios for each new requirement, and the assembler and os-filesystem scenarios.
- [x] 4.2 ADR 0091 and its index entries; `docs/mini-c.md`, `docs/memory-map.md`, `docs/os.md`; deck sources `glance`, `next`, `memmap`, `examples`.
- [x] 4.3 Run `make test`, `make lint` and `make bdd`.
