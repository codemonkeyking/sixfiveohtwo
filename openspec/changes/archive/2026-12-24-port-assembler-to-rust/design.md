# Design

## Context

ADR 0133 has the strategy and ADR 0134 the processor. These packages are 1,400 lines of Go with 1,400 lines of tests. `internal/assemble` leans on Go's `regexp` (20 patterns) and `path/filepath`, and works on bytes that need not be UTF-8.

## Goals / Non-Goals

**Goals:** the same bytes, pixels and texts; crates that step 4 can use as they are.

**Non-Goals:** a better assembler. Oddities stay, such as opcode `$00` for `LDX ($10,X)`, since a source may rely on them and the parity check would report them. The macro crash is the one exception, because a crash is nobody's intention.

## Decisions

### 1. Patterns by hand, no regex crate

Each pattern is a word, a separator and a rest, or a prefix and a suffix. A few small functions over bytes do that. Rust's standard library has no regular expressions, and the `regex` crate would be the first dependency for 20 lines of code. The damaged sources of the parity check cover the corners: spaces that Go's `\s` takes and `TrimSpace` does not, and the other way round.

### 2. Sources are bytes

Source is `&[u8]`, as Go's strings are. Paths are `Path`. Error texts are strings, with invalid UTF-8 replaced; such a source is refused in both, but its text may differ.

### 3. File errors read as Go's

Go prints `open x.asm: no such file or directory`, Rust `No such file or directory (os error 2)`. A small function in the module `hostfile` of `assemble`, which `load` depends on, builds Go's form from the operation, the path and the system's text. Steps 5 and 6 use it too, since users and tests see these texts.

### 4. The assembler takes a processor on any bus

`GO` runs code, so assembling needs the whole `Cpu<B>`. Memory is written at the very end, so no snapshot of 64 KiB is needed to undo a failure.

### 5. The display device is told of stores

In Go it hooks itself into `OnStore`. In Rust a bus sees every store (ADR 0134), so the device has `on_store`, and the computer's bus will call it. `flush` gets the mode and the banks as arguments instead of holding callbacks into the computer. A picture is a plain `Image`: width, height and RGBA bytes.

### 6. The clock when cycles go back

If the cycle total is lower than at the start, Go converts a huge number to a duration: on arm64 it would sleep for centuries, on amd64 not at all. Hosts restart the clock before that can happen. Rust starts the clock again from there. Real time cannot be compared, so the clock has unit tests only.

### 7. Shared trace code, second pair of programs

The generator, digest and block printing move from `cputrace` to `internal/parity/trace` and `crates/trace`. `hosttrace` is the new pair. Its blocks:

1. each `.asm` file that git tracks, by path, as a file with includes and as overlays;
2. 200 damaged copies of each: a byte dropped, doubled, swapped or replaced, a line dropped or repeated, seeded by the path. A `GO` line may run a damaged program; it stops at the instruction limit, in both alike;
3. a list of hand-written sources for each directive and error;
4. text functions with every row, column, color and slot in and just out of range;
5. random banks through every format and both screenshots.

A file list on the command line keeps both programs from walking directories in different orders. `make parity` runs both pairs at once.

### 8. Gates

`rom/`, `include/`, `examples/` and `lib/` add `rust` to their gates, because parity reads their sources. `internal/display/window/` does not select `rust`; it has no Rust version yet.

## Risks / Trade-offs

- [Hand-written matching differs from a pattern in a corner] → 200 damaged copies of each of 37 files, and hand-written cases.
- [An `.asm` commit costs a few seconds more] → accepted; the gate is under ten seconds.
- [Unported Go changes to these packages] → the gate fails, as for the processor.
