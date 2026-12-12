# Tasks

## 1. CPU mapper and aux bank

- [x] 1.1 Add `cpu.Load` for data reads and instruction fetch; route `$2000`–`$9FFF` through RAMRD/RAMWRT and PAGE2 to a computer aux `[65536]byte`; verify LDA/STA in the window hit aux when switched and ZP stays on main.
- [x] 1.2 Decode IIe `$C002`–`$C005` and `$C054`/`$C055` as write-any switches; verify default is main page 1 and `$C000` is never stored as a pixel.

## 2. Kernal TEXT, GRAPH, BCLS, HPLOT

- [x] 2.1 Implement TEXT `$FFC0`, GRAPH `$FFC3`, BCLS `$FFC6`, HPLOT `$FFC9` (VIDMOD `$28`, BITX `$12`/`$13`, A = index) and verify origin 0, (319,199) offset 63999, off-screen no-op, and BCLS clears aux only.
- [x] 2.2 Extend SETPAL/GETPAL to slots 0–255 (`$E000`–`$E3FF`) and `include/kernal.asm` names (`KGRAPH`, `KRAMWRT`, `VIDMOD`, `BITX`); verify include GRAPH and SETPAL slot `$FF`.

## 3. Host raster and window

- [x] 3.1 Dirty display on aux-window stores, `$E000`–`$E3FF`, and `$28`; verify `$0000` is still clean.
- [x] 3.2 Raster 320×200 from aux indexes through 256 RGBA slots; Fyne shows that image when `$28` is 1; verify pixel (0,0) index `$02` uses slot 2.

## 4. Docs, ADR, example

- [x] 4.1 Write ADR 0051 (IIe RAMRD/RAMWRT/PAGE2, 8 bpp aux, `Load`, 256-slot palette), index it, and update kernal.md, memory-map.md, README, AGENTS; verify they name aux 8 bpp and `$C005`.
- [x] 4.2 Add `examples/dots.asm` (GRAPH, BCLS, HPLOT with indexes, RDKEY) and verify `TestExamplesAssemble`.

## 5. Integration

- [x] 5.1 Run `make test`, `make lint`, and `make bdd` and verify all three pass.

## Workflow follow-up

- Archive the change after review, then commit and push if asked.
