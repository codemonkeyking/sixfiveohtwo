# Design

## Context

`crates/computer` assembles `rom/{kernal,monitor,shell,monext}.asm` once in a process. `asm` writes an image from its lowest address up and refuses an origin that goes back, which these sources have, as their entries and routines fill gaps.

## Goals / Non-Goals

**Goals:** one file that is the ROM, and proof that it is its sources.

**Non-Goals:** the shell of `/bin` and its commands as images, which a root may replace; images of the four parts on their own, which overlap in range.

## Decisions

**One image of 12 KB,** the part of the ROM chip that the hardware design selects. Bytes that no source writes are 0.

**`make tools` sorts the sections** of each source by origin, has `asm` assemble that, and lays the four results over one another. No label moves, as each section has a fixed origin. Rejected: origins that go back in `asm`, which would need the whole image in memory or random access to its file.

**Two checks.** `crates/rom` compares with the host assembler, in milliseconds, and names `make tools`. The tests of the tools compare with `asm`. So the two assemblers also check each other on 6,747 lines.

**`Computer::new` returns a computer,** not a result.

## Risks / Trade-offs

- [An edit of a ROM source has no effect until `make tools`] → the test says so; the README does too.
- [A binary in the repository] → 12 KB, and it changes only with the ROM.
