# Design

## Context

The shell assembles `/bin/name.asm` through the host (`internal/assemble`, about 830 lines of Go), and `mcc` is a one-pass mini-C program with its tables in aux banks through `mm_stash`/`mm_fetch` (ADRs 0086, 0090, 0091). `cpp` and `make` set the pattern for a large mini-C `/bin` program built by cc65 first and by `mcc` later. See proposal.md for motivation.

The largest inputs are `crt.asm` (1,779 lines), `stdio.asm` (1,175) and mcc's own output (tens of thousands of lines), so the source cannot be held in memory and the label table cannot be small.

## Goals / Non-Goals

**Goals:**
- Same bytes as the host assembler for every source it accepts, minus overlays and `GO`.
- Assemble `mcc`'s output for the samples and for `cpp` without overlay mode.
- Built by cc65 first and by `mcc` itself, like `cpp`.

**Non-Goals:**
- `.overlay` segments and `GO` (the image format has neither); a later change can add a segment trailer.
- New syntax, listings, or relocatable objects.
- Replacing the host assembler, which the shell, the monitor and tests still use.

## Decisions

- **Two passes over the file, not the memory.** Pass 1 reads source lines (and includes) to size every instruction and define labels; pass 2 reads them again and writes bytes. Re-reading costs time but no RAM. Alternative: tokenize once into a temp file; rejected as a second format for little gain.
- **Same size rule as the host.** An operand is zero-page only when its value is known and below 256 in pass 1, so a forward label is absolute in both passes and sizes cannot change between passes. The equivalence test pins it.
- **Symbols in aux bank 2**, next to `mcc`'s name tables. Entries hold the full name (up to 31 characters; longer is an error) and a 16-bit value, in open addressing over a fixed table. A limit of 2,048 symbols is checked and reported as `too many symbols`.
- **Macros as stored text.** `.macro` bodies go to an aux text pool and expand by parameter substitution as the host does (`substitute`/`expandMacros` are the reference), in both passes.
- **Origin first, bytes in order.** Pass 1 finds the first origin, which becomes the two header bytes. Gap and backward-origin handling follow what `assemble.go` does for sparse writes (see Open Questions).
- **Include handling copies `mcc`.** Relative includes resolve from the including file, `/`-paths from the root, with a depth limit and a cycle check on a path stack.
- **Mnemonic table in C data**, generated from `internal/cpu/opcode` and checked by a Go test row by row, so a new opcode cannot drift.
- **Split like `mcc`:** `examples/bin/asm.c` includes `examples/src/asm/*.c`.

## Risks / Trade-offs

- [Program plus tables may pass what fits below `$C800`] → symbols and macro text live in aux; build with cc65 first, check the size in task 3.2, and add `-overlay` only if needed.
- [Two passes over mcc's output are slow on the simulator] → measure on `crt.asm` first; no spec ties to a time.
- [Divergence from the host assembler] → a Go test assembles the examples and every sample's `mcc` output both ways and compares bytes; the host assembler stays the reference.
- [Host quirks must be copied] → task 1.1 lists them from `encodeOp` and `classifyOperand` before the encoder is written.

## Open Questions

- Whether an origin that moves backwards or leaves a gap fills with zeros or fails. Task 1.1 reads `assemble.go` and matches it; either answer changes no spec text.
