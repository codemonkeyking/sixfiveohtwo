# 159. C is built inside the machine only, by tools whose images are committed

Date: 2026-12-26

## Status

Accepted

## Context

C programs had two compilers. cc65, built from source with a host C compiler, was the first ([ADR 0071](0071-cc65-c-programs.md)), and built `mcc`, `cpp`, `asm`, `cc`, `run` and `make`. Those build every example by now ([ADR 0125](0125-mini-c-builds-everything.md)), but not `mcc` with itself: that ran forever.

## Decision

- **cc65 goes**, with `make cc65`, `make clib`, `lib/six`, `include/six.h`, `-cc65`, `SIX_CC65`, its steps in CI and its license in the app.
- **The images of the six tools are in the repository**, in `examples/bin`, 169 KB. `make tools` builds them with the present ones, then with the results, until nothing changes. A test builds them once more and compares. The owner chose this over fetching them from a release, which would need the network for a checkout and a release for each change.
- **`-build host` still builds C out of sight.** `crates/cc` copies the tools, `/lib/mcc`, the source and what it includes to a temporary root, and runs `cpp`, `mcc` and `asm` there in a second machine. So a C program keeps its pipes and redirects in a headless session, and nothing is written beside it. Rejected: refusing C there, and queuing `run`, which loses both.
- **Its cache goes by content** (it supersedes [ADR 0078](0078-cache-compiled-c.md)). An entry starts with a SHA-256 of all that the build reads, tools included. Times and lists of dependencies are not needed.
- **In native mode an image that is not older than its source runs directly**, without `run`, so only the run that builds a program loses its pipe or redirect.
- **A call between overlay segments keeps its return address and segment in page `$0300`.** It took five bytes of the 6502's stack where a plain call takes two, and `mcc` ran over the 256 bytes when it parsed a deep expression of its own source. That was why it never ended.
- **`main`'s result is the exit status**, and 0 when it ends without a `return`. It was so with cc65 only.
- **What cc65 vouched for is recorded.** Before it left, both builds of `snake`, `clock`, `cplot`, `swarm`, `xmas` and `carols` gave the same digest of all their frames or notes. The tests keep those numbers.

## Consequences

- A checkout needs Rust and nothing else. It holds binaries, and a change to `mcc`, `cpp`, `asm` or `lib/mcc` changes several of them.
- Gone with cc65's library: `<conio.h>`, `<unistd.h>`, `malloc`, `errno` and `_oserror`, `stdin` as a stream, `fgets`, and `six_sys`. No example used them, but for test programs. There were never function pointers or `float` in `mcc`.
- A build takes longer than cc65 did: 1 second for `hello.c` and 9 for `xmas`, on a recent Mac. The next run takes neither.
- The tools are slower than cc65's builds of them. `mcc` takes 7.8 million cycles for `hello.c`, from 4.7. `asm` would have taken 849 million for its output, from 287; reading lines a block at a time and finding instructions by their first letter brought that to 332. The memory manager of the simulator copies plain memory at once now, which made programs with overlays three to four times as fast to simulate.
- `mcc`'s build of `xmas` missed one tick in 60 during the songs, and the music slowed with it. The music now plays the ticks that a slow pass has missed, and `carol_tick` looks at the voices only when one has something to do. A quarter of the passes still take more than a tick.
- The tests build all tools at every run, 25 seconds beside the others.
