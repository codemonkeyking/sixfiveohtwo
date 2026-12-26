# 152. The special parameters of the shell

Date: 2026-12-25

## Status

Accepted. Changes ADR 0106 and ADR 0145.

## Context

A program leaves an exit status in `EXITST`, but the shell only used it to drop queued lines and cleared it. A script could not take arguments. [ADR 0145](0145-shell-comforts.md) left out `$1` and `$?` for want of room, which [ADR 0151](0151-commands-in-bin.md) made. A later `&&` needs a status that is kept.

## Decision

- **`$?`, `$0` to `$9`, `$#`, `$*`, `$@`, `$_` and `$!` are replaced where `$NAME` is**, before wildcards and operators, and mean what they mean in `sh`. `$!` is empty, as there are no background jobs. `$$` stays as typed, as there are no processes. `$*` and `$@` are the same until there are quotes.
- **The kept status is a byte in the part of the shell that stays**, as programs may use any zero page. It gets its 0 when a command starts and another value when `EXITST` is not 0 at its end, so an empty line needs no case of its own. `exit` in a script leaves it.
- **The statuses are those of `sh`:** 127 not found, 126 cannot be loaded, 130 after Ctrl+C, 132 after an unknown opcode, 1 for other errors of the shell. For the last two the host stores the status, beside the text it already leaves for the shell.
- **A stopped program ends the queue.** Before, the rest of the queue ran after the next command that was typed.
- **Words wait in bank 1, a page each:** the last word of the previous command at `$EB00`, and the name and arguments of each of the four scripts from `$EC00`. A page holds any line, so arguments have no limit of their own. Rejected: the script's record, whose 128 bytes hold its path, and the 253 bytes from `$F503`, which would leave 63 for each script.
- **`$_` is taken after expansion and without redirects, and queued lines do not set it.** Otherwise a program that is built first would leave a word of the build.

## Consequences

- The shell uses 4,510 bytes: 396 are free in the part that stays and 470 in the other.
- `$1`, `$?` and the others can no longer be typed as text, until there are quotes.
- A stage that cannot start ends the pipeline, so `nosuch | cat` has status 127, where `sh` has 0.
- There is one `$_`. After `sh go a` it is the last word that the script used, where `sh` has `a`.
- A line that builds its program is expanded twice (ADR 0145), so `$1` in a value is replaced then.
- A program that writes `$EB00`–`$EFFF` of bank 1 changes arguments. None in `examples/` does.
