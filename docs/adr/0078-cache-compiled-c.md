# 78. A host cache for compiled C programs

Date: 2026-12-14

## Status

Superseded by [ADR 0159](0159-no-more-cc65.md)

## Context

The shell compiled a `.c` file with cc65, ca65 and ld65 on every run (ADR 0071), taking a noticeable part of a second even for a small program. The mounted root can be read-only, and ADR 0071 keeps build files out of it.

## Decision

- `cc.Toolchain.CompileCached(src, dir)` saves the load image in a host cache directory, never beside the source: `$GO65_CACHE`, else `go65` under `os.UserCacheDir()`. An entry is `<sha256 of the absolute source path>.img` plus a `.dep` file listing the files the build read, taken from `cc65 --create-dep`, so local `#include "..."` headers count.
- A saved image is fresh when its modification time is not before that of the source, every listed file, `go65.lib`, `go65.cfg`, `include/go65.h` and the `cc65`, `ca65` and `ld65` binaries. A missing or unreadable `.dep`, or an unreadable input, makes it stale.
- A failed compile saves nothing and removes the old entry. Entries are written through a temporary file and a rename. A cache directory that cannot be written is ignored, so the program still runs.
- `Toolchain.Compile` stays uncached. `cmd/go65` uses the cached form for `-root`.

## Consequences

- A second run of an unchanged `.c` file skips the compiler.
- Modification times decide, so an edit within the file system's time resolution of the save can be missed, and `touch` forces a rebuild.
- The cache grows by one image per source path and is never pruned; deleting the directory is safe.
