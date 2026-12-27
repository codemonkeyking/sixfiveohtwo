# Design

## Context

All loads and stores of the processor go through `Bus` in `crates/computer/src/devices.rs`, instruction fetches and the IRQ vector too. The devices that move blocks read `core.memory` directly. `core.memory` holds the ROM from `$D000`.

## Goals / Non-Goals

**Goals:** 12 KB for data of a program, at the cost of a few gates in hardware.

**Non-Goals:** loading a program there, a second bank as the language card had, keeping the kernal usable while reads come from the RAM, a command of the monitor for it.

## Decisions

**Two switches, for reads and for writes.** With only writes on, a program fills the RAM while the kernal, the syscalls and the IRQ handler stay where they are. `mcc` turns writes on once and never off. For a read it turns reads on, copies and turns them off. Rejected: one switch, which would need interrupts off for every store. Rejected: the language card's double read to turn writes on, as loads change no switch here.

**Addresses `$0808`–`$080B`** are the next pairs of the slot that has RAMRD and RAMWRT, so the same 74HC259 holds them. The addresses of the language card (`$x80`–`$x8F`) belong to the memory manager here. The status bytes are at `$0811` and `$0812`, where an Apple IIe has those of its card.

**While reads are on, everything from `$D000` up is RAM,** vectors included. A program that has a timer IRQ has to set I first or have its own vector there. It also has to turn reads off before it returns, as the code it returns to calls the ROM. No common area is kept: programs run below `$D000`, so they need none.

**Block devices follow the switches.** They see the same bus as the processor. A 16-byte name costs `mcc` one command of the memory manager this way instead of 16 loads.

**What the host does needs the ROM.** A pause for a key or a request at an address of the ROM counts only while reads are off, and a routine that a `/dev` file runs gets the ROM back for that time.

**`mcc`:** names (16 bytes), parameter types (9), signature, return type and defined bit of 254 functions, and names, types, offsets and defined bits of 254 globals: 11,684 of 12,288 bytes. The memory in bank 2 that they leave is not reused now. 254 is what an 8-bit count with 255 for "none" allows. Rejected: the type tables, which the parser reads far more often.

## Risks / Trade-offs

- [A program calls the kernal while reads are on and runs into its own data] → documented as the one rule.
- [`mcc` gets slower] → measure `hello.c` before and after; the ADR has the numbers.
