# 155. Operators with any motion, and repeat, in vi

Date: 2026-12-26

## Status

Accepted. Changes ADR 0146.

## Context

[ADR 0146](0146-vi-search-replace-undo.md) left out `.`, `e` `f` `t` `%`, and `d`, `c` and `y` with any motion. Nine routines served `dd`, `cc`, `yy`, `dw`, `cw`, `yw`, `D`, `C` and `y$`, and 669 bytes were free.

## Decision

- **One routine for all operators.** It runs the motion and takes the text between where the cursor was and where it is. A table gives each motion its kind: whether the last character belongs to it, whether it takes whole lines, whether it stops at the line end (`w`), and whether it may stay where it is. The nine routines are gone.
- **A motion that finds nothing or does not move cancels the operator**, so `cfx` does not begin to insert.
- **`.` replays keys.** All keys pass one routine that notes them. When a command has changed the text its keys are kept, and `.` feeds them back without drawing the screen between them. Rejected: a record of what was done, which needs a case for each command.
- **The notes are in `$0500` and `$0600`**, which the shell uses for the directory and the arguments. `vi` has read its argument by then, and the shell fills both again. A change of more than 254 keys cannot be repeated.
- **The `:` line is not repeated**, as in the first vi.
- Left out: `F`, `T`, `;`, `,`, visual mode and named registers.

## Consequences

- `vi` ends at `$1E34`, with 204 bytes free.
- The register can hold line ends within a part of a line, and `p` puts them back. It still keeps 255 bytes, while an operator deletes any length.
- `dw` still stops at the line end, also with a count, where vi goes on.
- A count before `.` replaces only a count before the command, not one before its motion, as in `d3w`.
