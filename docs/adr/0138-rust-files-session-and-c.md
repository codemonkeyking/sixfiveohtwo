# 138. Files, the session and C in Rust

Date: 2026-12-24

## Status

Accepted. Extends ADR 0133, ADR 0134 and ADR 0137.

## Context

Step 5 of the port brings the file system, the session and the C compiler's wrapper. In Go they reach each other through function fields: a write to `/dev/stdout` calls the session, which runs COUT on the processor whose store to `FILE_CMD` is not finished yet. And Go's `os.Root` keeps every path inside the mounted directory, which Rust's standard library cannot.

## Decision

- **`Bus::store` gets the whole processor**, as a function of the bus's type and not a method, so a device can run a routine in the middle of a store. This changes ADR 0134; loads and `irq` still get the core. The file port takes its host out for the length of a command. Rejected: running the routine after the instruction, which moves cycles and interrupts.
- **The file system knows no session.** `Fs::read` and `Fs::write` get a `Console` for the screen, a key and a random byte. The session implements it with the processor of the store.
- **`crates/osfs` only makes images.** Go's `Exec` and `Load` can also write a program into memory, which no session has asked for since the shell loads images itself ([ADR 0108](0108-image-loader-in-6502.md)). That path, and the overlay store it needs, is not ported.
- **`cap-std` 4.0.3 confines paths.** It opens each component below a directory handle and refuses links that lead out, as `os.Root` does. Rejected: checking paths before use, which races with changes; `openat2`, which only Linux has.
- **`rustix` 1.1.7 sets the terminal**, without `unsafe` in our code. `cap-std` needs it too.
- **`sha2` 0.11.3 names cache entries**, so that both hosts find the same ones. All three are pinned exactly and under the MIT or the Apache license.
- **The session owns the computer.** What the devices share with it, the root, the output and the keys, is in `Rc<RefCell<…>>`. The caller makes the terminal raw, not the session.
- **`crates/examples` has the tests of the C examples**, built by cc65 and by `mcc` in the machine. They test 6502 code, so they run optimized and without coverage. `make rust` builds cc65 first.
- **`sessiontrace` is the fifth pair of parity programs**: random operations on a root with links and devices, loads of good and bad programs, shell and monitor sessions with random lines and keys, and C compiles. `scripts/shared-cache.sh` checks that each host takes what the other cached.

## Consequences

- `Devices::lost_stores` counts stores that nothing took, for the tests that the firmware makes none. Go hooks `OnStore` for that.
- While the console runs the ROM the root is borrowed. A routine that asked for the root then would panic; the hold bit answers `STD_STAT` without it, and `sessiontrace` runs these devices under redirects.
- `cap-std` brings about ten small packages of its own project.
