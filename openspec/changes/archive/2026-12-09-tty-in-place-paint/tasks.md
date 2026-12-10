# Tasks

## 1. Display device paint

- [x] 1.1 Change `Flush` to home the cursor and write the text page without erase-display; keep `ClearTerminal` for the examples runner. Verify a glyph `$0400` paint contains `CSI H` and the glyph, does not contain `CSI 2J`, and a second flush with no store writes nothing.

## 2. go65 test

- [x] 2.1 Update the STA `$0400` BRK launch test to expect home-plus-page, not erase-display. Verify it fails if `CSI 2J` appears and passes on `CSI H` plus the stored glyph.

## 3. Exit after .asm

- [x] 3.1 After a loaded `.asm` run, return without `monitor.Start` or the TTY banner; start the monitor only when no files are given. Verify an RTS program does not start the session and a no-file TTY still prints `6502 monitor`.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, and `make bdd` and verify they pass.
