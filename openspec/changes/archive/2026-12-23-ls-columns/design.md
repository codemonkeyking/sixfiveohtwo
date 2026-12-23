# Design

## Context

`b_ls` in `examples/bin/sh.asm` prints each entry as `SYSRDIR` returns it, so it never knows the widest name or the count. The host sorts the entries when it opens the directory.

Measured on this branch: the shell ends at `$C7D2` of `$C7FF`, which leaves 45 bytes. ROM has 867 free bytes in pieces; the largest are `$D870`–`$D8FF` (144) and `$FC1A`–`$FCA7` (142). CHROUT moves to the next row as soon as column 79 is written, so a full row followed by a return would leave a blank row.

## Goals / Non-Goals

**Goals:** columns with no change to main memory, to scripts, or to roots without extra files in `/bin`.

**Non-Goals:** options such as `-1` or `-C`, a pause for long listings, wildcards, and a general directory buffer.

## Decisions

**Keep the names in bank 1 at `$7800`–`$B7FF`.** One pass over the directory stashes each name, with its `/` and a NUL, through the memory manager and tracks the count and the widest name. Nothing of the OS lives there. `swarm` and `xmas` use it while they run and set it up at their start. Rejected: main memory, which would destroy the last program; reading the directory once for each row, which needs no buffer but grows with the square of the directory.

**Slots of 64 bytes, at most 255 of them.** The address is the index times 64, a few shifts, and count and index stay in one byte. Two columns of width `w` need `2w + 2` of 79 characters, so a name over 38 characters always means one column and never needs a slot.

**Fall back by starting again.** On a name over 38 characters or a 256th entry, `ls` opens the directory again and runs today's loop. Nothing has been printed by then. The prompt closes both handles, as it closes all. Rejected: cutting names short, which hides what a command would need typed.

**79 characters, not 80,** so that the return after a full row never leaves a blank one. Columns = 81 / (w + 2), rows = count / columns rounded up, both by repeated subtraction. The gap is printed as spaces until `CURCOL` reaches the next column, and only if a name follows.

**The screen test is `STDSTAT` bit 7,** as `clear` and `more` use it. With `-headless` the shell's screen is copied to the host's stdout, so columns appear there too.

**Layout in ROM, collecting in the shell.** The routine that works out rows and prints them from the slots and the one that points the memory manager at a slot, which both sides use, take 150 bytes. They are at `$FC20` and `$FCD8` in `rom/kernal.asm`, in the gaps around WAIT, with names in `include/os.asm`. It takes count and width in shell scratch zero page. Collecting is about 90 bytes in `sh.asm`. Rejected: `ls` as a `/bin` program, which would load over the program at `$0A00`, wait for a native build the first time, and be missing from roots that hold only a shell.

**Make room in the shell first.** Built-ins end with `JMP prompt` 20 times; entering them with a return address on the stack turns each into `RTS`, and the repeated "report a failure, then prompt" endings can share one tail. That frees about 50 bytes with no change in behavior. If this and the 45 free bytes do not hold the collecting code, move `num8` and its tables (92 bytes) to `$D870`–`$D8FF` as well.

**ADR 0127** records the scratch area, the ROM routine and the limits.

## Risks / Trade-offs

- [The shell has 7 bytes left] → `num8`, 92 bytes, can move to ROM when the next built-in needs room.
- [Wildcards, next in the backlog, need shell room too] → The task reports the bytes left. They can reuse the slots in bank 1.
- [Less free ROM] → 150 bytes; `num8` did not have to move. `TestFreeROMDoesNotShrink` pins the new number with its reason.
- [A program that expects its data in bank 1 `$7800`–`$B7FF` to outlive it loses it to `ls`] → No program in the repository does; the memory map says so.
