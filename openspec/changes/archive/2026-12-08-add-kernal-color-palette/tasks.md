# Tasks

## 1. Color `$26`

- [x] 1.1 Add `setcol` and `getcol` in `rom/kernal.asm` with JMP at `$FFD8` and `$FFDB`. Verify JSR `$FFD8` with A=`$70` leaves `$26=$70` and `$0400` unchanged, and JSR `$FFDB` with `$26=$12` returns A=`$12`.

## 2. Palette slots

- [x] 2.1 Add `setpal` and `getpal` with JMP at `$FFDE` and `$FFE1`. Pointer `$0A`/`$0B`. Verify SETPAL X=`$01` from `$0C00` writes `$E004`–`$E007` and not `$E040`, SETPAL X=`$10` leaves `$E000`, GETPAL X=`$00` copies `$E000`–`$E003` to `$0C10`, and `$FFFA` stays preset when the kernal loads.

## 3. Docs

- [x] 3.1 Name SETCOL, GETCOL, SETPAL, GETPAL, and `$0A`/`$0B` in `docs/kernal.md`, `docs/memory-map.md`, and the README kernal line. Verify each address appears.
- [x] 3.2 Add ADR 0038 (kernal may write one `$E000` slot), update `docs/adr/README.md`. Verify 0038 is listed.

## 4. Integration

- [x] 4.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm audit`. Verify they pass.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
