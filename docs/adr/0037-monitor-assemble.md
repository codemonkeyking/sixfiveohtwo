# 37. Monitor assemble through host encode

Date: 2026-12-08

## Status

Accepted

## Context

The resident monitor deposits hex and lists it with `D` (ADR 0036). Operators still encode mnemonics by hand. A mnemonic table in `$F000`–`$F7EF` will not fit. `assemble.js` already encodes NMOS lines for files, with bare digits as decimal.

## Decision

Parse `address:` in `rom/monitor.asm`. A complete hex-byte list still pokes in firmware. Any other nonempty payload yields `$28 = 6` with the address in `$29`/`$2A`. `monitor.js` requires one 3-letter mnemonic, rewrites bare numbers as hex `$` literals, and calls `assemble` at that origin. Success prints `$addr: bytes` then `$next: ` (no `*`), sets `$1F` and next PC `$20`/`$21`. Failure prints the existing invalid-command text through `COUT`, writes nothing, and clears `$1F`. An empty line while `$1F` is set returns to `*`.

## Consequences

- Firmware and the host adapter stay in step: ROM parses, JS encodes, both still print via COUT.
- `800: A9 42` stays a hex poke with no listing and does not open line-entry.
- Prompt `#10` is `$10`; file sources keep decimal bare digits.
- The processor does not import the assembler.
