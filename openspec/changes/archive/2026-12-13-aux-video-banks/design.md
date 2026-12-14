# Design

## Context

- **Mapper:** `internal/computer/bank.go` maps CPU `$2000`–`$9FFF` onto one `Aux [65536]byte` while RAMRD or RAMWRT is on, and PAGE2 picks the window's low or high 32KiB half.
- **Text planes:** they live in main memory.
  - The kernal hard-codes their high bytes (`$04`, `$0B`, `$12`, `$13`) in `LDA #`/`ADC #` immediates.
  - The Go text, display and video helpers read them from `c.Memory` at `text.TextBase`, `ColorBase` and `PaletteBase`.
  - The host reads the bitmap from `Aux`.
- **vi:** keeps its buffer in aux through the same window and uses PAGE2 for halves.
- **Direct screen writers:** `life.asm` writes `$0400`/`$0B80` directly.
- **ROM space:** the kernal has about 125 bytes free at `$F800`. Free ROM remains at `$D95D`–`$D9FF` and in the shell gap below `$F000`.

## Goals / Non-Goals

**Goals:**
- Three aux banks: text (bank 1), hires page 1 (bank 2), hires page 2 (bank 3).
- One window mechanism (`BANKSEL` + RAMRD/RAMWRT) for programs, and a memory manager for bulk and kernal access.
- Separate shown and drawn hires pages.
- Main `$0400`–`$1FFF` freed, programs at `$0800`, and `$2000`–`$9FFF` usable for code.
- Kernal entry points and calling conventions unchanged.

**Non-Goals:**
- Sprites. Bank 1 above `$1700` is reserved for them; no sprite hardware or kernal calls in this change.
- More text pages, fonts, or a larger text grid.
- Mapping the text bank at its old CPU addresses, or port-style video registers.
- Moving vi's buffer out of bank 3.
- Hardware double-buffer timing (vsync): the flip takes effect at the next paint.

## Decisions

1. **The text bank keeps its old offsets.** Glyphs, colors and the palette stay at `$0400`/`$0B80`/`$1300`, now inside bank 1. The kernal's existing offset arithmetic feeds the memory manager's `MMOFF` unchanged. With bank 1 in the window, programs reach the same cells at CPU `$2000 + offset` (glyphs at `$2400`). Specs and docs keep their addresses, now prefixed "text bank". Renumbering the planes from offset 0 was rejected: it changes every address for no gain.
2. **One `BANKSEL` register at `$D070`.** Bits 1–0 name the bank, and bit 2 the half; it reads back. Reset is `$02` (hires page 1, low half), so a program that only turns RAMWRT on still draws page 1, as before. A bank value of 0 leaves the window on main, which tests and safety checks can use. Separate bank and half switches were rejected, because one register is simpler for programs to save and restore.
3. **`PAGE2` becomes the shown page,** as on the IIe: off shows bank 2, on shows bank 3. The window half moves to `BANKSEL` bit 2. This is the one meaning change for existing code: nothing may use PAGE2 as the window half any more. vi switches to `BANKSEL`; the kernal's bitmap routines stop using the window at all (decision 5).
4. **A memory manager outside the 6502 moves bank memory.** An I/O-page device at `$D080`–`$D08A`, modeled on the C64 RAM Expansion Unit. Its registers are a main address, a bank and offset, a length, a fill value and an in-bank destination. Storing a command runs it in Go before the next instruction.
   - **Commands:** stash (main to bank), fetch (bank to main, never into `$D000`–`$FFFF`), fill, and move within a bank (memmove semantics).
   - **No stolen cycles:** the 6502 pays only for its register stores. A real REU steals bus cycles, but counting them would make kernal timing depend on the length.
   - **Registers keep their values,** so the kernal can set `MMBANK` and `MMLEN` once and issue several commands.
   - **Why not window wrappers:** saving and restoring RAMRD, RAMWRT and `BANKSEL` around every text call would cost about 60 bytes and leave the bulk loops in ROM. The manager instead turns CLS and SCROLL into a few register stores, which shrinks the kernal.
   - **Why not mapping by program counter:** mapping `$0400`–`$16FF` to bank 1 only while ROM code runs was rejected. Other ROM code and programs couldn't use it, and no real machine works that way.
