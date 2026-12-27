# Tasks

## 1. The device

- [x] 1.1 In `crates/computer/tests/pad.rs`, test the held and hit bits, the place and its capture, the refusal to write, and the reset; verify that it fails without the device
- [x] 1.2 Add `crates/computer/src/pad.rs` and connect it to the I/O page; verify that 1.1 passes

## 2. The window

- [x] 2.1 Test in `crates/window` that arrows and space press and release the pad, that repeats are no new hits, that `JOYONLY` keeps them from the keys, that the picture's rectangle gives the place, and that the lost focus releases; verify that it fails
- [x] 2.2 Take releases, pointer, buttons and focus in the window, and give it the machine's pad in `crates/six`; verify that 2.1 passes
- [x] 2.3 Test in `crates/monitor` that the end of a program resets the port, then reset it with the timer

## 3. Programs

- [x] 3.1 Name the registers in `include/kernal.asm`, `include/six.h` and `examples/lib/mcc/six.def`; verify that `bindings.rs` passes
- [x] 3.2 Test that the ship of `swarm` moves while left is held and stops after, then change `swarm.c`; verify that its other tests pass, the frame time among them
- [x] 3.3 Test that `paint.asm` draws a line along the pointer and ends at a key, then write it

## 4. Documentation and integration

- [x] 4.1 ADR 0157 and its index entries, `docs/memory-map.md`, `docs/hardware.md`, `docs/kernal.md`, `docs/c.md`, `docs/os.md`, the README, the backlog and the slides; verify that the links open
- [x] 4.2 Run `make check`
