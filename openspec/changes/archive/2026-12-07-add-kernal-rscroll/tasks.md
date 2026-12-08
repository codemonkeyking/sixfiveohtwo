# Tasks

## 1. RSCROLL

- [x] 1.1 Add `rscroll` in `rom/kernal.asm` with JMP at `$FFD5`. Verify JSR `$FFD5` with `$41`/`$70` at row 0 col 0, `$42`/`$12` at row 22 col 0, `$26=$07`, `$0B80=$AA` leaves `$0450=$41`, `$D850=$70`, `$0B30=$42`, `$0400=$20`, `$D800=$07`, `$0B80=$AA`.
- [x] 1.2 ADR 0032 for RSCROLL. Verify `docs/adr/README.md` lists it.

## 2. Examples

- [x] 2.1 Add `examples/rscroll.asm` and `examples/rscroll.js` (play from scroll.js). Verify the source contains `JSR $FFD5`.
- [x] 2.2 After the greeting in `examples/hello.asm`, twelve `JSR $FFD5` with BRK using `$34`. Verify the source contains `JSR $FFD5` and `LDA #12`.

## 3. Map

- [x] 3.1 Name `$FFD5` RSCROLL in `docs/memory-map.md` and the README kernal line. Verify both mention `$FFD5`.

## 4. Integration

- [x] 4.1 Run `npm test`, lint, BDD, and audit. Verify they pass.
