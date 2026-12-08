# Tasks

## 1. SCROLL

- [x] 1.1 Add `scroll` in `rom/kernal.asm` with JMP at `$FFEA`. Verify JSR `$FFEA` with `$41`/`$70` at row 1 col 0 and `$42`/`$12` at row 23 col 0 and `$26=$07` leaves `$0400=$41`, `$D800=$70`, `$0B30=$20`, `$DF30=$07`, `$0B80=$AA`.

## 2. CHROUT

- [x] 2.1 On `$25>=24`, JSR scroll, set `$25` to 23, then write. Verify A=`$5A`, `$25=$18`, `$24=0`, `$26=$70`, glyph `$41` at row 1 col 0 writes `$0400=$41`, `$0B30=$5A`, `$25=$17`.

## 3. Docs

- [x] 3.1 Add ADR 0029 for kernal SCROLL vs host `copyRows`. List it in `docs/adr/README.md` and `AGENTS.md`.
- [x] 3.2 Name `$FFEA` in `docs/memory-map.md` and the README kernal line.

## 4. Integration

- [x] 4.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0.

## Workflow follow-up

- Archive the change after review.
- Commit and push only when asked.
