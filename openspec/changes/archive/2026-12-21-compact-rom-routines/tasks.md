# Tasks

## 1. Measure

- [x] 1.1 Add a test helper that prints the free ranges of `$D000`–`$FFFF` for the assembled images, and record the starting numbers (free ROM 1,053 bytes; extension window 99; shell window 140). Verify by running the test and comparing to `docs/memory-map.md`.
- [x] 1.2 For each candidate (hex output, hex parsing, `skipsp`, `crout`, inline strings, kernal `MMCMD` and `wrap_cr` sites), compute the bytes saved per window with a scratch assembly. Keep a candidate only when it frees bytes in its own window.

## 2. Merge

- [x] 2.1 Share hex digit output: one routine in the monitor image, called by the monitor, extension, shell, and loader. Verify with the monitor register display, `D` listing, `ls -l`, and the loader's `$XXXX` messages in existing tests.
- [x] 2.2 Share hex digit parsing between the monitor and extension. Verify with the existing monitor and `n/` bank-line tests.
- [x] 2.3 Measured and dropped: inline strings (only three single-use strings) and the kernal `MMCMD` and `wrap_cr` merges (the sites differ). Instead share the shell's missing-operand message between `mkdir` and `rm`, and the extension's `upper` through `TOUPPER`. Verify with the shell and monitor tests.
- [x] 2.4 `skipsp` and `crout` stay separate: the monitor and extension keep their cursor in different variables, and the shell's `crout` is two bytes. Record this in the ADR.
- [x] 2.5 Pin each shared address in `rom/shared_test.go`, with a test that the monitor source holds no reference to the shell, and ratchet `rom/free_test.go` to the new free bytes.

## 3. Docs and gates

- [x] 3.1 Write the next ADR (shared ROM routines); add it to `docs/adr/README.md` and the AGENTS.md record list.
- [x] 3.2 Update `docs/memory-map.md` (shared addresses, new free ROM), the `memmap`, `monitor` and `glance` slides, and republish the deck artifact.
- [x] 3.3 Run `make test`, `make lint` and `make bdd`.
