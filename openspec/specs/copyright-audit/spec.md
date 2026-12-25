# copyright-audit Specification

## Purpose

Keeps a record of every outside source the repository uses, with its license and citation, and keeps the repository licensed and credited so that people who fork it know where each part came from.

## Requirements

### Requirement: The audit lists every outside source
`docs/review/copyright-audit.md` MUST list each outside source with its origin, its license or terms, whether the repo cites it, and a fix (citation, notice file, rewrite, or none needed).

#### Scenario: A finding is actionable
- **WHEN** a reader opens a finding
- **THEN** it names the file, the source with a URL, the license, and the fix

### Requirement: The audit covers the named sources
The audit MUST cover the 8×8 font table, the masswerk cycle counts, the NMOS decimal-mode behavior, the Apple II, IIe, IIgs and C64 names and addresses, the pinned cc65 build and the `six` C runtime, the functional test ROM, the orbital data and its model, and text copied into docs and the deck. It MUST state any source it could not verify.

#### Scenario: A source cannot be verified
- **WHEN** a source cannot be checked offline or has no findable license
- **THEN** the report says so and recommends a rewrite or removal

### Requirement: Cited sources are credited in the repo
Each source the audit finds to require attribution MUST be credited where it is used, and in a top-level `NOTICE` file when its license requires a notice.

#### Scenario: Font credit
- **WHEN** `crates/text/src/font.rs` is opened
- **THEN** its header names the font's author, license, and URL

### Requirement: The repository is licensed
The repository MUST contain a top-level `LICENSE` (MIT) and a `NOTICE` crediting outside sources. Test references and example data MUST NOT be taken from GPL code, and orbital data MUST name its source.

#### Scenario: Orbit data is sourced
- **WHEN** `examples/orbits.asm` is opened
- **THEN** its header names NASA/JPL Horizons as the source of the start longitudes
