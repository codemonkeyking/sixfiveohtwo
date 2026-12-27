# Design

## Context

`vi` has 669 bytes free below its row buffers at `$1F00`. `dd`, `cc`, `yy`, `dw`, `cw`, `yw`, `D`, `C` and `y$` are nine routines of about 450 bytes together.

## Decisions

- **One routine for all operators.** It remembers where the cursor is, runs the motion, and treats what lies between as the range. A table gives each motion its kind: exclusive, inclusive, whole lines, or word, which stops at the line end. The nine routines go, which pays for the rest.
- **The second key is read inside the command**, as the `:` line is, not by a state between keys.
- **`.` replays keys.** Every key passes one routine that notes it. When a command has changed the text, its keys are kept, and `.` feeds them back. This covers every command, present and later. Rejected: a record of what was done, which needs a case for each command.
- **Notes are in `$0500` and `$0600`,** the shell's buffers for the directory and the arguments, which `vi` has read by then and which the shell fills again. At most 254 keys; a longer change cannot be repeated and says so.
- **A motion that fails cancels the operator**, so `cfx` without an `x` does not begin to insert.
- **`:s` is not repeated by `.`**, as in vi.

## Risks / Trade-offs

- [Rewriting working commands] → Their tests stay as they are, but for `dG`, which used to do nothing.
