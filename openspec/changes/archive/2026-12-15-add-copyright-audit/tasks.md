## 1. Audit

- [x] 1.1 Font: compare `internal/text/font.go` with font8x8_basic (author Daniel Hepper, public domain); record the result and the license.
- [x] 1.2 Cycle counts and decimal mode: check ADR 0048 and 0057, the embedded cycle table in tests, and any copied prose; record terms and citation state.
- [x] 1.3 Apple II, IIe, IIgs and C64 names and addresses in `include/kernal.asm`, the memory map docs, and the deck: separate facts from copied text.
- [x] 1.4 cc65 (`Makefile`, `tools/cc65`), `lib/go65`, `include/go65.h`, and the Dormann ROM target: license and notice duties.
- [x] 1.5 `examples/orbits.asm`: source of the orbital elements, longitudes, and the Voyager 2 model.
- [x] 1.6 Scan `docs/`, `docs/deck/`, `README.md`, and `examples/` headers for copied text; check dependencies in `go.mod` for notice duties.

## 2. Report and fixes

- [x] 2.1 Write `docs/review/copyright-audit.md` (source, license, cited?, fix, unverified list, not-legal-advice line).
- [x] 2.2 Add citations and a `NOTICE` for each source the report says needs one.
- [x] 2.3 Add one line to deck `next`; add an ADR only if a license or notice policy is decided.

## 3. Review follow-up

- [x] 3.1 Add an MIT `LICENSE` and a README license section.
- [x] 3.2 Replace the VICE-style decimal reference with integer-arithmetic and binary-flag tests; update ADR 0057.
- [x] 3.3 Replace the orbit start longitudes with JPL Horizons values, refit the Voyager constants, and cite the source.
- [x] 3.4 Drop the dependency-notice finding: the repo ships source only.

## 4. Checks

- [x] 4.1 Run `make test`, `make lint`, and `make bdd`.
