# Proposal

## Why

The top of memory mixes ROM, RAM, and I/O. Color RAM sits at `$D800`, the palette at `$E000`, and the soft switches at `$C000` in the middle of program space, while firmware fills `$D000`, `$E400`, and `$F000`. Nothing stops a program, a deposit, or `L` from overwriting firmware. Programs at `$0C00` also run inside or next to the `$2000`–`$9FFF` RAMRD/RAMWRT aux window. Moving the writable video tables low, the I/O to one page, and programs above the window gives three clean blocks: RAM, I/O, and enforced ROM.

## What Changes

- **BREAKING** Color RAM moves from `$D800`–`$DF7F` to `$0B80`–`$12FF`, directly after the glyph page.
- **BREAKING** The palette moves from `$E000`–`$E3FF` to `$1300`–`$16FF`, directly after color RAM.
- The editor's status-row color moves to `$12B0` and its path buffer to `$1700`. `$1700`–`$1FFF` is otherwise free RAM.
- `$2000`–`$9FFF` is main RAM for data. It is also the aux window, so no program code runs there.
- **BREAKING** Programs load at `$A000`: the assembler and `go65` default origin, and every example. `$A000`–`$CFFF` (12 KB) is one program area. Example buffers move out of the old pages and the window.
- **BREAKING** The soft switches move from `$C0xx` to the I/O page `$D000`–`$D0FF`, keeping the IIe low bytes (`$D002`–`$D005`, `$D013`, `$D014`, `$D01C`, `$D054`, `$D055`). `$C000`–`$C0FF` becomes RAM.
- **BREAKING** `$D100`–`$FFFF` is ROM, and CPU stores there are ignored. `L`, `A`, `RUN`, and `go65 file.asm` refuse to write anywhere in `$D000`–`$FFFF`. The monitor extension moves from `$D000` to `$D100`. Free ROM is `$D95D`–`$E3FF`.
- The kernal, the monitor, the editor, and the Go text and display code use the new addresses. No firmware stores at or above `$D100` at run time.

## Capabilities

### New Capabilities

- `firmware-rom`: the I/O page, read-only ROM `$D100`–`$FFFF`, the extension at `$D100`, and loader refusals.

### Modified Capabilities

- `character-memory`: color plane and palette addresses; programs load at `$A000`.
- `kernal-text`: CHROUT/SCROLL/RSCROLL/CLS/SETPAL/GETPAL addresses, the bytes they must not write, and the include's soft-switch names.
- `kernal-bitmap`: soft-switch addresses; BCLS must not write the palette.
- `display-device`: dirty ranges.
- `text-display`, `text-window`, `video-modes`: palette and color addresses.
- `text-write`: the bytes past the page that a write must not touch.
- `go-host`: palette address and the default origin.
- `assembler`: the default GO origin.
- `hex-monitor`: cursor color cells, palette restore range, the refused range, example origins, and removal of the `$D000` extension requirements from `move-monitor-services-to-rom`.
- `asm-editor`: the main-RAM range the editor leaves alone.
- `game-of-life`, `tic-tac-toe`: load at `$A000`.
- `project-readme`: the documented map.

## Impact

- `rom/kernal.asm`, `rom/monitor.asm` (`rdkey_cur`, extension jump constants), `rom/monext.asm` (origin `$D100`), `rom/editor.asm`, `include/kernal.asm`.
- `internal/text`, `internal/display`, `internal/computer` (`bank.go` switch addresses, ROM store guard, firmware-range helper), `internal/load` and `internal/assemble` (default origin), `internal/monitor` (`COLDCLR`, palette save, `L` and firmware checks), `cmd/go65`.
- Every example, plus tests and features that use `$D800`, `$E000`, `$0C00`, `$C0xx`, or `$D00x`.
- `docs/memory-map.md`, `docs/kernal.md`, README, and ADR 0064, which supersedes the address parts of ADR 0021/0023/0024/0028/0051 and amends ADR 0063.
- `move-monitor-services-to-rom` must be archived first.
