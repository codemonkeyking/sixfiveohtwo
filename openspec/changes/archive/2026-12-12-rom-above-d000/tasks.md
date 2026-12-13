# Tasks

## 1. Record the decision

- [x] 1.1 Write `docs/adr/0064-rom-above-d000.md`: the new map, I/O page at `$D000`, ROM `$D100`–`$FFFF` with stores ignored, loader refusals, programs at `$A000`. Mark the address parts of ADR 0021/0023/0024/0028/0051 superseded and amend ADR 0063. Update `docs/adr/README.md` and the AGENTS.md record list.

## 2. Move color RAM and the palette

- [x] 2.1 Set `text.ColorBase = 0x0B80` and `text.PaletteBase = 0x1300`. Check `internal/text`, `internal/display` (dirty ranges, format, bitmap), and the `internal/monitor` palette save/restore use only the constants.
- [x] 2.2 Kernal: change the color pointer constants in SCROLL, RSCROLL, CLS, and the CHROUT/plot color pointer to `$0B80`-based addresses, adding the low-byte carry where color was glyph + `$D400` (now + `$0780`). Change SETPAL/GETPAL `ADC #$E0` to `#$13`. Report free kernal bytes after.
- [x] 2.3 Monitor `rdkey_cur`: build the cursor color pointer from `$0B80`. It no longer fits `$EFAD`–`$EFFF`, so it moves into the monitor extension as `RDKCUR` (`$D10F`).
- [x] 2.4 Editor: `STCOLR = $12B0`, `PATH = $1700`, and any other `$D8xx`/`$DFxx` use. Update the header comment.

## 3. I/O page and ROM

- [x] 3.1 Move the soft switches to `$D002`–`$D005`, `$D013`, `$D014`, `$D01C`, `$D054`, `$D055` in `internal/computer/bank.go`, `rom/kernal.asm`, `rom/editor.asm`, and `include/kernal.asm`. Other I/O-page loads return `$00`. `$C000`–`$C0FF` is plain RAM.
- [x] 3.2 Make `mapStore` ignore stores to `$D000`–`$FFFF` that are not switches. Add the firmware-range helper (first address in `$D000`–`$FFFF` for a range with wrap, or a memory diff).
- [x] 3.3 Move `rom/monext.asm` to `* = $D100`. Update the monitor's `DISLIST`/`ASMLINE`/`CLSCMD`/`COLDCLR`/`ASMCONT` constants and `monitor.COLDCLR`. Update `TestFirmwareImagesDoNotOverlap`: extension from `$D100`, below `$E400`, and no image in `$D000`–`$D0FF`.
- [x] 3.4 Make `L` refuse loads reaching `$D000`–`$FFFF` with `load writes firmware at $XXXX`. Make A/RUN use the helper in place of `FirmwareBase`/`MonExt*`. Make `load.File`/go65 refuse firmware writes and restore memory.

## 4. Programs load at $A000

- [x] 4.1 Set `load.Program`, the assembler's default origin, and the go65 fallback to `$A000`.
- [x] 4.2 Change every `examples/*.asm` origin to `$A000`. Move `mandel` `ROWBUF` to `$1800`, `orbits` `VBASE`/`VEND` to `$1800`/`$1B00`, `life` `NEXTG`/`NEXTC` to `$B000`/`$B800`, and `life` `COLORRAM` to `$0B80`. Fix comments with old addresses (`ttt.asm` jump list). Run the example tests and `make hello`/`make ttt` headless.

## 5. Tests, features, docs

- [x] 5.1 Tests for the new rules: switches through `$D005`/`$D014`, reads don't flip, `$C005` is RAM, a GO `STA $F000` is ignored while `STA $CFFF` lands, `D100: 00` changes nothing, `L CFFF` is refused, go65 with origin `$F000` errors and runs nothing, and a store-recording session (D, line assemble, CLS, E/`:q`, CHROUT/SCROLL/CLS/SETPAL/HPLOT) has no store at or above `$D100` and only switch stores in `$D000`–`$D0FF`.
- [x] 5.2 Replace `$D800`/`$E000`/`$0C00`/`$C0xx`/`$D00x` literals in Go tests with `text.ColorBase`/`text.PaletteBase`/`computer` constants or the new literals. Fix tests that land in the new color page or palette.
- [x] 5.3 Update `features/*.feature` addresses and add the GO-store and `L`-refused scenarios.
- [x] 5.4 Update `docs/memory-map.md` (table and mermaid), README (map line, monitor table, examples), and `docs/kernal.md`.

## 6. Integration

- [x] 6.1 Run `make test`, `go test ./...` (includes `internal/monitor`), `make lint`, and `make bdd`. Coverage stays at least 90% on the listed packages.

## Workflow follow-up

- Archive `move-monitor-services-to-rom` before this change so its `hex-monitor` requirements exist when this change removes the `$D000` extension ones.
