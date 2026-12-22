# Proposal

## Why

Prebuilt ROM images (backlog 13) and the planned I/O-page devices (timer, sound, joystick, serial) would freeze today's map: a 256-byte I/O page at `$D000`–`$D0FF` with ROM from `$D100`. The paper hardware design (ADR 0103, ADR 0104) found a revised map cheaper to decode and roomier for devices. Settle it before anything freezes it.

## What Changes

- **BREAKING** Move the I/O page from `$D000`–`$D0FF` to `$0800`–`$09FF` (512 bytes). Registers keep their low bytes, so `$D070` becomes `$0870` and `$D0C0` becomes `$08C0`; `$0900`–`$09FF` is spare for new devices.
- **BREAKING** Move the program origin from `$0800` to `$0A00`; `$0A00`–`$1FFF` is program space. Reassemble every example and `/bin` program.
- **BREAKING** ROM covers `$D000`–`$FFFF`. The monitor extension moves to `$D000`–`$D8FF` and the OS shell to `$D900`–`$EFFF`.
- Guards (`FirstFirmware`, `FirstFirmwareChange`, the `L`, `A`, `RUN` and `go65` refusals, the memory manager and file device write gates) protect `$D000`–`$FFFF` and the I/O page `$0800`–`$09FF`.
- Supersede ADR 0064's address layout with a new ADR; update `docs/memory-map.md`, `docs/hardware.md` (confirm registers keep their low bytes in the 512-byte page; update its "Today and revised" table), `include/kernal.asm`, and the deck slides.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `firmware-rom`: I/O page location, ROM start, extension and shell addresses, write guards.
- `aux-banks`: default program origin `$0A00`, programs load from `$0A00`.
- `memory-manager`: fetch drops bytes aimed at the I/O page and ROM; register addresses.

## Impact

- Code: `internal/computer` (`bank.go` constants, mapper, `filedev.go`), `internal/load`, `internal/osfs`, `internal/assemble` default origin, `cmd/go65`, `rom/*.asm`, `include/kernal.asm`, `examples/**`, `examples/lib/mcc/crt.asm`, and tests and features that cite old addresses.
- Docs: `docs/memory-map.md`, `docs/hardware.md`, a new ADR and its index entry, `docs/deck/` slides (`memmap`, `planes`, `mmregs`, `monitor`, `os`, `hwmap`, `hwbank`, `hwfind`, `glance`, `next`), republished.
- Unblocks backlog 13 and 8–12.
