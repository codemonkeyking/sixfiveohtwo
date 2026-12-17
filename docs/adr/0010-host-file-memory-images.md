# 10. Host-file memory images

Date: 2026-12-06

## Status

Accepted

File format superseded by [ADR 0066](0066-load-images.md): images carry a 2-byte load address.

The monitor's `L` and `S` commands were removed by [ADR 0082](0082-minimal-monitor-without-file-commands.md).

## Context

Deposit and dump move a few bytes through the keyboard. A program of useful size has to live in a host file. The processor must stay free of I/O. `handleLine` is synchronous; the readline loop in `index.js` is not async.

## Decision

`monitor.js` owns save (`S start.end path`) and load (`L addr path`). Files are raw memory images with no header. The monitor uses `node:fs` `writeFileSync` and `readFileSync` so `handleLine` stays synchronous. `cpu.js` does not import the filesystem.

## Consequences

- Paths are interpreted by Node relative to `process.cwd()`.
- A failed read or write reports an error and leaves processor state unchanged.
- Tests write to a temp directory instead of stubbing `fs`.
