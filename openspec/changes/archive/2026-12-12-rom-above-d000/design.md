# Design

## Context

Today the glyph page is `$0400`–`$0B7F`, color RAM is `$D800`–`$DF7F`, the palette is `$E000`–`$E3FF`, and the soft switches are `$C002`–`$C005`, `$C013`, `$C014`, `$C01C`, `$C054`, and `$C055`. Firmware fills `$D000`–`$D7F9` (monitor extension), `$E400`–`$EFFF`, and `$F000`–`$FFEF`. `computer.attachMapper` already intercepts loads and stores for the switches and the aux window. ROM images are assembled straight into `c.Memory` before the mapper is attached. The examples use 56–1427 bytes of code. `move-monitor-services-to-rom` is applied but not archived. Its `hex-monitor` delta adds the `$D000` extension requirements that this change removes, so that change must be archived first.

New map:

| Range | Use |
|---|---|
| `$0000`–`$03FF` | zero page, stack, line buffer, `$0300` free (unchanged) |
| `$0400`–`$0B7F` | glyphs (unchanged) |
| `$0B80`–`$12FF` | color RAM, same cell index |
| `$1300`–`$16FF` | palette, 256 × RGBA |
| `$1700`–`$17FF` | editor path buffer while `E` runs; otherwise free |
| `$1800`–`$1FFF` | free RAM |
| `$2000`–`$9FFF` | main data RAM and the RAMRD/RAMWRT aux window; no code |
| `$A000`–`$CFFF` | programs (default origin `$A000`) |
| `$D000`–`$D0FF` | I/O page (soft switches) |
| `$D100`–`$D95C` | monitor extension |
| `$D95D`–`$E3FF` | free ROM |
| `$E400`–`$FFFF` | editor, monitor, kernal |

## Goals / Non-Goals

**Goals:**
- Three blocks: RAM below `$D000`, I/O at `$D000`, and ROM from `$D100` that the processor cannot change.
- No program code in the aux window.
- Every run-time firmware store lands below `$D000` or on a switch address.

**Non-Goals:**
- Moving the glyph page, zero page, the stack, or the bitmap window.
- Fixing the FOVAL/USQRT zero-page overlap with the monitor (a separate change).
- Read side effects on switches (a real IIe flips PAGE2 on a read; here only stores do).
- Filling the free ROM `$D95D`–`$E3FF`.

## Decisions

1. **The memory mapper owns I/O and ROM.** `mapStore` checks the switch addresses first, then returns handled with no write for any other `$D000`–`$FFFF` address. `mapLoad` serves the three status bytes. Other I/O-page loads return `$00`. ROM loads fall through to memory. `cpu.New()` without a computer stays flat RAM, so processor unit tests are unaffected. Alternative: a check in `cpu.Store`. Rejected, because the processor must not know the machine's map (ADR 0003).
2. **Switches keep their IIe low bytes in page `$D0`.** `bank.go` constants become `$D002`… and the kernal/editor `STA $C0xx` become `STA $D0xx` at the same size. Alternatives: `$DF00` and `$E300` inside ROM. Rejected, because they split or narrow the free ROM. The boundary page keeps RAM, I/O, and ROM contiguous.
3. **One firmware-range helper for the host loaders.** `internal/computer` reports the first `$D000`–`$FFFF` address a range (with wrap) or a before/after diff would write. `L` checks its range before poking. `assembleFile` (A/RUN) and `load.File` (go65) assemble, diff, and restore on refusal. This replaces `FirmwareBase`/`MonExt*`.
4. **The monitor extension moves to `$D100`.** `* = $D100` in `monext.asm`. The monitor's `DISLIST`…`ASMCONT` constants and Go's `COLDCLR` move by `$100`. The 2 KiB cap goes away, so `$D100`–`$E3FF` is all available to it.
5. **Color and palette move by constant.** `text.ColorBase = 0x0B80` and `text.PaletteBase = 0x1300`. Kernal color pointers that were built as `$D8xx`/`$DFxx` constants become the `$0B80`-based constants. Where the color address is computed as glyph + `$D400`, it becomes glyph + `$0780`, which needs a low-byte add. SETPAL/GETPAL `ADC #$E0` becomes `#$13`. `rdkey_cur` adds `$0B80`, which outgrows `$EFAD`–`$EFFF`, so it moves into the extension as `RDKCUR` at `$D10F`, and the editor uses the freed gap for its own color pointer change. In the editor, `STCOLR = $12B0` and `PATH = $1700`. If a kernal routine grows past its gap, move it to free ROM behind the same jump-table entry.
6. **The default origin is `$A000`.** This covers `load.Program`, the assembler's default origin, the go65 fallback, and every example. Example buffers move: `mandel` `ROWBUF` to `$1800`, `orbits` `VBASE` to `$1800`–`$1AFF`, and `life` `NEXTG`/`NEXTC` to `$B000`/`$B800`. `life` `COLORRAM` moves to `$0B80`.
7. **ADR 0064** records the map, I/O page, and ROM guard. It supersedes the address parts of ADR 0021/0023/0024/0028/0051 and amends ADR 0063.

## Risks / Trade-offs

- [Kernal growth from the `$0780` offset when the kernal is full] → decision 5's fallback into free ROM.
- [8 KB+ programs] → `$A000`–`$CFFF` is 12 KB with no hole, and the largest example is 1.4 KB.
- [Outside programs written for `$C0xx` switches] → they must be re-assembled against `include/kernal.asm`. The ADR notes the break.
- [Silent ROM stores hide program bugs] → real-ROM behavior and the user's choice. The loaders still report.
- [Many hard-coded addresses in tests and features] → Go tests switch to `text.ColorBase`/`text.PaletteBase`/`computer` constants, and the full suites run at the end.
