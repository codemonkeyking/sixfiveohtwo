# Proposal

## Why

Programs poke `$26` and `$E000` by hand. CHROUT already uses packed color `$26`, and the RGBA table is video firmware, but there is no kernal JSR to read or write either. Four matching get/set calls let 6502 code change the write color and retune a palette slot without hard-coding those addresses in every program.

## What Changes

- Add SETCOL (`$FFD8`): store A in `$26`.
- Add GETCOL (`$FFDB`): load `$26` into A.
- Add SETPAL (`$FFDE`): copy four RGBA bytes into palette slot X (0–15).
- Add GETPAL (`$FFE1`): copy four RGBA bytes from palette slot X.
- Palette pointer is `$0A`/`$0B`. X ≥ 16 leaves `$26` and `$E000`–`$E03F` unchanged.
- **BREAKING** for the old “kernal never writes `$E000`” rule: SETPAL writes one slot; GETPAL reads one slot. Still no write past `$E03F` or to `$FFFA`–`$FFFF`.
- Name the four JSRs on the memory map, README kernal line, and `docs/kernal.md`. ADR 0038.

## Capabilities

### New Capabilities

- (none)

### Modified Capabilities

- `kernal-text`: SETCOL/GETCOL on `$26`; SETPAL/GETPAL on `$E000+n×4`; kernal may write palette slots.
- `character-memory`: Map names SETCOL `$FFD8`, GETCOL `$FFDB`, SETPAL `$FFDE`, GETPAL `$FFE1`, and pointer `$0A`/`$0B`.
- `project-readme`: Kernal line names the four routines.

## Impact

- `rom/kernal.asm` bodies plus four JMP stubs in the `$FFD8`–`$FFE3` gap.
- Unit tests on `jsrHosted` / computer; Cucumber on kernal-text if a feature exists, else unit tests.
- `docs/kernal.md`, `docs/memory-map.md`, README, `docs/adr/README.md`.
- No new npm dependencies.
