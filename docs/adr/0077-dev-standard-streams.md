# 77. A virtual /dev with the standard streams

Date: 2026-12-14

## Status

Accepted

## Context

Standard I/O (ADR 0068) works only through the shell's `<`, `>` and `|`, so a program cannot name its own output or input, and has no error stream that survives `> file`. Linux programs open `/dev/stdin`, `/dev/stdout` and `/dev/stderr`. The OS file system (ADR 0065) serves only the mounted host directory.

## Decision

- `osfs` serves a virtual `/dev` before the mounted root, with `stdin`, `stdout` and `stderr`. `readdir` lists them as files of size 0. A host directory named `dev` is shadowed.
- A device opens into one of the four program handle slots. `stdin` opens read-only, `stdout` and `stderr` write-only (write or append); the wrong mode, an unknown name, `mkdir` and `rm` fail with EACCES.
- `stdout` follows the output redirect or pipe, else the screen. `stderr` always goes to the screen, because the shell has no `2>`. `stdin` reads the redirect file or pipe, LF as Return, and returns 0 bytes at its end or when input is not redirected. Reading the keyboard from a syscall is not supported.
- The screen is drawn by the host: `osfs.FS.Screen` runs the kernal COUT with the port's hold bit on, then restores the registers, PC and hold bit.
- `> /dev/stdout`, `> /dev/stderr` and `< /dev/stdin` are accepted and change nothing. Any other redirect to a `/dev` name fails before the program runs.

## Consequences

- A C or assembly program can write to `/dev/stderr` and keep its errors on screen while its output is redirected.
- No `2>`, `>>`, `/dev/null`, or `chdir /dev` yet.
- Each character written to the screen runs COUT in the host, so large writes cost more than a direct CHROUT loop.
