# 137. The Rust computer is a processor whose bus is the devices

Date: 2026-12-24

## Status

Accepted. Extends ADR 0133 and ADR 0134.

## Context

Step 4 of the port brings the computer: aux banks, switches, memory manager, timer, sound registers, clock, standard-I/O and file ports, the ROM, and the keys. In Go the devices are closures over the whole computer, and the display and the movie recorder wrap `OnStore` and set `OnVideo` to learn that the picture changed. Rust's ownership rules make such callbacks into the owner awkward.

## Decision

- **`Computer` is a `Cpu<Devices>`.** `Devices` owns the banks and all device state and implements `Bus` (ADR 0134), which gets the core at each access. The host's services are trait objects that it owns: `FileDev`, `StdIo` and `SoundSink`. A service that serves two of them shares its own state.
- **A counter tells that the picture changed.** `Devices::picture()` goes up with every store or memory-manager command that changes the text page, the palette, a hires page or the mode. Whoever draws keeps the number it drew, so nothing points back into the computer, and several can watch.
- **`crates/rom` holds the four sources** with `include_str!`. The image is assembled once in a process, as in Go.
- **`jiff` 1.1.1 gives the local time**, pinned exactly, with only its system time zone features. The standard library knows no time zones. On macOS and Linux it needs no package but its own `jiff-core`, reads the zone files as Go does, honors `TZ`, and is under the MIT license or the Unlicense. Rejected: `chrono`, with more packages; `time`, which may refuse to tell the local offset; and a reader of our own for `/etc/localtime`.
- **`crates/keyboard` waits in threads.** With a window and standard input it starts a thread for a read of each, and takes the first result from one channel. A read that lost stays under way, and its key is for the next wait, as with Go's goroutines.
- **`go65-cpu`, `go65-assemble` and `go65-computer` are optimized in debug builds**, with overflow checks, because the ROM's tests run billions of cycles.
- **For coverage each test runs in a process of its own**, by `scripts/each-test.sh`, which cargo calls as its runner. Test threads share the coverage counters and wait for each other at every branch: the orbits tests took 154 seconds that way and take 14 now. Rejected: `cargo-nextest`, a tool more to pin and install for these few lines.
- **`machinetrace` is the fourth pair of parity programs.** It compares the new machine byte by byte; random traffic in the I/O page and the window, with services that answer at random and log what they are asked; every kernal entry of `include/kernal.asm` from random states; and the examples with random keys. Each line has the picture counter, which the Go side counts in its callbacks.

## Consequences

- The ROM is tested from both languages until Go goes. A change to a routine needs its test in both.
- The two tests of `/bin/sh` in the ROM's image wait for step 5, which brings the files.
- A new device implements loads and stores in a module of its own, and gets a range in `Devices`.
