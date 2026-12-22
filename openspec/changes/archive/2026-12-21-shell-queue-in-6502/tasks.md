## 1. Shell queue in 6502

- [x] 1.1 Pick the bank 1 addresses (slots, head, count) in free space; record them in `docs/memory-map.md`
- [x] 1.2 Implement `SYSQUEUE` in `rom/shell.asm` (append, `EFBIG` on full or length over 79) and keep its `$D933` entry
- [x] 1.3 In the shell's stage-end path read and clear `EXITST`, then reset the queue or pop the oldest line into `LINE`/`COUNT` with `DFLAG` set, only when `OMODE` is 0
- [x] 1.4 Clear the queue at shell cold start

## 2. Host cleanup

- [x] 2.1 Remove `h.queue`, `serviceQueue`, `nextQueued`, `ReqQueue` and the `osExit` handling from `internal/monitor`; update `serviceStageDone`
- [x] 2.2 Update `include/os.asm` comments and `internal/monitor` tests (`queue_internal_test.go`, `pipeline_test.go`); add tests for full queue, long line, nonzero exit drop, and order
- [x] 2.3 Check `features/` queue scenarios still pass; add a Godog scenario for the 17th line if none exists

## 3. Docs and deck

- [x] 3.1 Write ADR `0106` (queue in 6502, supersedes the queue part of 0095), set 0095's note, update `docs/adr/README.md` and the AGENTS.md record list
- [x] 3.2 Update `docs/hardware.md` and the deck slides `memmap`, `planes`, `os`, `syscalls`, `hwmap`, `hwbank`, `next`, `glance` (ADR count); republish the deck artifact with only the changed files

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, `make bdd`; try `make` and `cc` from `make run`
