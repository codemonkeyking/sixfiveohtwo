# Design

## Context

`internal/computer` is 1,440 lines with 6,557 lines of tests. Its devices hang on closures over the whole computer. ADR 0134 made room for them: a bus gets the core at each access.

## Goals / Non-Goals

**Goals:** a computer that step 5 can mount files on; the ROM's tests in Rust.

**Non-Goals:** changing a device, the ROM, or the memory map.

## Decisions

### 1. `Computer` is a processor whose bus is `Devices`

`Devices` owns the three aux banks and all device state and implements `Bus`. Host services are trait objects that it owns: `FileDev`, `StdIo` and `SoundSink`. Step 5 shares one root between the first two by a cell of its own.

### 2. A counter tells that the picture changed

In Go the display and the movie recorder wrap `OnStore`, and set `OnVideo` for the memory manager. In Rust `picture()` is a number that goes up with every change, from a store or a command. Whoever draws keeps the last number it drew. So no callback points back into the computer, and several can watch.

### 3. ROM as a crate

`crates/rom` has the four sources by `include_str!`. The image is assembled once in a process, as in Go. The function that assembles takes sources, so that a bad one can be tested.

### 4. The clock

The standard library knows no time zones. `jiff` 1.1.1, with only `std`, `tz-system` and `tzdb-zoneinfo`, reads the system's as Go does, honors `TZ`, needs no other package here, and is under the MIT license or the Unlicense. Rejected: `chrono`, with more packages; `time`, which may refuse to tell the local offset; and reading `/etc/localtime` ourselves. Tests set the time.

### 5. Keyboard

Go races two goroutines, for a window and standard input. Rust starts a thread for a read of each and takes the first result from one channel. A read that lost stays under way, and its key is for the next fill, as in Go.

### 6. Tests

Tests are ported by hand, with their references: canvas, sprite and turning models, and the orbits model. Two pinned hashes come from pages laid out with Go's random generator, so the tests have that generator in 20 lines. The fit of the orbits constants, a tool that hides in a skipped test, is ported as an ignored test, and must print what Go's prints. `cpu`, `assemble` and `computer` are optimized in debug builds, with overflow checks, because these tests run billions of cycles.

### 7. Parity

`machinetrace` in both languages:

1. the new machine: digests of memory and banks;
2. random traffic in the I/O page and the window, with fake file, sound and standard-I/O services that record what they are asked;
3. every kernal entry in `include/kernal.asm`, from random states, with an instruction limit;
4. each example that needs no files, for a number of frames, with keys.

## Risks / Trade-offs

- [Two tests of the same ROM in two languages] → until step 9 only; the gate keeps them in step.
- [Long tests] → optimized crates and parallel test threads; the gate stays under a minute.
