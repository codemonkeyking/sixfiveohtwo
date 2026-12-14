# Tasks

## 1. Host: port, redirect files, remove

- [x] 1.1 `internal/computer`: add the `StdIO` interface and setter; serve `$D0A0` (status read, hold store), `$D0A1` (put) and `$D0A2` (get) from `load`/`store` in `bank.go`. With no `StdIO`, `$D0A0` reads `$00` and puts are dropped. Add tests for both cases with a fake `StdIO`.
- [x] 1.2 `internal/osfs`: add `Remove` (`EISDIR` for a directory, `ENOENT`, `EACCES`), and input/output redirect files with `bufio` (CR→LF out, LF→CR in, `$04` at end of file) outside the four handles. `CloseAll` flushes and closes them and clears hold. Add tests.
- [x] 1.3 `internal/osfs`: pipe files through `os.CreateTemp` outside the root, written as the output of one stage and read as the input of the next; deleted by "stage done" once read and by `CloseAll`. Add tests, including that no pipe file is left in the system temp directory or the root.
- [x] 1.4 `internal/monitor`: requests 26 (remove), 27 (parse a line into stages, check it, open the first stage, write its command into `LINE`) and 28 (stage done: close the stage, set up the next or return `COUNT` 0); drop the pipeline on `SYSEXEC` errors and close-all; wire osfs to the computer's `StdIO` when a root is mounted. Add tests.

## 2. Firmware

- [x] 2.1 Measure free bytes in the kernal ROM. Add `BIT $D0A0` and a branch at the start of CHROUT, COUT and RDKEY, with redirect paths that put or get through `$D0A1`/`$D0A2`. Put the paths in free ROM after the monitor extension if the kernal is full. Name the port in `include/kernal.asm`.
- [x] 2.2 `rom/shell.asm`: `SYSREMOVE` at `$DA2A` (request 26) and `SYSREMOVE` in `include/os.asm`; the `rm` built-in with its messages.
- [x] 2.3 `rom/shell.asm`: send each typed line to request 27 and print the host's message on an error; call request 28 at every return to the prompt and run the next stage without a prompt when `COUNT` is not 0.
- [x] 2.4 `rom/shell.asm`: remove `cat`'s own `>` handling; with no source, `cat` copies standard input (typed lines until Ctrl+D, with hold on during the echo, or input bytes until `$04`).
- [x] 2.5 `rom/shell.asm`: between stages, reset the key latch, screen and color without printing a new row; tests for `ls | more`, a three-stage chain, an empty stage and a stage that cannot start.
- [x] 2.6 `rom/shell.asm`: the `more` built-in (23 rows, `--More--` under hold, Space / Return / `q`, wrapped rows, no paging when bit 7 is set).
- [x] 2.7 Firmware-store test: I/O-page stores may now also be `$D0A0`/`$D0A1`.

## 3. Tests and docs

- [x] 3.1 `features/os-shell.feature`: scenarios for `rm`, `more` (page, Space, `q`), `ls > file`, `echo hi > out.txt`, `cat < a > b`, `cat < nope.txt`, `cat long.txt | more`, `cat a | cat | cat > b` (with no temporary file left), `ls |`, `nope | more`, and the existing `cat > file` scenarios.
- [x] 3.2 ADR 0068 (the standard-I/O port, redirection and pipes) and the index in `docs/adr/README.md` and `AGENTS.md`; update `docs/os.md`, `docs/memory-map.md`, `docs/kernal.md` and the README shell table.
- [x] 3.3 Update the `os`, `syscalls` and `glance` slides in `docs/deck` (ADR count, new built-ins, redirection, pipes, `SYSREMOVE`). Ask before republishing the deck.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, `make bdd`, and `openspec validate shell-rm-more-redirect`.
