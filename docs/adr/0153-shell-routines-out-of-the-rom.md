# 153. Routines and texts of the shell leave the ROM

Date: 2026-12-26

## Status

Accepted. Changes ADR 0127, ADR 0128, ADR 0148 and ADR 0151.

## Context

The ROM had 102 free bytes, in pieces of at most 15, while 727 held routines and texts that only `/bin/sh` and the programs of `/bin` use. They went there because the shell was full ([ADR 0127](0127-ls-in-columns.md), [ADR 0128](0128-shell-wildcards.md)). Since [ADR 0151](0151-commands-in-bin.md) and [ADR 0152](0152-special-parameters-of-the-shell.md) it had 866 bytes free. Error texts, drivers of new ports and prebuilt ROM images need the ROM.

## Decision

| Gone from the ROM | Instead |
| --- | --- |
| `SYSERRT` `$D870` | `SHERRT` `$BB0F`, with the same registers |
| `SYSCOLS` `$FC20` | `SHCOLS` `$BB12`, with the same arguments |
| `SYSNUM8` `$EF33` | `print8` in `examples/lib/bin/num8.asm`, an include with code for `ls` and `wc` |
| `SYSMATCH` `$EA1C` | nothing; the matcher is a part of the shell's wildcards |

- **What both the shell and programs use is an entry of the resident shell**, as `SHGETLN` is. The shell needs the error texts and the columns anyway, so an entry costs three bytes. Rejected: an include in each program, which would put the texts into every command and take a third of what `vi` has free.
- **They have new names**, so that a source with an old one does not assemble, instead of calling an address that is empty now.
- **`SHERRT` has the errors of calls and the two messages that commands use**, `EMMISS` and `EMMANY`. The ten that only the shell prints have no code any more. They are in the second part ([ADR 0144](0144-second-part-of-the-shell.md)), as they are printed only while no program runs.
- **`SYSSLOT` stays** at `$FCD8`.

## Consequences

- 829 bytes of ROM are free. The largest pieces are at `$FC1A` (142 bytes), `$D870` (144) and `$EF33` (109).
- The shell uses 5,122 bytes: 41 are free in the part that stays and 213 in the other. Quotes and `&&` need more, so they have to make room first.
- `ls`, `wc`, `vi` and the other commands belong to the shell of the same version. A root with an older `sh` has nothing at the two entries.
- A program outside this repository that calls one of the four addresses has to be changed.
