# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

## Priority

What unblocks other items or is itself unblocked comes first, then the least complex. The sizes are estimates, made before any planning. Update this table when an item is added or removed.

| Order | Item | Size | Why here |
|---|---|---|---|
| 1 | item 1, the first run keeps its redirect | Medium | The shell has 39 and 13 bytes free, so room comes first |
| 2 | item 2, C library functions | Medium | No example needs them yet |

## Items

All but the packing of the ROM are from the review of 2026-12-26, which came after ADR 0161.

1. **The first run keeps its redirect.** In native mode a program that is not built yet, or whose source is newer, loses its pipe or redirect (ADR 0100); from the second run on it keeps them (ADR 0159). The shell could queue the build and then the line as it was typed.
2. **C library functions.** Gone with cc65 or never there: `fgets`, `fgetc`, `stdin` as a stream, `strncpy`, `strncmp`, `atoi`, `malloc` and `free`. The c-testsuite wants `calloc`, `strncpy` and `fgetc`.
