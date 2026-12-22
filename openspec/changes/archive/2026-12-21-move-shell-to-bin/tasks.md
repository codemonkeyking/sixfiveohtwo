# Tasks

## 1. Measure and split

- [x] 1.1 List the labels the ROM syscall stubs, `sys_queue` and the loader call, and the shell-only code; record bytes for the ROM half and the `sh.asm` half. Verify the `sh.asm` half fits in 4 KB with room to spare.
- [x] 1.2 Split `rom/shell.asm` into the ROM part and `examples/bin/sh.asm`, still assembled in ROM, with the entry table at the front of the shell part. Verify `make test` and `make bdd` are unchanged.

## 2. Boot and residence

- [x] 2.1 Assemble `sh.asm` at `$BB00`; add the boot stub (`sys_load` of `/bin/sh`, then `/bin/sh.asm`; `JMP (ENTRY)`; on failure print the text and `JMP MONITOR`) and `SHABORT`/`SHWARM` stubs that check `$BB00`. Verify with a Go test that boots a root with `bin/sh.asm` and shows the prompt.
- [x] 2.2 Allow the boot load to write the shell region: loader flag, and the host exemption for `/bin/sh` and `/bin/sh.asm`. Verify a program image at `$BB00` is refused with `writes shell memory at $BB00` in the loader and the host paths, and memory is unchanged.
- [x] 2.3 Make the monitor's `X`/`Q` and `WithStart(Shell)` work when no shell is loaded (monitor prompt, no jump). Verify a root with no `bin/sh` and one with a broken `bin/sh.asm` both reach `* `.
- [x] 2.4 Remove the shell from the ROM image and the shell-only free-ROM expectations; update `rom/firmware_test.go` and `rom/free_test.go` to the new layout. Verify the free ROM rose by about 3 KB.

## 3. Test roots

- [x] 3.1 Make the test root helper (`newOS`, `mount`, `features/` steps, `cmd/go65` tests) install `bin/sh.asm`. Verify the whole suite passes.

## 4. Overlay window and C programs

- [x] 4.1 Shrink the overlay window to `$7800`–`$BB00`: `crt.asm` (`MCOVSIZE`), `assemble.OverlayBase` limits, the loader's segment limit, `mcc`'s default segment size, ADR 0091 references. Verify the overlay features and the `many.c` scenario.
- [x] 4.2 End MAIN at `$BB00` in both `go65.cfg` files. Verify every `/bin` program and example links and runs (`make bdd`), and that a C program over the limit is refused by the linker.

## 5. Docs and gates

- [x] 5.1 Write the ADR (shell in `/bin`, superseding the shell-in-ROM parts of ADR 0065 and the 20 KB window of ADR 0091); add it to `docs/adr/README.md` and the AGENTS.md list.
- [x] 5.2 Update `docs/memory-map.md`, `docs/hardware.md` and the hardware slides (`hwmap`, `hwbank`, `hwfind`), `docs/os.md`, and the `memmap`, `os`, `syscalls`, `glance`, `next` slides; republish the deck.
- [x] 5.3 Run `make test`, `make lint` and `make bdd`.

## Workflow follow-up

- Archive the change and commit to the branch.
