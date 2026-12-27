# Design

## Context

Free in the shell (ADR 0152): 396 bytes in the resident part (`$BB00`–`$C7FF`) and 470 in the second part (`$C800`–`$CFFF`), which a program may overwrite with its C stack. What moves, with sizes from the sources and the gaps they fill:

| What | Bytes | Callers |
|---|---|---|
| Error texts, 8 | 136 | `sh`, `tool.asm` (all commands), `vi` |
| `missing operand`, `too many operands` | 34 | `sh`, `cp`, `rm`, `mv`, `mkdir` |
| The shell's own messages, 10 | 196 | `sh` |
| `SYSERRT` code, and 3 bytes a message of tables | 19 + 60 | |
| `SYSCOLS` | at most 110 | `ls`, completion in `sh` |
| `SYSNUM8` | at most 109 | `ls`, `wc` |
| `SYSMATCH` | at most 68 | wildcards in `sh` |

## Goals / Non-Goals

**Goals:**
- One copy of whatever both the shell and programs use.
- No change in behavior or in the zero page that the routines use.

**Non-Goals:**
- Packing the freed gaps into one range, or using them.
- Moving `SYSSLOT` (`$FCD8`), which the request does not name.
- The host's own error texts (`crates/osfs/src/errno.rs`), a backlog item of their own.

## Decisions

**Entries of the resident shell for what programs call.** `SHERRT` at `$BB0F` and `SHCOLS` at `$BB12` follow `SHGETLN` in the table at `$BB00`, as ADR 0151 did for the line editor. `sh` needs both anyway, so an entry costs three bytes. Every caller is a program that the shell starts. Rejected: an include for each program, which would put about 220 bytes of texts into every command and take a third of what `vi` has free. Rejected: the second part, which happens to survive an assembly program but is not promised to one.

**New names rather than `SYSERRT` at a new address.** `SYS` names are ROM. A source that still uses an old name then fails to assemble instead of calling something that moved.

**`SHERRT` holds ten messages:** the eight error texts, `I/O error` for unknown codes among them, and the two that commands use. The table keeps its form (code, low, high). With its code it takes about 220 bytes.

**The shell's own ten messages lose their codes.** They go to the second part, and each place that raises one loads the address of the text. `plerr` splits: an entry that takes A/X as the address, and one that takes a code and calls `SHERRT` first. This saves the tables for them. They are raised only by the parser, wildcards, variables and a command that cannot start, all after `tidy` has fetched the second part and before a program runs. Rejected: resident texts, which do not fit beside `SHERRT` and `SHCOLS`.

**`SYSMATCH` goes to the second part**, next to the wildcards that call it, as a plain label.

**`SYSNUM8` becomes `examples/lib/bin/num8.asm`**, included by `ls` and `wc`. The shell does not print sizes since ADR 0151, so it should not pay for it. Rejected: inside `tool.asm`, where nine commands would carry it unused.

**Expected budget,** to be measured during the work and written into the ADR:

| Part | Free now | Added | Free after |
|---|---|---|---|
| Resident | 396 | about 335 | about 60 |
| Second | 470 | about 290 | about 180 |
| ROM | 27 in gaps of 12 or more | | about 750 |

If the resident part does not fit, code that never runs with a program loaded moves to the second part. No message is shortened.

## Risks / Trade-offs

- [The shell keeps only about 240 bytes, and the backlog estimates 350 for quotes and `&&`] → That item has to make room first. If that is worse than less ROM, leaving `SYSCOLS` where it is gives the shell 113 bytes back; it is the one routine whose move can be dropped without touching the others.
- [The resident part becomes nearly full] → `the_shell_of_bin_fits` fails when it runs into the second.
- [A program outside the repository calls an old address and runs into zeros, which are `BRK`] → `docs/os.md` and the ADR list what replaces each entry.
- [A message raised while the second part is overwritten would print garbage] → Tests raise every message after a program has filled `$C800`–`$CFFF`.
- [A root with its own older `sh` has no entries at `$BB0F` and `$BB12`] → Shell and commands come from the same checkout or app; the ADR says that they belong together.
- [The freed ROM is in pieces, the largest about 144 bytes at `$D870`] → New drivers can be split over gaps, as the kernal's are.

## Migration Plan

The replacements come first and the ROM copies go last, so the tests pass after each group. To undo it, revert the change; nothing is stored on disk.
