# 101. The shell parses pipelines and redirects in 6502 code

Date: 2026-12-21

## Status

Accepted

## Context

ADR 0068 had the host parse each typed line (request 27) and keep the stage list in Go, because a program in an early stage can overwrite all of main RAM, including the shell's line buffer. Splitting a line at `|`, `<` and `>` is work 6502 code can do. This is PR 3 of the plan in `openspec/changes/inventory-go-host-services`. ADRs 0067 and 0073 set bank 1 above `$1700` aside for sprites; nothing implements sprites.

## Decision

- **`sys_line` in `rom/shell.asm` parses the line.** A line with no bare `|`, `<` or `>` word is left alone. Otherwise the shell rewrites `LINE` in place into one NUL-terminated command string per stage, keeps the `<` and `>` paths in a table page, and prints the same messages as before. A line may hold up to 16 stages and about 190 bytes of redirect paths (`too many commands`, `redirect paths too long`).
- **The stage list lives in aux bank 1.** The table page is stashed at `$FC00` and the command strings at `$FD00` through the memory manager (ADR 0067). The OS owns `$FC00`–`$FFFF` of bank 1; the rest of bank 1 above `$1700` is no longer held back for sprites, and a later feature finds its own room. The shell fetches the table and the stage's command back at every prompt.
- **The host calls shrink.** Request 27 opens one stage's redirect and pipe ends from flags in `OMODE` (1 pipe in, 2 pipe out, 4 `<` file at `PATHPTR`, 8 `>` file at `COUNT`) and reports `path: reason` on failure. Request 28 ends a stage: with `OMODE` nonzero it closes that stage's files, otherwise it hands back a queued line. `parseLine` and the Go `pipeline` are removed; `osfs` keeps the pipe and redirect files.
- **Close-all and a failed exec end the pipeline** by zeroing the active byte at bank 1 `$FC00`, so Ctrl+C and `nope | more` behave as before.

## Consequences

- The shell ROM grew by about 1,000 bytes (it now ends at `$E735`) and uses zero page `$50`–`$5A` and page `$0300` as scratch.
- The operator sees no change; the `os-shell` scenarios hold.
- Sprites, the queue (backlog item 7) and later OS state can reuse bank 1 `$FE00`–`$FFFF`.
