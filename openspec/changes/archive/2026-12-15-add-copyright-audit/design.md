## Context

No `LICENSE` or `NOTICE` file exists. Known sources: font8x8_basic (public domain, per `font.go`), masswerk's opcode table (cited in ADR 0048, tables embedded in tests), cc65 (zlib-style license, built from the pinned git tag V2.19, not vendored), Klaus Dormann's functional test (GPLv3, fetched, not committed), and Apple and C64 addresses (facts, but names may come from published manuals).

## Decisions

- Read-only audit first, fixes second. Check licenses from the repo (`tools/cc65/LICENSE` after `make cc65`, file headers, git log) and public sources; mark anything that needs network access and cannot be confirmed as unverified.
- Fix only what needs no owner choice: add citations and a `NOTICE`. List rewrites and the project license as open decisions.
- Facts (addresses, opcode timings) are not copyrightable, but copied tables, prose, and code are. The audit separates the two.

## Risks

- Verifying the font from memory is unreliable. The report compares against the upstream table if it is reachable, otherwise lists the font as unverified.
- This is not legal advice. The report says so.
