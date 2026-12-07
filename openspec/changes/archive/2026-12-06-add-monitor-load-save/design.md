# Design

## Context

See proposal.md for why save and load belong in the monitor. `handleLine(cpu, line)` is synchronous. Dump already walks `start.end` with 16-bit wrap; deposit already writes sequential bytes from an address. The processor must stay free of filesystem imports. Host persistence is a new architectural choice and needs ADR 0010.

## Goals / Non-Goals

**Goals:**

- Parse `S start.end path` and `L addr path` in `monitor.js` before dump/deposit so a save line is not treated as a range dump.
- Read and write raw bytes with `node:fs` sync APIs so `index.js` does not become async.
- Copy bytes into a buffer first, then call the filesystem, so a failed I/O never leaves a half-written processor.

**Non-Goals:**

- Hex-text files, headers, load addresses stored in the file, or Apple `BLOAD`/`BSAVE` syntax.
- Quoted paths, spaces in paths, or restricting paths to the project directory.
- Injecting a filesystem object into `handleLine` for tests.

## Decisions

### Commands `S` and `L`, case-insensitive, path is the rest of the line

After `S` or `L` and whitespace, the next token is `start.end` (save) or `addr` (load), using the existing address parser (`$` optional, 1–4 hex digits). The remainder of the line, trimmed, is the path. Empty remainder is invalid. Alternative: C64 `S "file" start end` — rejected so save reuses dump's `start.end` and load reuses deposit's start address.

### Raw binary via `readFileSync` / `writeFileSync`

Import `node:fs`. Save: walk the inclusive range into a `Uint8Array` (same wrap as dump), then `writeFileSync(path, buffer)`. Load: `readFileSync(path)` into a buffer, reject length 0, then write each byte wrapping like deposit. Alternative: `fs.promises` — rejected because `handleLine` and the readline `line` handler are sync. Alternative: hex dump files — rejected; the spec is a memory image, not a printed dump.

### Tests use a temp directory, not a stub filesystem

Unit tests and Cucumber steps create a directory with `os.tmpdir()` / `fs.mkdtempSync`, pass those paths on the command line, and clean up. Alternative: pass an `fs` argument into `handleLine` — rejected as a public API change for a host-only concern.

### ADR 0010 records host-file persistence

The monitor, not the processor, owns files. Paths are interpreted by Node relative to `process.cwd()`. No new npm package.

## Risks / Trade-offs

- [Operator names a path outside the project] → The process can read or overwrite any file it has OS permission for; this is a local monitor, not a networked service.
- [Save of a wrapped range larger than expected] → `FFFF.FFFE` is two bytes; `0001.0000` is 65536 bytes. Inclusive wrap uses the same remaining-count as dump.
- [Load of a file larger than 64KiB] → Bytes wrap and overwrite earlier addresses; that matches deposit wrap, not a size cap.
- [Write fails after Node created a file] → Memory is still unchanged; a leftover empty or partial file on disk is a host artifact, not processor state.

## Migration Plan

Add `S`/`L` in one change with tests and ADR 0010. Existing dump, deposit, GO, and quit lines stay valid. Rollback is the previous `main`.

## Open Questions

None.
