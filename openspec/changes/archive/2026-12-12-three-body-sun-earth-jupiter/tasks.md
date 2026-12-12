# Tasks

## 1. Kernal UDIV, SDIV, USQRT

- [x] 1.1 Add restoring 32÷16 UDIV at `$FFB6` in `rom/kernal.asm` and verify `internal/computer` tests for 1000/10 and divide-by-zero (carry, `$04` unchanged).
- [x] 1.2 Add SDIV at `$FFB9` (abs, UDIV, restore sign) and verify −2 / 2 → `$FFFF` with carry clear.
- [x] 1.3 Add USQRT at `$FFBC` and verify `floor(sqrt(100)) = 10`.
- [x] 1.4 Export `KUDIV`/`KSDIV`/`KUSQRT` from `include/kernal.asm` and verify assemble of `JSR KUDIV` encodes `$FFB6`.

## 2. FOVAL

- [x] 2.1 Implement FOVAL JMP `$FF00` (row fill via USQRT/UDIV, clip 0–319/0–199, radii `$18`/`$19`/`$1A`) and verify a disk at (16,16) r=3 writes aux `[16*320+16]`.
- [x] 2.2 Add clip test (center 0,0 r=5 writes offset 0, no wrap) and `KFOVAL` plus oval ZP in `include/kernal.asm`.
- [x] 2.3 Document FOVAL, UDIV, SDIV, USQRT in `docs/kernal.md` and `docs/memory-map.md`; verify addresses match the include.

## 3. Orbits demo

- [x] 3.1 Write `examples/orbits.asm` (GRAPH, SETPAL, symplectic Euler, BCLS+FOVAL Sun>Jupiter>Earth, BRK, KEYLAT→TEXT) per ADR 0049 and verify a computer test sees a Sun-colored pixel on aux after the first frame.
- [x] 3.2 Pin size ordering (Sun covers more pixels than Jupiter than Earth) and that Earth is still in 0–319/0–199 after N steps; add `make orbits`.
- [x] 3.3 Write ADR 0054, index it in `docs/adr/README.md`, and name orbits/FOVAL/UDIV in the README; verify the ADR number is 0054.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, and `make bdd` and verify all three pass.
