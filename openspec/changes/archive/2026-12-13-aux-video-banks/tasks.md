# Tasks

## 1. Banks in the computer

- [x] 1.1 `internal/computer`: replace `Aux` with `Banks [3][65536]byte`, add `banksel` (reset `$02`) at `$D070` (store sets, load reads back), map the `$2000`–`$9FFF` window to `Banks[bank-1]` plus the bit-2 half, leave the window on main for bank 0, and make `PAGE2` only the shown page. Add `TextBank()`, `Hires(page)`, and `Shown()`. Load the default palette into bank 1.
- [x] 1.2 `internal/computer/mm.go`: the memory manager at `$D080`–`$D08A` (registers read back; `MMCMD` stash, fetch, fill, move with memmove overlap; bank 1–3 only; fetch drops bytes aimed at `$D000`–`$FFFF`; `MMCMD` reads `$00`/`$FF`; no added cycles).
- [x] 1.3 Computer tests: `BANKSEL` read-back and reset, each bank and half through the window, PAGE2 not changing the window, main `$2000`–`$9FFF` as RAM with the window off, the palette in bank 1 with main `$1300` zero, and every memory-manager scenario.

## 2. Host text and display

- [x] 2.1 `internal/text`: helpers take a text bank `*[65536]byte` (offsets `$0400`/`$0B80`/`$1300` unchanged); update their tests.
- [x] 2.2 `internal/display` and `internal/video`: format text and the palette from bank 1 and the bitmap from the shown hires bank. Dirty tracking counts stores the mapper sent to bank 1 or to the shown bank, plus `$28`. Update `internal/monitor` (RUN palette restore, start page) and `cmd/go65` wiring.

## 3. Firmware

- [x] 3.1 `include/kernal.asm`: add `BANKSEL`, the `MM*` registers and command names, and `TXGLYPH` `$0400`, `TXCOLOR` `$0B80`, `TXPAL` `$1300` as text bank offsets; comment that PAGE2 is the shown page and `BANKSEL` bit 2 the half.
- [x] 3.2 `rom/kernal.asm`: rewrite the text routines around the memory manager with a shared `mmop` table helper: CHROUT two 1-byte stashes, SCROLL/RSCROLL two moves and two row fills, CLS two fills, SETPAL/GETPAL a 4-byte stash/fetch at `$0A`/`$0B`. Remove the old copy loops; no routine touches RAMRD, RAMWRT, PAGE2, or `BANKSEL`. Record the ROM bytes freed.
- [x] 3.3 `rom/kernal.asm` bitmap: HPLOT (1-byte stash), HLINE (one stash of the clipped run), and BCLS (one 64000-byte fill) use the memory manager on the `BANKSEL` bank bits, so they never touch RAMRD, RAMWRT, PAGE2, or `BANKSEL`; FOVAL draws through HLINE.
- [x] 3.4 `rom/monext.asm` (cursor color, CLS colors, start page) and any monitor or shell screen access use the memory manager. `rom/shell.asm` and `include/os.asm`: IOBUF `$0400`, CWDBUF `$0500`, ARGBUF `$0600`; `internal/monitor` and `internal/osfs` constants to match.
- [x] 3.5 `rom/monitor.asm`: a digit then `/` at the start of a line yields request 25 (in the monitor extension if the monitor's free bytes run out). `internal/monitor` serves `n/start.end`, `n/addr`, and `n/addr: bytes` for banks 0–3 with `n/XXXX:` rows, and rejects other banks.
- [x] 3.6 Firmware-store test: no ROM stores; I/O-page stores are switches, `BANKSEL`, or memory-manager registers; kernal text routines leave RAMRD, RAMWRT, and `BANKSEL` unchanged.

## 4. Programs and examples

- [x] 4.1 Default origin `$0800` in `go65`, the assembler's GO default, and the monitor; every `examples/*.asm` and `examples/bin/*.asm` to `* = $0800`.
- [x] 4.2 `life.asm`: write glyph and color rows into bank 1 with memory-manager stashes from row buffers; move `NEXTG`/`NEXTC` to main `$4000`/`$4800`. `mandel` `ROWBUF` and `orbits` `VBASE` move to `$4000`. `orbits` rescales its angle steps for the cheaper frame (BCLS no longer loops).
- [x] 4.3 `vi.asm`: buffer in bank 3 (`BANKSEL` `$03`/`$07` for halves instead of PAGE2), path at `$0700`, status row and screen writes through the memory manager or kernal, and restore `BANKSEL` on exit. Check its assembled image ends below `$2000`.

## 5. Tests, features, and docs

- [x] 5.1 Go tests and `features/`: a "text bank `$XXXX` is" step and helper, a "bank N offset" step replacing "aux offset", and scenarios updated to the delta specs. Add tests for the new `aux-banks` scenarios (CHROUT keeps `BANKSEL`, code at `$3000` calls CHROUT, draw page 2 then flip) and the monitor's `n/` lines in `hex-monitor.feature`.
- [x] 5.2 Write ADR 0067 (aux video banks) and add it to `docs/adr/README.md` and `AGENTS.md`; add status notes to ADRs 0051, 0064, and 0065. Update `docs/memory-map.md`, `docs/kernal.md` (memory manager section), `docs/os.md`, and the README text page, memory map, bitmap, and monitor (`n/`) sections.

## 6. Integration

- [x] 6.1 Run `make test`, `go test ./...`, `make lint`, `make bdd`, and `openspec validate aux-video-banks`; run `go65 -root examples` with `life` and `orbits` far enough to see frames in a stand-in window.
