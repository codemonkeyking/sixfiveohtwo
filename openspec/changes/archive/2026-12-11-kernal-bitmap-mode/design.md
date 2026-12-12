# Design

## Context

See proposal.md. The 6502 bus is 16 bits (64KiB). Extra RAM is the **same addresses** wired to another chip, not a wider pointer. `cpu.Memory` is one `[65536]byte`; stores go through `OnStore` (ADR 0045). Reads still hit `Memory[]` directly. IIe-style aux therefore needs a second array plus a **load** path.

## Goals / Non-Goals

**Goals:**

- 320×200 8 bpp (64 000 indexes) on an aux 64KiB bank; 256×RGBA on main `$E000`–`$E3FF`.
- Soft switches modeled on the Apple IIe so 6502 code can RAMWRT, plot, RAMWRT off, without relocating kernal.
- Apple HGR origin; HPLOT/BCLS/GRAPH/TEXT.

**Non-Goals:**

- IIe 80STORE, ALTZP, language-card `$D000` banks, double-hires artifact color, 7-pixel bytes.
- Mixed text+bitmap, 1 bpp, sprites, lines.
- Switching ZP/stack to aux (that would break BRK/JSR).

## Apple IIe banking (how it is actually used)

The IIe has 64K **main** + 64K **aux**. Firmware and BASIC run from **main ROM** (`$C100`–`$FFFF`). Programs flip **write-only** switches in `$C000`:

| Write | Switch | Effect |
| --- | --- | --- |
| `$C002` / `$C003` | RAMRD | LDA/fetch `$0200`–`$BFFF` from main / aux |
| `$C004` / `$C005` | RAMWRT | STA `$0200`–`$BFFF` to main / aux |
| `$C008` / `$C009` | ALTZP | ZP, stack, and LC RAM from main / aux |
| `$C054` / `$C055` | PAGE2 | Video (and, with 80STORE, CPU) `$0400` / `$2000` pages |
| `$C056` / `$C057` | HIRES | Graphics vs text page select |

Reads of `$C013`/`$C014`/… return status. RAMRD and RAMWRT are **independent**: firmware often **writes aux while fetching from main** (RAMWRT on, RAMRD off). That is how 80-column and double-hires are filled without copying the plot routine into aux.

`$0000`–`$01FF` is **not** on RAMWRT; only ALTZP moves ZP/stack. `$C000`–`$CFFF` is always I/O/ROM, never aux RAM. Language-card switches overlay `$D000`–`$FFFF` with RAM, in two 4K banks at `$D000`.

**Limit:** RAMWRT’s window `$0200`–`$BFFF` is 48 640 bytes. 320×200×8 = **64 000**, so a literal IIe window cannot hold the whole plane. PAGE2 on the IIe only swaps 8K hires pages (`$2000`/`$4000`), not 32K.

## Decisions

1. **Aux is a full 64KiB chip; pixels are `aux[y*320+x]` for offset 0…63 999.** Display GRAPH always scans that linear plane through `$E000 + index×4`. Unused aux `$FA00`–`$FFFF` stays reserved.

2. **CPU window `$2000`–`$9FFF` (32KiB) + PAGE2, not `$0200`–`$BFFF`.**  
   - PAGE2 off: window offset 0…32 767 (rows 0 through 102, plus 128 pixels of row 102).  
   - PAGE2 on: window offset 32 768…63 999 (addr `$2000` + offset − 32 768); bytes past 31 232 in the window are not pixels.  
   - `$0000`–`$1FFF` always main (ZP, stack, `$0C00` programs). `$A000`–`$BFFF` always main. `$C000`–`$C00F` always switches. `$F000`–`$FFEF` always main.  
   **Why not IIe `$0200`–`$BFFF`:** it is too small for 64 000 bytes and would overlay the `$0C00` load address. **Why not map all 64K:** JSR/RTS and kernal would vanish when RAMRD is on.

3. **Soft-switch addresses match the IIe** (`$C002`–`$C005`, `$C054`/`$C055`) so documentation and muscle memory transfer. Any write toggles; ignore the stored byte (IIe behavior). Default all off (main, page 1). Do not implement ALTZP.

4. **`cpu.Load` + mapper in `OnStore`/`Load`.** Data reads and opcode fetches in `$2000`–`$9FFF` use aux iff RAMRD. Stores there use aux iff RAMWRT. Assembler pokes and tests that assign `Memory[]` still hit main only. **Alternative:** copy 32K on each switch — rejected (slow, loses the other half).

5. **HPLOT in kernal (runs on main):** compute offset = Y×320+X (16-bit). If ≥64 000, RTS. Set PAGE2 from bit 15 of offset, RAMWRT on, `STA $2000+window`, restore previous RAMWRT/PAGE2. A is the 8-bit color. BCLS: both pages, fill window with 0.

6. **Palette 256×4 on main `$E000`–`$E3FF`.** SETPAL/GETPAL X is a full slot. Computer default: keep today’s 16 CGA-like colors in 0–15; 16–255 can be a gray ramp or black until SETPAL. Text glyphs still use nibbles 0–15.

7. **1 bpp `$2000`–`$3F3F` is withdrawn.** Text programs may still use `$2000` on **main** (Life); GRAPH + RAMWRT is what hits aux.

## Risks / Trade-offs

- [Every NMOS load must call `Load`] → Missed `Memory[]` reads skip aux; tests for LDA abs/zp/ind and fetch in the window.
- [PAGE2 split at 32 768 is not a row boundary (320 does not divide 32768)] → HPLOT hides it; raw STA users must know the split.
- [64 000 BCLS stores] → Acceptable; no host DMA.
- [SETPAL `$E040` was forbidden] → Palette now through `$E3FF`; tests that poke `$E040` as “beyond table” must move to `$E400`.

## Migration Plan

Ship CPU Load, aux bank, kernal, and display together. Default switches off preserve hello/lorem/life. Rollback is revert.

## Open Questions

None. 80STORE/ALTZP stay later.
