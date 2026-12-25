# Proposal

## Why

The ROM has two free gaps, of 15 and 12 bytes, and the resident shell fills its 3,328 bytes, so neither can take another feature. Before the shell and vi grow, and before the ROM images are frozen, the use of all memory has to be measured, and the shell needs room that programs do not pay for.

## What Changes

- Add a review of main memory, zero page, ROM and the three aux banks, `docs/review/memory.md`: what is used, what is free, and suggestions in order of what they gain. Those not built here go to the backlog.
- Give the shell a second part of 2,048 bytes. It runs at `$C800`–`$CFFF`, where C programs have their stack, and waits in text bank `$1700`–`$1EFF` while a program runs.
- Move wildcards, `ls`, `rm`, `mv`, `mkdir` and `more` to the second part, which frees resident room.
- What a program leaves at `$C800`–`$CFFF` no longer survives the return to the prompt.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `os-shell`: the boot also loads the second part, and the shell keeps working after a program has used `$C800`–`$CFFF`.
- `aux-banks`: `$1700`–`$1EFF` of the text bank belongs to the shell.

## Impact

`examples/bin/sh.asm`, tests in `crates/monitor`, `docs/memory-map.md`, `docs/hardware.md`, `docs/os.md`, `docs/backlog.md`, the slides `memmap`, `planes`, `os`, `glance` and `next`, and ADR 0144. No change to the ROM, the host or the programs.
