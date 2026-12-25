# 135. The Rust assembler and display need no crates and read as Go

Date: 2026-12-24

## Status

Accepted. Extends ADR 0133 and 0134.

## Context

Step 2 of the port brings `assemble`, `load`, `text`, `video`, `clock` and `display`, without the window. The Go assembler matches lines with 20 regular expressions and works on bytes that need not be UTF-8. Users and tests see its errors, and those of files.

## Decision

- **Lines are matched by hand**, with a few functions over bytes. Rust's standard library has no regular expressions. Rejected: the `regex` crate, a first dependency for patterns that are a word, a separator and a rest.
- **Oddities are kept**, such as opcode `$00` for an indirect mode that an instruction does not have. One bug is fixed in both languages: a macro called with too few arguments crashed, and is now an error.
- **File errors read as Go's**, such as `open x.asm: no such file or directory`. The module `hostfile` in `crates/assemble` makes them, and cleans paths as `path/filepath` does. Later steps use it too.
- **A program goes to memory only when all of it is assembled**, so an error needs no copy of memory to go back to.
- **The display device is told of stores** by the bus, which sees them all, and gets the mode and the banks when it paints. In Go it hooks the processor and calls back into the computer. A picture is a plain struct of width, height and RGBA bytes.
- **The clock starts again when cycles go back** to before its start. In Go that case depends on the processor of the host.
- **`hosttrace` is a second pair of parity programs.** It assembles every `.asm` file of the repository and up to 200 damaged copies of each, and hand-written sources in `internal/parity/hosttrace/sources.txt`, and compares origin, segments, memory and error texts. It also compares text addresses, palette, font, the text formats, and every pixel of screenshots. What the pairs share is in `internal/parity/trace` and `crates/trace`. The clock follows real time and has unit tests only.

## Consequences

- The workspace still has no dependencies.
- An error that quotes bytes that are not UTF-8 may read differently in the two versions.
- 6502 sources select the `rust` gate too, because parity assembles them.
- Matching by hand has to be checked when a directive is added; the damaged copies do that.
