# Tasks

## 1. Host rename

- [x] 1.1 Add `FS.Rename(src, dst string) Errno` in `internal/osfs/redirect.go` next to `Remove`, following design.md: `/dev` gives `EACCES`, a missing source gives `ENOENT`, a destination that is a directory gets `/base` appended, a directory over a file gives `EISDIR`, a destination inside the source gives `EACCES`, then `os.Root.Rename`. Cover each branch, plus replacing an existing file and leaving both paths unchanged on failure, in `internal/osfs/redirect_test.go`. Verify with `go test ./internal/osfs`.
- [x] 1.2 Add `ReqRename = 29` in `internal/monitor/osreq.go`. It reads the source from `PATHPTR` and the destination as a C string at `IOBUF` (at most 256 bytes; an unterminated string gives `ENOENT`). Test it in `internal/monitor/os_test.go` by calling the request directly. Verify with `go test ./internal/monitor`.

## 2. Syscall and shell built-in

- [x] 2.1 In `rom/shell.asm`, append `JMP sys_rename` at `$DA2D` and add a `sys_rename` stub (`LDA #29`). Update the header comment's request list. Name `SYSRENAME = $DA2D` in `include/os.asm`, with a comment that the destination is in `IOBUF`. Verify with an `internal/monitor` test that a small program JSRs `$DA2D` and gets carry clear and the file renamed.
- [x] 2.2 Add the `mv` built-in (`b_mv`, `mv` in `bnames`, an entry in `btab`, and an `m_many` message). Copy word 2 into `IOBUF`, point `PATHPTR` at word 1, call `sys_rename`, and report errors with `fail`. Cover rename, move into a directory, a missing source, `missing operand`, and `too many operands` in `internal/monitor/os_test.go`. Add the "Rename a file" and "Move a file into a directory" scenarios to `features/os-shell.feature`. Verify with `go test ./internal/monitor` and `make bdd`.

## 3. C runtime

- [x] 3.1 Add `#define SYSRENAME 0xDA2Du` to `include/go65.h` and `lib/go65/io.c`. Implement `_sysrename(const char* oldname, const char* newname)` with the signature cc65's `rename()` calls (check it in cc65's `libsrc/common/rename.s` first). Copy `newname` into `IOBUF`, set `PATHPTR`, and call `go65_sys(SYSRENAME)`. Add a C test next to the existing stdio ones that renames `t.txt` to `u.txt`. Verify with `make clib` and `go test ./internal/cc`.

## 4. Records, docs, and deck

- [x] 4.1 Write ADR 0085 "Rename syscall with the destination in IOBUF". Add it to `docs/adr/README.md` and to the AGENTS.md list. In `openspec/changes/add-mini-c-compiler/{proposal,design,tasks}.md`, change ADR 0085 to 0086. Verify with `grep -rn 0085 docs/adr/README.md AGENTS.md openspec/changes`.
- [x] 4.2 Update `docs/os.md` (the `mv` built-in and `SYSRENAME`) and `docs/memory-map.md` (the jump table now runs to `$DA2F`). Verify by reading both files.
- [x] 4.3 Update the deck slides: `os` (add `mv` to the built-ins), `syscalls` (add a `SYSRENAME $DA2D` row), `glance` (ADR count and 6502 line count), and `next` (`mv` just landed; mini-C is next). Each must stay a bare `<section>` that uses `deck.css` classes. Render it with Playwright to check that it fits. Ask before republishing the artifact.

## 5. Integration

- [x] 5.1 Run `make test` (coverage gates), `make lint`, and `make bdd`. All pass.
