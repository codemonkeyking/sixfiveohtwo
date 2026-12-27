# Design

## Context

Built by cc65, `mcc` compiled its own source; the result compiled small programs, but never ended on its own source. The C examples were tested with both compilers side by side.

## Goals / Non-Goals

**Goals:** a checkout that needs only Rust; the same programs; no test lost without a replacement.

**Non-Goals:** a standard library beyond what the examples use, an optimizer, function pointers.

## Decisions

**Committed images,** as the owner chose. The test that rebuilds them is what makes them trustworthy: they are a fixed point of their sources.

**Compile C out of sight in a second machine** for `-build host`. The shell gets an image, as from cc65, so nothing changes for pipes and redirects. The alternative, `run` in the session, loses both and writes beside the source.

**A cache by content.** Collecting what a build reads is needed anyway, to copy it. A hash of it replaces modification times, a list of dependencies and their edge cases.

**Far calls keep their state in page `$0300`,** which is free while a program runs. The soft stack cannot take it, as a callee expects its arguments on top.

**Digests in place of the second compiler.** Before cc65 leaves, both builds give one digest for each program; that number is what cc65 vouched for.

**Speed.** `asm` built by `mcc` is three times slower, so its hot paths are rewritten: reading lines, and finding a mnemonic by its first letter.

## Risks / Trade-offs

- [A wrong image and a wrong source could agree] → the c-testsuite, the features and the digests run with these images.
- [A change of `mcc` must be made with the old one] → `make tools` goes on until the result builds itself.
- [`xmas` is slower than it was with cc65] → its music keeps its time; the picture may miss a tick in 50.
