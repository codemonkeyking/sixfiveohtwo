# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

1. **Sprites in bank 1.** "create operations to write to a sprite, a sprite is a 16x16 so 256 bytes per sprite" this will be in bank 1 memory. "Allow a draw sprite operation"
2. **Sprite rotation.** Rotate a sprite and provide the result as a rendered image. The rotated image has to stay inside the sprite's size. A 16x16 sprite rotated by a non-right angle spills past its square (the diagonal is about 22.6 px), so the size may need to grow to 24x24, or 576 bytes. Depends on item 1.
3. **Double hi-res.** "a double hi-res at 640x400 mode". 640×400 at 8 bpp is 256 000 bytes, four times a 64KiB aux bank, so the mode needs a pixel depth or bank layout decision (for example 4 bpp is 128 000 bytes, still two banks), and the second hires page, the alpha blend, and HPLOT/HLINE/BCOPY need a plan for it.
4. **File device.** A register-level file port on the I/O page, like the standard-I/O port, so programs and the monitor read and write files without the shell's syscall stubs. Needs an ADR. See `inventory-go-host-services`, PR 1 (D1). Do first: the native exec build and the overlay change build on it.
5. **Native exec build.** The shell's exec of `.asm` and `.c` runs `/bin/asm`, `cpp` and `mcc` in 6502 and looks up `/bin/name`, `.asm`, `.c` itself. The host assembler stays as the fast path for `-headless` and tests. PR 2 (rows 1, 2, 6).
6. **Shell pipeline parsing in 6502.** Move `|`, `<`, `>` parsing from `internal/monitor/pipeline.go` into `rom/shell.asm`; redirected-stream open and close stay syscalls. PR 3 (row 3).
7. **Shell queue in 6502.** Hold the lines `make` queues in OS memory or an aux bank instead of the host. PR 4 (row 4).
8. **Bank command in the monitor extension.** Move `n/start.end` parsing and printing from `internal/monitor/banks.go` into `rom/monext.asm`. PR 5 (row 5).
9. **Overlays and images through the file device.** Place overlay segments and load images through the file device and the memory manager. PR 6 (row 7).
10. **Error texts in ROM.** Move the errno message table from Go into ROM. PR 7 (row 10).
11. **More `/dev` entries.** Add `/dev/null`, `/dev/zero`, `/dev/tty`, `/dev/rtc` and `/dev/random` (backed by the kernal's `RND`). PR 8 (D2).
12. **Timer and IRQ source.** A periodic timer with an IRQ for ticks, animation and `sleep` without polling; builds on opt-in hardware BRK (ADR 0079). PR 9 (D3).
13. **Sound device.** A small tone or square-wave port on the I/O page. PR 10 (D4).
14. **Joystick and mouse port.** Button and pointer input beside the keyboard. PR 11 (D5).
15. **Serial or network port.** A second transport for stdin and stdout; low priority, may be deferred. PR 12 (D6).
16. **Prebuilt ROM images.** Embed assembled kernal, monitor, shell and monext images, built by `asm`, instead of assembling at start. Last: it freezes the ROM layout. PR 13 (row 14).
17. **Hardware design deck and diagrams.** A Claude slide deck, with backing docs and diagrams under `docs/`, on how the machine could be built as real hardware: a 6502 with its supporting chips for memory management, ROM and RAM (address decoding, the bank-switch and window logic behind `BANKSEL` and the memory manager, ROM at `$D100`+, the I/O page, video RAM for banks 1–3). It may change which byte ranges are ROM, RAM and banks 1, 2 and 3, so settle it before items that fix the memory map, such as the prebuilt ROM images (16) and the I/O-page devices (11–15).
18. **Speed up the test, lint and bdd runs.** `make test`, `make lint` and `make bdd` take minutes (the features package alone took about 330 s in one run). Measure where the time goes per package, scenario and gate, then look for savings: shared machine setup across scenarios, running independent gates and packages in parallel, caching assembled ROM and compiled mini-C images, trimming slow scenarios, and path-aware gating in the hooks and CI (ADRs 0080, 0081). Record any change to the gates in an ADR.