5. **The kernal's text routines become manager calls.**
   - **CHROUT:** puts A in a zero-page scratch byte, stashes it at the cell's glyph offset, then stashes `PACKCOL` (`$0026`) at the color offset.
   - **SCROLL and RSCROLL:** each is two moves and two row fills, with RSCROLL moving downward.
   - **CLS:** two fills.
   - **SETPAL and GETPAL:** a 4-byte stash from, or fetch into, the pointer at `$0A`/`$0B`.
   - **WRAP:** prints through CHROUT.
   - **Cursor:** RDKEY's cursor and the monitor extension's cursor fetch and stash one color byte.
   - **Window untouched:** no routine changes RAMRD, RAMWRT, PAGE2 or `BANKSEL`, so a program's window is never disturbed.
   - **Shared setter:** a `mmgo` helper (register setup plus command) is shared to keep ROM small.
   - **Bitmap routines:** HPLOT, HLINE and BCLS also use the manager, with `MMBANK` taken from the low two bits of `BANKSEL` and the offset `Y × 320 + X` (no window half needed). HPLOT is a 1-byte stash, HLINE one stash of the clipped run, and BCLS one 64000-byte fill. FOVAL draws through HLINE. This was simpler and smaller than saving and restoring the window around each call, so the bitmap routines never touch the switches either.
6. **`$2000`–`$9FFF` is RAM for code.** The kernal no longer opens the window for text. A program at `$3000` can call any kernal routine. No kernal routine opens the window. The only rule is for programs that turn RAMRD on themselves, such as vi: their code and the data they read while it is on must sit outside `$2000`–`$9FFF`. vi loads at `$0800`, so the task list checks that its image ends below `$2000`.
7. **The monitor's `n/` prefix is served by the host.**
   - **ROM side:** the line parser checks for a digit followed by `/` at the start of a line and yields request 25 with the line, as `S` and `L` do. That costs about a dozen bytes of the monitor's 12 free; if they run short, the check moves into the monitor extension.
   - **Host side:** Go parses `n/start.end`, `n/addr` and `n/addr: bytes`. It prints rows as `n/XXXX: bytes` in the monitor's dump width and deposits straight into the bank. Bank 0 means main memory, and banks above 3 give an error.
   - **Out of scope:** `D` and the line assembler stay main-only.
8. **OS buffers and the program origin move down.**
   - **OS buffers:** IOBUF moves to `$0400`, CWDBUF to `$0500` and ARGBUF to `$0600`. `$0700` holds vi's path.
   - **Programs:** the default origin is `$0800`, used by `go65`, the assembler's GO default, every example, and the `/bin` programs.
   - **Example data:** `mandel` `ROWBUF` and `orbits` `VBASE` (`$1800`) and `life` `NEXTG`/`NEXTC` (`$B000`/`$B800`) move to `$4000`-range main RAM, clear of the program images.
9. **Go layout.**
   - **Computer:** `Computer.Aux` becomes `Computer.Banks [3][65536]byte`, with `TextBank()`, `Hires(page)` and `Shown()` accessors and a `banksel` field. `mapLoad`/`mapStore` index `Banks[banksel&3-1]` with the half offset.
   - **Text helpers:** `internal/text` functions take a `*[65536]byte` text bank instead of `*cpu.CPU`.
   - **Display:** `internal/display` formats text from that bank, and the bitmap from `Shown()`.
   - **Dirty tracking:** the device's store hook counts a store as video when the mapper sent it to bank 1 or to the shown hires bank.
   - **Palette restore:** RUN's palette restore copies from bank 1.
   - **Memory manager:** its registers and command dispatch live in `internal/computer` (`mm.go`), next to the mapper that serves the I/O page.
10. **Tests use a text bank step.** A new godog step "text bank `$XXXX` is `$YY`", plus a Go helper, read bank 1. A "bank N offset" step replaces "aux offset". Scenarios whose subject was main memory `$0400` now name the text bank.
11. **ADR 0067** records the bank model and supersedes the PAGE2-half part of ADR 0051 and the text-plane addresses in ADR 0064. ADR 0065 gets a note for the moved OS buffers.

## Risks / Trade-offs

- **Kernal rewrite:** every text routine changes. The 6502 copy loops for scroll and clear go away, so ROM use should drop, but CHROUT's register setup (about 20 bytes) is new code. A firmware test pins the screen results, so the rewrite is checked against the current behavior.
- **Timing changes:** with no stolen cycles, SCROLL and CLS take far fewer cycles than today's loops. Programs that paced themselves on screen work run faster at a given `-hz`.
- **Monitor ROM:** the `n/` check must fit the monitor's 12 free bytes, or move to the extension.
- **Breaking for outside programs:**
  - Anything that wrote `$0400`/`$0B80`/`$1300` directly, used PAGE2 as the window half, or assumed IOBUF at `$1800` must change.
  - Old `S` images saved with a load address of `$A000` still load and run.
- **A program that leaves `BANKSEL` on bank 1 and then calls HPLOT** would draw into the text bank. The spec says HPLOT draws into the bank `BANKSEL` names; the docs say to pick 2 or 3 first.
- **The monitor's memory views (`0400.04FF`, `D`) now show main RAM, not the screen.** This is intended; the screen is reached with the `1/` bank prefix, or through `BANKSEL` and the window.
