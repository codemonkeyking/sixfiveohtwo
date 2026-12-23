# 74. Kernal and zero-page names have four or more characters

Date: 2026-12-14

## Status

Superseded by ADR 0124

## Context

The assembler reads a three-letter word at the start of a line as a mnemonic, so a three-letter `=` name such as `HFG` fails with "undefined label". `include/kernal.asm` already works around this with names like `KCLS` and `KRND` ([ADR 0049](0049-documented-asm-includes.md)). Adding the HCHAR colors as `HFG` and `HBG` broke every `/bin` program that includes the file, and only the Godog run showed it.

## Decision

- Every new name in `include/kernal.asm` and `include/os.asm` (entry points, zero-page slots, soft switches, and constants) has at least four characters. Entry points keep the `K` prefix.
- A short name is not tolerated because it happens not to be a mnemonic today: the assembler gains no mnemonics, but a reader cannot tell which short names are safe.

## Consequences

- The names `HCHINK`, `HCHBACK`, and `HCHFLAG` replace the three-letter ones.
- Existing names are not renamed. `FD` in `include/os.asm` is the one short name left; it is not a mnemonic.
- A reader who sees a long name for a small value knows it is the assembler, not style.
