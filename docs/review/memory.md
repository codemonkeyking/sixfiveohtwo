# Memory review

Date: 2026-12-25. A review of how the 64 KiB of main memory, the ROM in it, and the three aux banks are used, with suggestions in order of what they gain. The map itself is in [memory-map.md](../memory-map.md).

Sizes of images are from loading each program with `mon /bin/name.c` in `six -headless -root examples` and finding its last byte that is not zero; cc65 built the C programs. Free ROM is what a dump of `D000.FFFF` shows as runs of 12 or more zero bytes.

## Main memory

| Range | Bytes | Use | Free |
| --- | --- | --- | --- |
| `$0000`–`$00FF` | 256 | Zero page | Nothing in `rom/`, `include/` or the shell names `$61`–`$63`, `$67`–`$6A`, `$6C`–`$6F`, `$71`–`$76`, `$78`–`$7F`, `$81`–`$85`, `$87`–`$8F`: 39 bytes for programs, of which vi uses most. `$C0`–`$FF` is cc65's |
| `$0200`–`$07FF` | 1,536 | Line, tables and buffers of the OS | None while the shell reads a line |
| `$0A00`–`$BAFF` | 45,312 | Programs | See below |
| `$BB00`–`$C7FF` | 3,328 | Resident shell | 1,088 after this review, 0 before; 232 after [ADR 0145](../adr/0145-shell-comforts.md); 41 after ADR 0153; 39 after ADR 0156; 1 after [ADR 0185](../adr/0185-blocks-in-the-shell.md) |
| `$C800`–`$CFFF` | 2,048 | C stack, and the second part of the shell | 925 of the shell's part; 82 after ADR 0145; 213 after [ADR 0153](../adr/0153-shell-routines-out-of-the-rom.md); 99 after [ADR 0154](../adr/0154-errors-by-number.md); 13 after [ADR 0156](../adr/0156-quotes-and-lists.md); 35 after ADR 0185 |
| `$D000`–`$FFFF` | 12,288 | ROM | 27, in gaps of 15 (`$F7F1`) and 12 (`$FD00`); 829 in all after ADR 0153 |
| `$D000`–`$FFFF` | 12,288 | RAM under the ROM ([ADR 0158](../adr/0158-ram-under-the-rom.md)) | All, for a program; `mcc` uses 11,942 |

| Program | Image | Last byte |
| --- | --- | --- |
| `mcc` | 41,916 | `$ADBB`, and its variables reach almost to `$BB00` |
| `cpp` | 25,449 | `$6D68` |
| `asm` | 19,704 | `$56F7` |
| `xmas` | 12,712 | `$3BA7` |
| `make` | 9,289 | `$2E48` |
| `cc` | 7,117 | `$25CC` |
| `swarm` | 6,451 | `$2332` |
| `carols` | 5,047 | `$1DB6` |
| `vi` | 3,776 | `$18BF`, with its row buffers at `$1F00` |
| `snake`, `clock` | 2,760, 2,615 | below `$1500` |

Only `mcc` is short of memory. The ROM was full until ADR 0153.

## Aux banks

| Bank | Free | Bytes |
| --- | --- | --- |
| 1 | `$0000`–`$03FF` | 1,024, now the shell's history |
| 1 | `$1700`–`$1FFF` | 2,304, now the shell's second part and variables |
| 1 | `$B800`–`$EFFF` | 14,336; the shell now has all from `$DE00` for its parts, lines and arguments ([ADR 0185](../adr/0185-blocks-in-the-shell.md)), and `xmas` keeps pictures up to `$D6FF` |
| 1 | `$F502`–`$F7FF`, `$FB00`–`$FBFF` | 766 and 256; the shell now has `$F600`–`$F7FF` for scripts |
| 2, 3 | `$FA00`–`$FFFF` of each | 1,536 each, behind the hires pages |

`$7800`–`$B7FF` of bank 1 is scratch, used by `ls` while it runs.

## Suggestions

1. **RAM under the ROM: 12 KB.** [hardware.md](../hardware.md) has a 64K chip whose top 12 KB are never selected. A soft switch that maps them in, as the language card of an Apple II did, would give a program 12,288 bytes. The kernal, the syscalls and the IRQ vector are gone while it is on, so it is for data, or needs a common area. It is the only large gain, and changes the memory map and the hardware design. Built ([ADR 0158](../adr/0158-ram-under-the-rom.md)); `mcc` has its tables of functions and globals there.
2. **A second part for the shell: 2 KB.** Built with this review ([ADR 0144](../adr/0144-second-part-of-the-shell.md)).
3. **Shell routines and texts out of the ROM: about 700 bytes.** `SYSERRT` and its texts, `SYSCOLS`, `SYSNUM8` and `SYSMATCH` are in the ROM only because the shell was full. Moving them back makes room there for the error texts and the drivers of new ports, which the backlog plans and the 27 free bytes cannot hold. They are listed as syscalls, so a program that calls them would have to change; in `examples/` the shell does, and since [ADR 0148](../adr/0148-refreshed-examples.md) `vi` calls `SYSERRT`. Do it before the ROM images are frozen. Built ([ADR 0153](../adr/0153-shell-routines-out-of-the-rom.md)).
4. **Tables of `mcc` in `$B800`–`$EAFF` of bank 1.** `mcc` already keeps names and strings in bank 2. 12 KB more is there when it next runs out of main memory. Not before: each access from a bank costs code. *Nothing to do now.*
5. **The free ends of banks 2 and 3: 3 KB.** Too scattered for programs, but good for a buffer that has to outlive one, as a clipboard of `vi`. *Nothing to do now.*

What does not pay: a smaller C stack, as the shell uses the same 2 KB between programs, and packing the zero page, as no program is short of it.
