# 151. Commands of the shell as programs of /bin

Date: 2026-12-25

## Status

Accepted. Changes ADR 0100, ADR 0110 and ADR 0144.

## Context

The shell had about 300 of its 5,376 bytes left ([ADR 0145](0145-shell-comforts.md)), too few for quotes, `&&` or `$?`. Seven of its eleven built-ins used nothing that only the shell has. There was also no way to find text in files, and `cat a > b` is no exact copy, as the port turns each `$0D` into LF.

## Decision

- **`ls`, `cat`, `more`, `rm`, `mv`, `mkdir` and `clear` are programs**, and `cp`, `head`, `wc` and `grep` are new. `cd` stays, because it is 31 bytes and without it a broken `/bin` cannot be looked at. `exit` and `sh` keep the records of running scripts. `mon path` loads a file where any program would be.
- **They are assembly**, a few hundred bytes each. C would need cc65 or minutes of building in the machine.
- **The host assembles them in native mode too**, as it does `sh` and `splash` ([ADR 0129](0129-startup-screen.md)): a source that `run` builds loses its pipe or redirect ([ADR 0100](0100-native-exec-build.md)). The list is `COMMANDS` in `crates/osfs`. The macOS app has them as images. Rejected: the host builds every `/bin/*.asm`, which would end native mode for assembly; committed images, which hide edits to the source.
- **What they share is an include with code**, `examples/lib/bin/tool.asm`: arguments, input from files or standard input, and error messages. The files of `include/` still have names only ([ADR 0049](0049-documented-asm-includes.md)).
- **The shell's line editor is an entry**, `SHGETLN` at `$BB0C`, for typed input as in `cat > file`. It is in the part of the shell that stays while a program runs. Rejected: a second editor in `cat`.
- **`cp` writes `.cp~` and renames it.** Opening the destination would empty it, which destroys the file in `cp a ./a`, and two paths do not show that they are one file.
- **`grep` finds a fixed text.** Without quotes a pattern could hold no space, and the shell would expand its `*`.

## Consequences

- The shell uses 4,146 bytes: 442 are free in the part that stays and 788 in the other.
- A root needs these programs. With `sh.asm` alone, `ls` is `command not found`.
- A command overwrites what the last program left at `$0A00`, so `mon` has to come before it.
- A command costs about 19,000 cycles more than the built-in did, or 0.02 seconds: `ls` of two files went from 8,260 to 27,274, `cat` of 80 bytes from 24,633 to 34,731, and `ls | more` from 16,987 to 47,301.
- In a window the host holds programs to the machine's speed, which it did not do for built-ins. `cat` of 1,000 lines takes 2 seconds there. In return the commands stop with Ctrl+C like any program.
- On a file of 31 KB `grep` takes about 2 seconds, `wc` a little more, and `cp` 0.06.
- `more` takes several files, as its spec said and the built-in did not.
