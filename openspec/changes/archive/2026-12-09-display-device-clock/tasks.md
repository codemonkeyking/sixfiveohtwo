# Tasks

## 1. CPU store hook

- [x] 1.1 Add `OnStore` and `cpu.Store`; route STA/STX/STY/RMW stores through it; verify a unit test sees `$0400` on STA abs and does not fire on LDA
- [x] 1.2 Add ADR 0045 (write hook, processor does not import display) and an index row; verify `docs/adr/README.md` lists 0045

## 2. Display device

- [x] 2.1 Implement a display device over glyph/color/palette ranges with dirty + `Flush` using `FormatTextPage`; verify glyph `$0400` dirties and paints, `$0000` does not, and a second `Flush` without a store is a no-op

## 3. Clock

- [x] 3.1 Add a clock with default 1,023,000 Hz, `SetHz`, `Start`, `Sync` over an injected sleeper; verify default, 1000 Hz, reject 0, and `Sync` requests ~1 ms after 1000 cycles at 1 MHz

## 4. go65

- [x] 4.1 Wire device + clock on TTY `.asm` runs, add `-hz`, remove `showPage` and `framePause`; verify launch source has neither helper and `-hz` is parsed; a STA-to-`$0400` program flushes through the device
- [x] 4.2 Document `-hz` in the README Run section; verify 1,023,000 and `-hz` appear there

## 5. Integration

- [x] 5.1 Run `make test`, `make lint`, and `make bdd` and verify they pass
