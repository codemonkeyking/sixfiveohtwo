# Tasks

## 1. The machine

- [x] 1.1 Test the switches, their status, the kernal with writes on, fetches and the vector from the RAM, the memory manager, the file device and samples; verify that it fails
- [x] 1.2 Add the RAM and the switches, and have the devices follow them; verify that 1.1 passes
- [x] 1.3 Test the end of a program, a pause address in the RAM and `/dev/stdout` with reads on, then reset and guard; verify

## 2. mcc

- [x] 2.1 Add the scenarios with 254 functions and globals and with one more; verify that they fail
- [x] 2.2 Measure the cycles of `mcc hello.c` and the size of `mcc`
- [x] 2.3 Move the tables of functions and globals under the ROM; verify that 2.1 and `make bdd` pass, the self-compile among them, and measure again

## 3. Documentation and integration

- [x] 3.1 Names in `include/kernal.asm`, `include/six.h` and `six.def`; ADR 0158, `docs/memory-map.md`, `docs/hardware.md`, `docs/kernal.md`, `docs/mini-c.md`, `docs/review/memory.md`, the backlog and the slides
- [x] 3.2 Run `make check`
