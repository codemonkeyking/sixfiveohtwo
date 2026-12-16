# Copyright and citation audit

Date: 2026-12-15. Findings F1 to F5 were resolved the same day; each says how. This is an engineering audit of where the repository's outside material comes from. It is not legal advice. "Verified" means checked against the upstream text during this audit; "unverified" means it could not be checked and needs the owner.

## Summary

| # | Source | Where | License or terms | Cited before | Result |
|---|---|---|---|---|---|
| 1 | font8x8_basic | `internal/text/font.go` | Public domain | Name only, no author | Verified identical; credit added |
| 2 | masswerk NMOS cycle table | `internal/cpu/nmos_cycles_test.go`, ADR 0048 | Facts; page terms not stated | URL in ADR | Credit added to NOTICE |
| 3 | Bruce Clark, "Decimal Mode in NMOS 6500 series" | `internal/cpu/opcode/helpers.go`, ADR 0057 | Tutorial on 6502.org; terms not stated | Yes | Credit added to NOTICE |
| 4 | VICE-style decimal formulas | `internal/cpu/decimal_test.go` | VICE is GPL | Name only | Removed (F2) |
| 5 | Klaus Dormann functional test | `Makefile`, `internal/cpu/functional_test.go` | GPLv3 | Yes | Fine: fetched, never committed |
| 6 | cc65 V2.19 | `Makefile`, `lib/go65`, `include/go65.h` | zlib-style | Version pinned | Notice added; see F3 |
| 7 | Apple II, IIe, IIgs and C64 names and addresses | `include/kernal.asm`, `docs/`, ADRs | Facts | Named in ADRs | Fine; trademark note |
| 8 | Orbital data and model | `examples/orbits.asm`, `internal/computer/orbits_model_test.go` | Facts and own model | No | Replaced with JPL Horizons values (F4) |
| 9 | Go modules | `go.mod` | BSD-3, MIT, Unlicense and others | No | Not applicable: source only (F5) |
| 10 | Deck web fonts | `docs/deck/deck.json` | Google Fonts, open licenses | Linked, not copied | Fine |
| 11 | This repository's own license | repo root | MIT | n/a | `LICENSE` added (F1) |

## Findings, most important first

**F1. The repository had no `LICENSE`.** Resolved: an MIT `LICENSE` (copyright 2026 Code Monkey King) and a README license section were added. The NOTICE file keeps the third-party credits.

**F2. `decimal_test.go` called its reference formulas "VICE-style".** VICE is GPL-licensed, and the formulas' origin was not recorded. Resolved: the formulas are gone. The tests now check every valid BCD pair against plain integer arithmetic, and check for all 65,536 operand pairs and both carry values that SBC's N, V, Z and C and ADC's Z follow the binary result. ADR 0057 was updated to match. The hand-written vectors from Clark's tutorial remain, and the Dormann functional test covers decimal mode when fetched.

**F3. cc65 is built from source, not committed.** Only the pinned tag V2.19 and the build recipe are in the repo, so no cc65 code is redistributed. `lib/go65/*.s` and `*.c` import cc65 symbols (`zerobss`, `callmain`, `popa`, `zeropage.inc`) and follow the cc65 target layout, but the files read as original code. Fix: none needed for the source. If a future release bundles `tools/cc65` or a linked `go65.lib` (which embeds cc65 runtime code), ship cc65's license text with it. The NOTICE entry says so. Not compared line by line against cc65's own `crt0.s`; the similarity is in structure only.

**F4. The orbital start longitudes had no named source.** Resolved: the six longitudes in `examples/orbits.asm` now come from NASA/JPL Horizons (DE441, Sun-centered vector table, ecliptic of J2000), queried for each planet body at 1977-08-20 14:29 UT, Voyager 2's launch time: Earth 327.77°, Mars 44.36°, Jupiter 80.69°, Saturn 140.98°, Uranus 221.48°, Neptune 255.53°. They differ from the old values by at most 0.1°. The start-phase tables were updated, the generated Voyager constants were refitted with `ORBITS_FIT=1`, and the orbit tests pass. The file header and NOTICE cite the source. Dates and periods are public facts.

**F5. Go dependencies.** Not applicable: the repository ships source only, and anyone who clones it downloads their own dependencies under their own licenses. Spot checks, for the record: Fyne v2.8.4 is BSD-3-Clause, `go-gl/gl` is MIT, `go-text/typesetting` is Unlicense or BSD. If binaries are ever released, run a license scanner first.

**F6. Platform names in docs and ADRs.** "Apple", "Apple IIe", "IIgs" and "C64/Commodore" are trademarks. They are used descriptively ("Apple-style", "C64 RAM Expansion Unit"), which is ordinary compatibility wording. Addresses such as WAIT at `$FCA8` and RDKEY, and the soft-switch layout, are functional facts. The kernal here is not a copy of Apple's monitor ROM or the C64 KERNAL. No ROM bytes or listings from either were found in the repository. Fix: NOTICE states the project is not affiliated with or endorsed by those companies.

## Source-by-source evidence

1. **Font.** `internal/text/font.go` rows for U+0020 to U+007E were compared by script with upstream `font8x8_basic.h` fetched from the dhepper/font8x8 repository: all 95 rows are identical. Upstream header: author Daniel Hepper, "License: Public Domain", itself based on Marcel Sondaar's public domain VGA font. Credit added to the `font.go` header.
2. **Cycle counts.** `nmosCycles` has base cost, a `*` flag and a `**` flag per legal opcode. These are per-instruction hardware timings. They are facts, but the arrangement follows masswerk's page, so the page is credited in NOTICE. The test fetches nothing.
3. **Decimal mode.** `helpers.go` credits Clark. The ADC and SBC sequences are the same facts as his appendix. Credited in NOTICE.
4. **Dormann ROM.** Listed in `.gitignore` (`internal/cpu/testdata/6502_functional_test.bin`). `make functional-rom` downloads it; the repo never contains it. The test skips when the binary is absent.
5. **Deck.** `deck.json` links Google Fonts (Space Grotesk, Inter, JetBrains Mono, Orbitron) by URL. All are distributed under open licenses (SIL OFL), so linking is fine and nothing is copied into the repo. This license claim is from general knowledge and was not re-checked online.
6. **Docs, deck and README text.** A search for quoted or copied passages, `http` links, and vendor names found only descriptive mentions (ADRs 0021, 0023, 0025, 0067, 0072; `docs/kernal.md`; `docs/memory-map.md`). No block of text copied from a manual or website was found. The AI-agent skill files under `.agents/skills/` declare `license: MIT` in their headers.

## Not verified

- Licenses of `godog`, `x/image`, `BurntSushi/toml` and the other indirect modules (not needed while the repo ships source only).
- Whether the masswerk page grants any reuse terms beyond what it states publicly.
