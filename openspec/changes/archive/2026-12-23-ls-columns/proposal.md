# Proposal

## Why

`ls` prints one name a line, so `examples/bin` with its 21 names nearly fills the 24-row screen and leaves most of its 80 columns empty.

## What Changes

- `ls` of a directory prints its names on the screen in as many equal columns as fit, in name order down each column.
- `ls -l`, `ls` of a file, and `ls` into a file or a pipe print what they print today.
- A directory with a name too long for two columns, or with more than 255 entries, is listed one name a line as today.
- `ls` stays a built-in, so it works in any root and leaves the program in main memory alone.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `os-shell`: `ls` lists a directory in columns when its output goes to the screen.

## Impact

- `examples/bin/sh.asm` (45 of its 3,328 bytes are free today), a new ROM routine in `rom/kernal.asm`, and its name in `include/os.asm`.
- Memory map: `ls` uses bank 1 `$7800`–`$B7FF` as scratch, so `docs/memory-map.md`, `docs/hardware.md` and the memory slides change.
- `rom/free_test.go`: the free ROM falls from 867 bytes by 150.
- Tests in `internal/monitor` and `features/os-shell.feature` that expect one name a line on the screen.
- ADR 0127, `docs/os.md`, `README.md` and the status deck. No new dependency, syscall or host code.
