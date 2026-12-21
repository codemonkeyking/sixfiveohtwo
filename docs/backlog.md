# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

1. **Sprites in bank 1.** "create operations to write to a sprite, a sprite is a 16x16 so 256 bytes per sprite" this will be in bank 1 memory. "Allow a draw sprite operation"
2. **Sprite rotation.** Rotate a sprite and provide the result as a rendered image. The rotated image has to stay inside the sprite's size. A 16x16 sprite rotated by a non-right angle spills past its square (the diagonal is about 22.6 px), so the size may need to grow to 24x24, or 576 bytes. Depends on item 1.
3. **Double hi-res.** "a double hi-res at 640x400 mode". 640×400 at 8 bpp is 256 000 bytes, four times a 64KiB aux bank, so the mode needs a pixel depth or bank layout decision (for example 4 bpp is 128 000 bytes, still two banks), and the second hires page, the alpha blend, and HPLOT/HLINE/BCOPY need a plan for it.
4. **Shell queue in 6502.** Hold the lines `make` queues in OS memory or an aux bank instead of the host. PR 4 (row 4).
5. **Bank command in the monitor extension.** Move `n/start.end` parsing and printing from `internal/monitor/banks.go` into `rom/monext.asm`. PR 5 (row 5).
6. **Overlays and images through the file device.** Place overlay segments and load images through the file device and the memory manager. PR 6 (row 7).
7. **Error texts in ROM.** Move the errno message table from Go into ROM. PR 7 (row 10).
8. **More `/dev` entries.** Add `/dev/null`, `/dev/zero`, `/dev/tty`, `/dev/rtc` and `/dev/random` (backed by the kernal's `RND`). PR 8 (D2).
9. **Timer and IRQ source.** A periodic timer with an IRQ for ticks, animation and `sleep` without polling; builds on opt-in hardware BRK (ADR 0079). PR 9 (D3).
10. **Sound device.** A small tone or square-wave port on the I/O page. PR 10 (D4).
11. **Joystick and mouse port.** Button and pointer input beside the keyboard. PR 11 (D5).
12. **Serial or network port.** A second transport for stdin and stdout; low priority, may be deferred. PR 12 (D6).
13. **Prebuilt ROM images.** Embed assembled kernal, monitor, shell and monext images, built by `asm`, instead of assembling at start. Last: it freezes the ROM layout. PR 13 (row 14).
14. **Revise the memory map.** Move the I/O page from `$D000`–`$D0FF` to `$0800`–`$09FF`, which leaves extra room for devices. Programs start at `$0A00`, so `$0A00`–`$1FFF` is program space. The monitor extension ROM becomes `$D000`–`$D8FF` and the OS shell ROM `$D900`–`$EFFF`. ROM starts at `$D000`, so all of `$D000`–`$FFFF` is read-only. Settle it before prebuilt ROM images (13) and the I/O-page devices (8–12), since it moves the map they would freeze. Open points for the proposal: ROM now starts at `$D000` rather than `$D100`, so ADR 0064 and the `$D000`+ guards in `L`, `A`, `RUN` and `go65` change, and the guards must also protect the I/O page at `$0800`–`$09FF` as needed; and `docs/hardware.md`, which already describes the revised map (ADR 0104): confirm its assumption that I/O registers keep their low bytes in the 512-byte page, and update it, its slides and its "Today and revised" table when the item is built.
