# Proposal

## Why

The ROM has no gap larger than 15 bytes, while about 730 of its bytes hold routines and texts that only `/bin/sh` and the programs of `/bin` use. They moved there because the shell was full; since ADR 0151 and ADR 0152 it has 866 bytes free. The error texts, the joystick and serial ports, and the frozen ROM images in the backlog all wait for this room.

## What Changes

- **BREAKING**: `SYSERRT` (`$D870`), `SYSCOLS` (`$FC20`), `SYSNUM8` (`$EF33`) and `SYSMATCH` (`$EA1C`) leave the ROM and `include/os.asm`. What replaces each:

  | Gone | Instead |
  |---|---|
  | `SYSERRT` | `SHERRT` `$BB0F`, an entry of the resident shell, with the same registers |
  | `SYSCOLS` | `SHCOLS` `$BB12`, the same, with the same arguments |
  | `SYSNUM8` | an include with code, `examples/lib/bin/num8.asm`, used by `ls` and `wc` |
  | `SYSMATCH` | nothing; it becomes private to the shell, its only caller |

- The message codes that only the shell uses leave `include/os.asm`. `EMMISS` and `EMMANY` stay, as `cp`, `rm`, `mv` and `mkdir` use them.
- `SYSSLOT` and all other entries keep their addresses.
- What users see does not change: messages, columns, sizes and wildcards stay as they are.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `firmware-rom`: the ROM no longer holds routines and texts of the shell, and the rule that published entries keep their address excepts these four.
- `os-shell`: the resident shell gives programs error texts and columns through fixed entries.

## Impact

- `rom/shell.asm`, `rom/kernal.asm`, `include/os.asm`, `examples/bin/{sh,ls,wc,vi}.asm`, `examples/lib/bin/`
- `crates/rom/tests/rom.rs`, `crates/monitor/tests/tools.rs`
- A new ADR 0153, `docs/os.md`, `docs/memory-map.md`, `docs/hardware.md`, `docs/review/memory.md`, and the slides `syscalls`, `memmap`, `hwmap`, `glance` and `next`
- A program outside the repository that calls one of the four has to be changed and assembled again. No C program or library calls them.
