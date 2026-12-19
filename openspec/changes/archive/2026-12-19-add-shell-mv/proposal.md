# Proposal

## Why

The shell can make (`mkdir`, `cat > f`) and delete (`rm`) files, but it cannot rename or move them. Today you have to copy with `cat a > b` and then run `rm a`, which does not work for directories. Add `mv` now, before the mini-C compiler, so compiler work can rename its output files.

## What Changes

- New syscall `SYSRENAME` at `$DA2D`, the next jump-table slot after `SYSREMOVE`. It renames the path at `PATHPTR` to the NUL-terminated path in `IOBUF`. It uses host request 29, which `internal/osfs` serves with a new `FS.Rename`.
- New shell built-in `mv src dst` in `rom/shell.asm`, next to `rm`. If `dst` is an existing directory, `src` moves into it and keeps its name. Errors print as `mv: <src>: <message>`, the same way `rm` prints them.
- `include/os.asm` and `include/go65.h` name the new entry. The C runtime's `rename()` uses it through `_sysrename`.
- ADR 0085 records the syscall and its two-path convention. The mini-C change's ADR becomes 0086.

## Capabilities

### New Capabilities
- None.

### Modified Capabilities
- `os-filesystem`: the jump table gains `rename`, and a new requirement says what `rename` does.
- `os-shell`: a new requirement for `mv`.
- `c-runtime`: `rename` joins the stdio calls that work inside the mounted root.

## Impact

- `rom/shell.asm` (jump table, stub, `b_mv`, `bnames`/`btab`, header comment), `include/os.asm`, `include/go65.h`, `lib/go65/io.c`.
- `internal/monitor/osreq.go` (`ReqRename`), `internal/osfs` (`Rename`), and tests in both packages.
- `features/os-shell.feature`, `docs/os.md`, `docs/memory-map.md` (the jump-table range), `docs/adr/` (0085 and the index), and the AGENTS.md ADR list.
- Deck slides `os`, `syscalls`, `glance` and `next`.
- `openspec/changes/add-mini-c-compiler`: references to ADR 0085 become 0086.
