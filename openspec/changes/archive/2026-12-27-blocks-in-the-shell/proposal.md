# Proposal

## Why

A script can only list commands and join them with `&&` and `||`. It cannot choose between several commands or repeat some for each file.

## What Changes

- `if`, `elif`, `else` and `fi`, with the exit status of a command as the condition, and `for name in words`, in scripts and on one line at the prompt.
- The shell gets a fourth part in bank 1, as it has no room.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `os-shell`: blocks.

## Impact

- `examples/bin/sh.asm`, `docs/os.md`, `docs/memory-map.md`, `docs/hardware.md`, ADR 0185. Bank 1 `$DE00`–`$DEFF`, `$F503`–`$F5FF` and `$FE00`–`$FFFF` belong to the shell now. `if`, `for` and the others are no longer names of commands.
