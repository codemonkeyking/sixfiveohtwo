# Tasks

## 1. PLOT

- [x] 1.1 Add `plot` in `rom/kernal.asm` with JMP at `$FFED`. Verify JSR `$FFED` with X=`$21` Y=`$0B` leaves `$24=$21`, `$25=$0B`, `$0400` unchanged.
- [x] 1.2 Reject out of range. Verify X=`$50` Y=`$0B` with `$24=$05` `$25=$06` leaves those bytes unchanged.
- [x] 1.3 ADR 0031 for PLOT. Verify `docs/adr/README.md` lists it.

## 2. Hello

- [x] 2.1 After the scroll loop in `examples/hello.asm`, `LDX #33` `LDY #11` `JSR $FFED` then CHROUT the greeting. Verify the source matches those bytes and `Hello, World!`.

## 3. Map

- [x] 3.1 Name `$FFED` PLOT in `docs/memory-map.md` and the README kernal line. Verify both mention `$FFED`.

## 4. Integration

- [x] 4.1 Run `npm test`, lint, BDD, and audit. Verify they pass.
