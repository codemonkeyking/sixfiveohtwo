# Tasks

## 1. Host calls

- [x] 1.1 Replace request 27 in `internal/monitor/pipeline.go` and `osreq.go` with a per-stage "open redirects" call; keep request 28 and the `osfs` functions.
- [x] 1.2 Remove `parseLine`, `stage`, `pipeline` and `h.pipe`; keep `errString`.
- [x] 1.3 Update `include/os.asm` and its comments for the changed requests.

## 2. Shell parser

- [x] 2.1 Add the bank 1 stage-list constants (`$FC00`–`$FFFF`) and an ADR that supersedes the parsing part of 0068 and drops the sprite reservation from 0067 and 0073; add its README row.
- [x] 2.2 Parse stages and `<`/`>` in `rom/shell.asm`, with the four error messages.
- [x] 2.3 Stash the list to bank 1; fetch and start each stage at the prompt.

## 3. Tests and docs

- [x] 3.1 Add the `os-shell` scenarios, including the thrashing first-stage program; keep every existing redirect and pipe scenario.
- [x] 3.2 Adjust Go tests for the removed parser and keep coverage at 90%.
- [x] 3.3 Drop the "sprites (future)" reservation from `docs/memory-map.md` and the `mmwhy` slide, and show the OS stage-list area; update the `os` and `syscalls` slides and `glance` numbers, then republish the deck.
- [x] 3.4 Run `make test`, `make lint`, `make bdd`.
