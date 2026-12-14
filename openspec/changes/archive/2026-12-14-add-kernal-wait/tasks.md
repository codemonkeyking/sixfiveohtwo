# Tasks

## 1. Kernal routine

- [x] 1.1 Find where the `$F800` block of `rom/kernal.asm` ends (assemble it and check the last address). Confirm `$FCA8` and enough bytes after it are free below `$FD0C`, or pick the fallback address and update the specs
- [x] 1.2 Write a failing `rom/firmware_test.go` (or `internal/computer`) test: WAIT with A = 0, 1, and 3 stays in the cycle bounds; X, Y, SP, `$27`, and `$C0` are kept; A = 0 on return; `$FFFA`–`$FFFF` are unchanged
- [x] 1.3 Add `* = $FCA8` WAIT to `rom/kernal.asm`, counted to 17050 cycles a jiffy, and add WAIT to the header comment's entry list
- [x] 1.4 Add `KWAIT = $FCA8` to `include/kernal.asm`, with a test that the include assembles `JSR KWAIT` to `$FCA8`

## 2. C binding

- [x] 2.1 Add `_k_wait` to `lib/go65/kernal.s` (export it, `jsr KWAIT`) and `void __fastcall__ k_wait(unsigned char jiffies);` to `include/go65.h`
- [x] 2.2 Extend `internal/cc/testdata/kernal.c` and its test: `k_wait(2)` spends at least 34100 cycles and a local survives

## 3. Behavior and docs

- [x] 3.1 Add Godog scenarios for WAIT (cycles, kept registers) to the kernal feature file
- [x] 3.2 Write ADR 0072 "Kernal WAIT in jiffies". Update `docs/adr/README.md` and the AGENTS.md record list
- [x] 3.3 Update `docs/c.md` (the `k_` list) and `docs/memory-map.md` if it lists kernal entries
- [x] 3.4 Update the deck slides `kernal`, `kcall`, and `glance` (kernal entry count, ADR count)

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, and `make bdd`, and fix any failures
