# Proposal

## Why

The texts of errors such as `No such file or directory` exist twice: in the resident shell (`SHERRT`, ADR 0153) and in the host, which writes them for a command, a path, `mon` and a redirect that fail. The machine should say what went wrong from the number alone, as real hardware would have to.

## What Changes

- The host reports the error number only. The shell adds the text from its own table, for programs that cannot be loaded and for redirects.
- The host keeps the explanations that no number can give: assembler and compiler errors, `writes firmware at $F000`.
- `SYSEXEC` and `SYSLOAD` leave `IOBUF` empty when the error number says it all. A program that calls them gets the text from `SHERRT`.
- When `/bin/sh` is missing, the monitor starts with `no /bin/sh` without a reason, as no shell is there to give one.
- What the shell prints does not change, but for the last point.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `os-shell`: who gives the text of a load or redirect that failed.

## Impact

`examples/bin/sh.asm`, `include/os.asm` (comments), `crates/osfs/src/{errno,program}.rs`, `crates/monitor/src/requests.rs` and their tests, ADR 0154, `docs/os.md`, the backlog, the slides `glance`, `next` and `syscalls`. The ROM does not change.
