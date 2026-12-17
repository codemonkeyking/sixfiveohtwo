# 83. A C build may read only the mounted root and the toolchain's headers

Date: 2026-12-16

## Status

Accepted

## Context

No path reaches a host file outside the mounted root, but cc65 opens `#include` files itself, so a C source in the root could read any host file (issue #67). cc65 expands macros on `#include` lines, so a scan of the source in Go would have to copy its preprocessor. `--create-dep` writes nothing when a compile fails, and the error text can quote the file.

## Decision

Run cc65 with `-v`, which names every file it opens, also when the compile fails. `cc.Toolchain.Root`, set by `go65 -root`, limits those files and the source, after symlinks, to the root, `go65/include` and `share/cc65/include`. Anything else discards the image and the compiler's messages. A stdout line cc65 is not known to print is treated the same way. `CC65_INC` is removed from the environment. The cache (ADR 0078) takes its input list from the same output, now including system headers, and checks it again on each load.

## Consequences

cc65 still opens the outside file; nothing from it reaches the 6502 or the screen. The check depends on the wording of cc65's verbose output, so a toolchain upgrade (ADR 0071) has to pass the `internal/cc` tests. The first run after this change recompiles cached programs. `include/`, which `.asm` files may include, is not available to C.
