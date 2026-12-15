## Why

A program or shell command cannot name its standard streams. Redirection (ADR 0068) works only through the shell's `<` and `>`, so a C or assembly program cannot open "its output" the way a Linux program opens `/dev/stdout`, and a test cannot capture an executable's output by path.

## What Changes

- The OS file system gains a virtual `/dev` with `stdin`, `stdout`, and `stderr`, served by the host before the mounted root.
- `open`/`read`/`write`/`close` and `readdir` work on them like files: `stdin` is read-only, `stdout` and `stderr` are write-only.
- `stdout` follows the current output (the redirect file when `>` or a pipe is active, else the screen); `stdin` follows the current input (the redirect file or pipe, else end of file); `stderr` always reaches the screen, because the shell has no `2>`.
- `> /dev/stdout`, `> /dev/stderr`, and `< /dev/stdin` are accepted and leave the stream as it is.
- ADR 0077 records the decision. No change to the kernal, ROM, or I/O page.

## Capabilities

### New Capabilities
- None.

### Modified Capabilities
- `os-filesystem`: adds the `/dev` devices.

## Impact

- `internal/osfs` (device handles, path check in `OpenFile`, `Remove`, `Mkdir`, `RedirectIn/Out`), `internal/monitor` (screen write for `stderr`/unredirected `stdout`), `lib/go65` and `go65.h` only if `open` needs no change (it should not).
- Docs: ADR 0077 and its index entries (`docs/adr/README.md`, AGENTS.md list), deck slides `os`, `syscalls`, `glance`, `next`.
