# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

## Priority

What unblocks other items or is itself unblocked comes first, then the least complex. The sizes are estimates, made before any planning. Update this table when an item is added or removed.

| Order | Item | Size | Why here |
|---|---|---|---|
| 1 | item 1, faster passes of `xmas` | Medium | The show drops frames; the music keeps its time |
| 2 | item 2, faster builds | Medium | Every first run waits for them |
| 3 | item 3, macOS in CI | Small | A break shows only on the owner's Mac |
| 4 | item 4, the first run keeps its redirect | Medium | The shell has 39 and 13 bytes free, so room comes first |
| 5 | item 5, C library functions | Medium | No example needs them yet |

## Items

All but the packing of the ROM are from the review of 2026-12-26, which came after ADR 0161.

1. **Faster passes of `xmas`.** During the songs 23% of the passes take more than a tick of 17,050 cycles, and one tick in 60 is lost to the picture. Those that turn the sky or move the smoke take 18,000 cycles on average, the others 12,000, so moving work from one kind to the other may be enough. Turning two stars at a time in place of three brought most back but made the sky turn in 60 minutes, and the spec allows 30 to 45.
2. **Faster builds.** The first run of `hello.c` takes 1 second and that of `xmas` 9, nearly all of it in `asm`: 332 of the 343 million cycles for `hello.c`. A third of that reads lines, most of them comments of `crt.asm` and `stdio.asm`. Ideas: a library without comments that `make tools` writes, only the library functions that a program uses, or symbols of the library kept between builds.
3. **macOS in CI.** The workflow runs on Linux only, so `crates/window/src/dock.rs`, the speaker on CoreAudio and `make dmg` are built nowhere but on the owner's Mac. A job that builds and lints on macOS would catch a break. The workflow also names its actions by tag (`actions/checkout@v7`), which their owner can move; a commit hash cannot be.
4. **The first run keeps its redirect.** In native mode a program that is not built yet, or whose source is newer, loses its pipe or redirect (ADR 0100); from the second run on it keeps them (ADR 0159). The shell could queue the build and then the line as it was typed.
5. **C library functions.** Gone with cc65 or never there: `fgets`, `fgetc`, `stdin` as a stream, `strncpy`, `strncmp`, `atoi`, `malloc` and `free`. The c-testsuite wants `calloc`, `strncpy` and `fgetc`.
