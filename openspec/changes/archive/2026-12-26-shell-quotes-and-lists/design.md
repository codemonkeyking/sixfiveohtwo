# Design

## Context

Five parsers read the line: variables, wildcards, redirects, words, and the programs themselves. The shell has 174 bytes free. Programs get their arguments as text at `ARGPTR`.

## Decisions

- **One pass takes the quotes away and turns each protected special character into a code from 1 to 11.** The parsers compare with the plain characters, so they need no change. The codes turn back where text leaves the shell. A `$` in `"..."` has code 12, which makes variables encode the value. Rejected: bit 7 as a mark, because names in UTF-8 use it.
- **`ARGPTR` keeps code 1 for a space inside a word**, named `ARGSP`; the other codes are gone there. The programs that split words change it back. Rejected: words that end in NUL, which breaks every program.
- **Lists are split before anything is expanded**, one command at a time, as `cd d ; ls *` needs. The rest waits in bank 1, a page for the prompt, for each script and for the queue.
- **`&&` and `||` have the same rank and go from left to right**, as in sh.
- **The queue is dropped by a failure only when the queued line has no rest**, so a queued `a || b` works.
- **`run` and `cc` quote** the names that they queue, and the shell encodes the arguments of a line that is built first.
- **Completion moves to `$B800`, for the time of the key.** It waits in bank 1, and what a program left there is put aside and back. Rejected: the place of the second part, whose routines it calls.

## Risks / Trade-offs

- [`echo it's` is an error now] → The message is `missing '`.
- [A mistake in a later command shows only when its turn comes] → Documented.
