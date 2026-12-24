# Proposal

## Why

`mcc -overlay` lets a program outgrow main memory, but every segment waits in aux banks 2 and 3. That caps a program at six segments, and one that draws in hires can have none, because its pages are those banks. The segments are already in the image file on disk, and can be read from there when they are called.

## What Changes

- A program may have 32 overlay segments. Segments 0–5 stay in the aux banks as now. Segments 6–31 stay in the image file, and are read into the window at `$7800` when a function in them is called.
- `mcc -overlay` fills the banks first and goes on in the file, where today it stops with `program needs more than 6 overlay segments`.
- `mcc -paged` and `cc -paged` put every segment in the file and leave the banks to the program, so that it can draw in hires.
- The file device gets a command 13, seek, which sets the read position of an open file.
- `asm` takes `.overlay 0` to `.overlay 31`.
- A segment that cannot be read ends the program with a message.

Code is swapped only at a call between segments. This is not demand paging, which a 6502 cannot do. Strings, globals and constant tables stay resident, below `$7800`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `file-device`: the seek command.
- `overlay-images`: segments 6–31 of an image are checked but not stored.
- `mini-c`: `-overlay` past six segments, `-paged`, and what a program does when its image cannot be read.
- `cc-driver`: `-paged`.
- `native-assembler`: segment numbers up to 31.
- `os-filesystem`: loading stores only the segments that have a bank slot.

## Impact

- `internal/computer/filedev.go`, `internal/monitor/filedev.go`, `internal/osfs`: seek.
- `rom/shell.asm`: the image loader, in a ROM with about 102 free bytes.
- `examples/lib/mcc/crt.asm` and a new library file beside it; `examples/src/mcc/gen.c`, `examples/bin/mcc.c`; `examples/src/asm/enc.c`, `examples/bin/asm.c`; `examples/bin/cc.c`, `examples/src/cc/stages.c`.
- ADR 0130, `docs/mini-c.md`, `docs/os.md`, `docs/memory-map.md`, `docs/hardware.md`, `include/os.asm` and the status deck. No memory is added, no register moves, and no new dependency.
