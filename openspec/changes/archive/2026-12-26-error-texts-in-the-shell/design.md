# Design

## Context

The host writes texts in two places: `Refusal` (a program that cannot be found) and `open_stage` (a redirect). The shell has 41 bytes free in its resident part and 213 in the second.

## Decisions

- **The shell's table is the only one.** Rejected: a table in the ROM, as the backlog item first asked. It would partly reverse ADR 0153 and cost about 220 bytes of ROM. Decided by the user.
- **`IOBUF` stays the place for text the host has to give.** Empty means that the number says it all. This needs no new request.
- **`command not found` depends on the word, not on the text.** Until now an empty text meant it. Now an unknown bare name has error 2 and no slash.
- **The code goes to the second part.** A command that cannot load has not overwritten it. A redirect can fail after a program ran, when a later stage starts, so that path fetches the second part first.
- **A failed redirect leaves its path in `IOBUF`**, as only the host knows which of the two failed. The shell appends `: ` and the text.

## Risks / Trade-offs

- [A root with an older `sh` prints a path without a reason] → Shell and host belong to the same version, as ADR 0153 says of the commands.
