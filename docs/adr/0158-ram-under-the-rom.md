# 158. RAM under the ROM, mapped in by two switches

Date: 2026-12-26

## Status

Accepted

## Context

[hardware.md](../hardware.md) has a 64K chip of main memory whose top 12 KB were never selected, because the ROM is there. The [memory review](../review/memory.md) called it the only large gain left. `mcc` is the one program that was short of memory: its build had 146 bytes left, and its limits of 210 functions and 210 globals were what fitted.

## Decision

- **Two switches, for loads and for stores**, as the language card of an Apple II had: `LCRDF`/`LCRDO` `$0808`/`$0809` and `LCWRF`/`LCWRO` `$080A`/`$080B`, with their status at `$0811` and `$0812`. A program turns stores on once and fills the RAM while the kernal, the syscalls and the IRQ handler stay in place. Rejected: one switch, which would take the kernal away for every store. The card's own addresses, `$x80` up, belong to the memory manager here.
- **While loads read the RAM, all of `$D000`–`$FFFF` is RAM**, opcodes and the IRQ vector included. A program turns that off before it calls the ROM or returns. Rejected: a part that always stays ROM; programs run below `$D000` and need none.
- **The memory manager, the file device and the sample channel follow the switches**, as they are on the same bus.
- **The host needs the ROM.** A pause for a key or a request counts only while loads read the ROM; a routine that a file of `/dev` runs gets the ROM for that time; and when a program or GO has ended or was stopped, both switches are off. The RAM keeps its contents.
- **`mcc` keeps all about functions and globals there**: names, parameter types, signatures, types, and offsets, 11,942 of the 12,288 bytes. A name comes back with one command of the memory manager, a byte with a load between the two switches. The type tables stay in main memory, as the parser reads them far more often.

## Consequences

- `mcc` takes 254 functions and 254 globals. That is all its 8-bit counts allow, and now they are the limit, not memory.
- Its code grew by 150 bytes and its variables shrank by 657, so 507 bytes were won. The self-compiled `mcc` has the same 657 more below its overlay window.
- It got a little faster, as the library's `mm_fetch` takes longer than the direct registers: `hello.c` in 4.66 million cycles from 4.70, and its own source in 944 million from 989.
- A program loader cannot put bytes there, and the monitor shows only the ROM.
- In the hardware the two switches are two more bits of the 74HC259 and one more term in the decoder.
