# 189. A build has a queue of its own

Date: 2026-12-27

## Status

Accepted. Changes ADR 0165.

## Context

The shell queued `run -l path` and the typed command, and `run` put the stages of the build between them ([ADR 0165](0165-build-then-run-the-line-again.md)). A queued line is one queue further out: of `a.c ; b` the shell ran `b` before the lines of the build, and other queued lines came before them too. Each stage also set `$?`, so the command saw the status of its build.

## Decision

- **While a build runs, the queue is another one.** The shell keeps head and count of the queue, and what `qrest` says about the rest of the line, and lets an empty queue begin behind the lines that wait. `SYSQUEUE` and the programs notice nothing. When the queue of the build is empty, or the build fails, the old one comes back.
- **The shell runs `run -l path` at once**, not through the queue, and `run` only queues the stages.
- **The command waits in bank 1 at `$FB00`**, where it is anyway, and not in the queue. So it may have 254 characters, and lines of a build do not write there.
- **The status from before the command is kept** when its turn comes, and is `$?` again when it runs after the build.
- **The start of a build is in the third part of the shell**, beside completion, which had room. `prompt` fetches the second part first, so that taking lines from the queue can be there.

Rejected: letting `run` sort the queue, as it cannot see the rest of a line that the shell keeps, and a failed build would still drop all of it.

## Consequences

- A build that fails in a queued line is like any command that fails: `;` and `||` go on. Before, it dropped the queue.
- 13 lines can wait for a build, as it needs three. With more the shell says `too many commands`.
- The shell has 10 bytes free in the part that stays, 22 in the second, 113 in the third and 36 in the fourth.
- `tdd` still writes a script, though it could queue its lines now.
