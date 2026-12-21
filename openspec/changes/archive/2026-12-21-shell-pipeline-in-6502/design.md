# Design

## Context

`parseLine` in `internal/monitor/pipeline.go` (about 60 lines) splits `strings.Fields(line)` into stages. `serviceLine` (request 27) stores them in a Go `pipeline` and `startStage` opens redirects with `osfs` (`RedirectIn/Out`, `PipeIn/Out`) and rewrites `LINE` with the stage command. `serviceStageDone` (request 28), sent at every prompt, ends a stage and starts the next. The list lives on the host because a program can overwrite all RAM below `$D000` (ADR 0068). The shell already has `tokenize`, word offsets, and `sys_line`/`sys_stage` stubs (`rom/shell.asm`).

## Goals / Non-Goals

**Goals:**
- Parse `|`, `<`, `>` in `rom/shell.asm` with identical messages and behavior.
- Delete `parseLine`, `stage`, and `pipeline` from Go.

**Non-Goals:**
- Moving the queue (item 7), error texts (item 10), or temp-file pipe storage; `PipeIn/Out`, `RedirectIn/Out`, `StageDone`, `CloseAll` stay in `osfs`.
- `>>`, quoting, or more than the current limits.

## Decisions

1. **Keep the stage list in aux bank 1, via the memory manager.** The shell stashes the parsed list (stage commands, then `<`/`>` paths) to bank 1: the table page at `$FC00` and the command strings at `$FD00`, above the hires font at `$F800`–`$FAFF`; the OS owns `$FC00`–`$FFFF`. It fetches the next stage into `LINE` at each prompt. Bank 1 above `$1700` is no longer held back for sprites: nothing is reserved for unimplemented features, and a later change finds room when it needs it. Alternative: a fixed region in main RAM; rejected, since a program may use any of it. Alternative: keep state on the host with a "store" call; rejected, as it keeps the list in Go.
2. **Split the host calls.** Request 27 becomes "open the redirects at `PATHPTR`/flags for this stage" and request 28 keeps "end stage, close handles". The shell passes the stage's input/output path (or pipe-in/pipe-out flags) in zero page and gets errno plus the existing `path: reason` text in `IOBUF`.
3. **Parse in place.** Rewrite `LINE` once: replace operator words and their paths with NULs, recording stage starts and redirect offsets, so no second buffer is needed. The pipeline limits are the 255-byte line and a stage cap of 16 (`too many commands`) and about 190 bytes of redirect paths, kept in the table page (`redirect paths too long`), so a stage's command words stay contiguous, recorded in the spec if reached.
4. **Same error order as Go.** Check `|` then redirects per word left to right, then the `misplaced redirect` pass after the last stage; the `redirection needs a mounted root` check stays in the host call.

## Risks / Trade-offs

- ROM size: shell.asm is 1379 lines; the parser adds an about 1,000 bytes (checked: the shell still fits below `$F000`). Check the `$DA00`–`$F000` budget first.
- The OS now owns `$FC00`–`$FFFF` of bank 1; it must be named in the memory map and the aux-banks spec so later features avoid it.
- The `rom` image changes, so snapshot-style scenarios may shift; run `make bdd`.
