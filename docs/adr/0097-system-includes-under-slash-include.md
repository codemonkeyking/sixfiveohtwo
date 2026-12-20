# 97. System includes read as /include inside the machine

Date: 2026-12-20

## Status

Accepted

## Context

The shell assembles `/bin/name.asm` with the host, which lets an `.include` reach the system include directory (`include/kernal.asm`, `include/os.asm`) outside the mounted root ([ADR 0065](0065-lightweight-os.md)). `asm` ([ADR 0096](0096-native-assembler.md)) runs inside the machine and reads only through the OS file system, where `..` stops at `/`. With `examples/` as the root (`make run`), `asm life.asm` failed with `cannot include: ../include/kernal.asm`: the path clamps to `/include/kernal.asm`, and `examples/` has no `include/`. The features passed because they copied `include/` into the root.

## Decision

- **`/include/<name>` falls back to the system include directory.** A read-only open of a path under `/include/` that the root does not have reads the file of the same name in `IncludeDir` (`go65 -root`'s `$GO65_INCLUDE`, default `include`). The root's own files win, only regular files inside that directory are read (opened through `os.OpenRoot`, so no `..` or symlink leaves it), and writes, listings and `stat` are unchanged: `ls /include` still fails when the root has none.
- **No change to `asm`.** `../include/kernal.asm` from the root and `../../include/os.asm` from `/bin` both resolve to `/include/...`, so the examples assemble as they are. The fallback is in `internal/osfs`, so any program, including a C one, can read the system includes.

## Consequences

- `asm life.asm` and `asm bin/date.asm` work from the `examples/` root with no copy of `include/`.
- A program in the root can now read the include files by path, as a `.asm` program could already through the assembler. No other host file is reachable.
- The directory is not listed, so a program cannot discover it; only a name it already knows opens.
