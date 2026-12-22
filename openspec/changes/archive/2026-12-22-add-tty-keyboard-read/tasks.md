# Tasks

## 1. Keyboard hook in osfs

- [x] 1.1 Test: `/dev/tty` read returns keys from a fake `FS.Key`, waits for the first, and stops when none are ready
- [x] 1.2 Test: read returns 0 bytes with a nil `Key`, at end of input, and ignores redirected stdin
- [x] 1.3 Add `FS.Key` and the `tty` case in `readDev`

## 2. Host wiring

- [x] 2.1 Test in `internal/monitor`: a program reading `/dev/tty` through `SYSREAD` gets typed keys (headless piped input)
- [x] 2.2 Wire `FS.Key` to the keyboard device in the monitor

## 3. Docs and deck

- [x] 3.1 ADR 0112 and `docs/adr/README.md` and AGENTS.md ADR list; note in ADR 0077/0111 consequences
- [x] 3.2 Update `docs/os.md`, the `os`/`syscalls`/`glance`/`next` slides and ADR count; republish the deck
- [x] 3.3 Run `make test`, `make lint`, `make bdd`
