# 185. Blocks in the shell: if and for

Date: 2026-12-27

## Status

Accepted. Changes ADR 0145, ADR 0152 and ADR 0156.

## Context

A script could only list commands, and join them with `&&` and `||`. [ADR 0156](0156-quotes-and-lists.md) left out `if`, because the shell was full: 39 bytes were free in the part that stays and 13 in the second.

## Decision

- **`if`, `elif`, `else`, `fi`, `for`, `do` and `done`**, with the exit status of a command as the condition. They are words at the start of a command, after `segment` has taken it from the line and before anything is expanded. So they need no parser: `then ls` is the word and a command, on one line or on several.
- **A table says what each word does** in each of eight states of the innermost block: change the state, begin a block, end it, or be misplaced. Commands in a branch that is not taken are read for their words and dropped, unexpanded.
- **A loop goes back by position.** `for` expands its words once and keeps them with the rest of its line and the script's place in its file. `done` sets the variable and puts both back. So a loop on one line works at the prompt too, and one on several lines only in a script, as the shell does not keep typed lines.
- **A fourth part of the shell** has all this, and the code for quotes. It waits at `$DE00` of bank 1 and comes to `$B400`–`$B7FF` for each command, as the third part does for Tab. What a program left there waits in the slots of `SYSSLOT`, which now has room for 240 names in completion instead of 255. The image of the shell starts at `$B400`.
- **Its list of blocks stays in the part itself**, which writes its first page back after each command. The number of open blocks is beside the number of scripts, at `$F503`. A block belongs to the script that began it, so a `fi` of another script does not end it, and `exit` drops it.
- **The words of a loop have 252 bytes** at `$F504`, `$FE04` and `$FF04` of bank 1. That is all that was free, and so three loops can be in each other.
- **An error ends all scripts**, as a line that is too long does. Going on would run the wrong commands.
- Left out: `while`, `case`, `!`, functions, `break`, a redirect for a whole block, and blocks as a part of `&&` or `||`.

## Consequences

- The shell has 1 byte free in the part that stays, 35 in the second, 232 in the third and 36 in the fourth. `while` needs the third.
- `if`, `then`, `for` and the others can no longer be the names of commands. `./if` can.
- A program of one line that is queued has no blocks, so `run` and `tdd` write a script when they need one.
- A program that writes `$DE00`–`$DEFF` of bank 1 breaks the shell until the machine starts again. The fonts of `<text.h>` end at `$DDFF`.
- `xmas` did write there. Its pictures of Santa's team went up to `$EAFF`, over completion and the rest of a line, although ADR 0156 says that no example does. The hem of its curtain is in main memory now, so that they end at `$D6FF`, and the tests of the shows check `$DE00`–`$F7FF` when a program ends.
