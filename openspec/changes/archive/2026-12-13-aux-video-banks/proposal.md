# Proposal

## Why

The text planes take `$0400`–`$16FF` of main memory, and the OS buffers take `$1800`–`$1FFF`. Programs load at `$A000`, which leaves them 12KiB. The one aux bank holds the 320×200 bitmap (64,000 bytes), so it has no room for a second hires page, the text planes or sprites. Moving all video memory into aux banks returns main memory to programs.

## What Changes

- **BREAKING** Three aux banks replace the single aux bank:
  - **Bank 1, the text bank:** glyphs at `$0400`–`$0B7F`, colors at `$0B80`–`$12FF`, palette at `$1300`–`$16FF`. These are the same offsets as today, but inside bank 1. The rest of the bank is reserved for sprites.
  - **Bank 2:** hires page 1, a full 320×200 picture.
  - **Bank 3:** hires page 2, a second full picture.
- **BREAKING** A bank register `BANKSEL` at `$D070` picks which bank appears in the `$2000`–`$9FFF` window and which 32KiB half. RAMRD/RAMWRT still turn the window on for reads and writes. Text bank `$0400` appears at CPU `$2400` while bank 1 is selected.
- **BREAKING** `PAGE2` (`$D054`/`$D055`) now picks which hires page is shown, as on the Apple IIe. The bank register picks the page being drawn, so a program can draw one page while the other is shown. `PAGE2` no longer selects the window half.
- A **memory manager** outside the 6502 answers at `$D080`–`$D08A`, like the C64's RAM Expansion Unit. A program writes a main address, a bank and offset, a length and a command: stash, fetch, fill, or move within a bank. The host carries the command out at once. The kernal's text routines use it, so CLS is two fills, SCROLL two moves and two fills, and CHROUT two 1-byte stashes. Their entry points and calling conventions do not change, and they never touch the window switches.
- The monitor reaches the banks with an Apple IIgs-style prefix: `1/400.44F` dumps text bank glyphs, `3/0: 0F` deposits into hires page 2, and `0/` means main memory. The ROM hands these lines to the host, so the monitor needs only a few bytes. HPLOT, HLINE, BCLS and FOVAL draw into whichever hires bank `BANKSEL` names.
- **BREAKING** Main memory `$0400`–`$1FFF` is freed:
  - The OS buffers move to `$0400`–`$07FF`: IOBUF `$0400`, CWDBUF `$0500`, ARGBUF `$0600`, and `$0700` for the vi path.
  - The default program origin becomes `$0800`.
  - `$2000`–`$9FFF` is ordinary main RAM whenever the window is off, so programs may use `$0800`–`$CFFF`. A program that turns the window on itself must not run from, or read its own data in, `$2000`–`$9FFF` while it is on.
- **BREAKING** Every example and `/bin` program moves to `* = $0800`. `life.asm` writes the screen through the bank 1 window. `vi` keeps its text buffer in bank 3 and writes its status row through bank 1.
- The host renders text from bank 1 and the bitmap from the shown hires bank. Go's `Computer.Aux` becomes `Computer.Banks`, and the Go text helpers write to bank 1.

## Capabilities

### New Capabilities

- `aux-banks`: the three aux banks, the `BANKSEL` register, the `$2000`–`$9FFF` window, the shown hires page, and the rule for running code in `$2000`–`$9FFF`.
- `memory-manager`: the DMA-style registers and commands that copy and fill bank memory, and the kernal's use of them.

### Modified Capabilities

- `character-memory`, `text-write`, `text-window`, `text-display`, `display-device`, `video-modes`: the text planes and palette live in bank 1, and the bitmap is the shown hires bank.
- `kernal-text`, `kernal-keyboard`: text routines reach bank 1 through the window; scenarios name text bank addresses; programs start at `$0800`.
- `kernal-bitmap`: drawing goes to the bank `BANKSEL` names; `PAGE2` picks the shown page; the window half moves to `BANKSEL`.
- `firmware-rom`: the I/O page gains `BANKSEL` and the memory manager.
- `hex-monitor`: the start page, cursor and palette restore use bank 1; a `n/addr` prefix dumps, examines and deposits bank memory.
- `asm-editor`: vi's buffer is bank 3, and vi leaves main memory and banks 1–2 alone.
- `os-filesystem`, `os-shell`: OS buffers at `$0400`–`$07FF`; programs at `$0800`.
- `go-host`, `game-of-life`, `tic-tac-toe`, `three-body-orbits`, `project-readme`: origins, bank names and the memory map.

## Impact

- **Go code:**
  - `internal/computer`: three banks, the bank mapper, `BANKSEL`, `PAGE2` as the shown page, and the memory manager.
  - `internal/text`, `internal/display` and `internal/video`: read and write bank 1 and the shown hires bank.
  - `internal/monitor` and `cmd/go65`: wire up the banks; `internal/monitor` serves the monitor's bank lines.
- **Firmware:** `rom/kernal.asm` (text routines rewritten around the memory manager), `rom/monitor.asm` (hands `n/` lines to the host), `rom/monext.asm` (cursor and CLS colors), `rom/shell.asm` and `include/os.asm` (buffer addresses), and `include/kernal.asm` (names `BANKSEL`, the memory manager registers and the text bank offsets).
- **Examples:** every example and `/bin` program changes origin. `life.asm`, `orbits.asm` and `vi.asm` change how they use the window.
- **Tests:** `features/` and the Go tests use a new step that names text bank addresses.
- **Docs:** ADR 0067 for the memory model, with status notes on ADRs 0051 and 0064. `docs/memory-map.md`, `docs/kernal.md`, `docs/os.md` and the README.
