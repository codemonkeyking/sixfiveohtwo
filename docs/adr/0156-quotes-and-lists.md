# 156. Quotes and lists in the shell

Date: 2026-12-26

## Status

Accepted. Changes ADR 0106, ADR 0128, ADR 0144, ADR 0145 and ADR 0152.

## Context

A name with a space could not be typed, nor `$` or `*` as text, and a script could not decide anything after a failure. Five places read a line: variables, wildcards, redirects, words, and the programs, which get text at `ARGPTR`. The shell had 174 bytes free.

## Decision

- **One pass takes the quotes away and puts codes from 1 to 11 for the characters that they protect.** The parsers look for the plain characters, so they pass over the codes, which turn back where text leaves the shell. Rejected: bit 7 as a mark, because names in UTF-8 have it.
- **`'...'` protects everything and `"..."` everything but `$`.** A value that replaces a `$` in `"..."` is protected too. `"$@"` keeps the arguments apart, `"$*"` does not.
- **At `ARGPTR` a space inside an argument is byte 1, `ARGSP`.** The programs that split words change it back: `tool.asm`, `echo`, `vi`, `play`, and the start of C programs from both compilers. Rejected: words that end in NUL, which breaks every program.
- **`&&`, `||` and `;` are words of their own, as `|` is.** The line is split at them before anything is expanded, one command at a time. `&&` and `||` have the same rank and go from left to right.
- **The rest of a line waits in bank 1**, in pages from `$E500` for the prompt, each script and the queue. A queued line that fails drops the queue only when nothing of the line is left.
- **What the shell queues to build a program is encoded again**, so it is not expanded twice. `run` and `cc` put quotes around what needs them.
- **Completion is a third part of the shell.** It waits at `$DF00` of bank 1 and comes to `$B800` while Tab works, and what a program left there goes to `$E200` and back. The image of the shell starts there now, with a jump to `$BB00`.
- Left out: backslash, `if`, groups, `$(...)`, and operators without spaces around them.

## Consequences

- `echo it's` is an error, `missing '`.
- An assembly program that splits `ARGPTR` itself sees byte 1 in a quoted argument until it is changed.
- Wildcards find names with a space, so `rm *` removes those too.
- A value stays one word also without quotes, where sh splits it: `F='a b'` and then `cat $F` reads one file.
- An empty pair of quotes is no argument, where sh passes an empty one.
- A mistake in a command shows only when its turn comes, after those before it have run.
- The shell has 39 bytes free in the part that stays, 13 in the second and 229 in the third. More syntax has to make room first.
- A program that writes `$DF00`–`$EAFF` of bank 1 breaks completion or a list. None in `examples/` does.
