## Why

The repository copies or derives material from outside sources: a font table, cycle counts, Apple II and C64 names and addresses, a pinned cc65 build, orbital data, and text in docs and the deck. It has no license file or notice file, and not every source is cited. Nobody has checked which sources need a license, a citation, or a rewrite.

## What Changes

- Audit each outside source: the 8×8 font (`internal/text/font.go`), the masswerk cycle counts (ADR 0048), the NMOS decimal-mode behavior (ADR 0057), the Apple II, IIe, IIgs and C64 names and addresses in the memory map and `include/kernal.asm`, the pinned cc65 build (`tools/cc65`, `Makefile`) and the go65 C runtime (`lib/go65`, `include/go65.h`), the Klaus Dormann functional test ROM fetched by `make functional-rom`, the orbital data in `examples/orbits.asm`, and text copied into `docs/` and `docs/deck/`.
- Write `docs/review/copyright-audit.md`: one finding per source with the source, its license, whether the repo cites it, and the fix (citation, notice file, or rewrite).
- Apply the zero-risk fixes the audit names: citations in file headers and ADRs, and a `NOTICE` or third-party file. Rewrites and a project license choice are listed, not decided.
- No behavior change.

## Capabilities

### New Capabilities
- `copyright-audit`: the audit report and its required coverage of outside sources.

### Modified Capabilities
- None.

## Impact

- New `docs/review/copyright-audit.md`; possible new `NOTICE`; comment-only edits to files that need a citation.
- The audit reports facts and risks, not legal advice. The font and the project's own license need the owner's decision.
- Deck `next` gets one line. Item 5 is already removed from `docs/backlog.md`.
