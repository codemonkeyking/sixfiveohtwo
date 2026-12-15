## Context

`osfs.FS` opens real files through `os.Root`; redirect state lives in `redirect.go` and the port reads it through `Put`/`Get`. CHROUT draws on the screen unless `StdStatus` says output is redirected (`internal/monitor/osreq.go`).

## Decisions

- **Virtual, not mounted.** `/dev` is resolved in `osfs` before touching the root, so it works with any root and needs no host directory. A host `dev` directory in the root is shadowed.
- **Device handles use the four existing program handle slots** (`Handles`), with a `kind` field on `handle`. `Read`/`Write` branch on it. Block rules (256 bytes) stay.
- **stdout** calls `Put` when output is redirected, otherwise draws through the same routine CHROUT's host path uses. **stderr** always draws. **stdin** calls `Get`, so LF-to-CR and the `$04` end apply; read returns 0 bytes at `$04`. Unredirected stdin returns 0 bytes at once: reading the keyboard from a syscall would need a host wait loop and is out of scope.
- **Modes.** Opening `stdin` for write, or `stdout`/`stderr` for read, fails with EACCES. `mkdir`, `remove`, and write-open of `/dev` itself fail. `ls /dev` lists the three names as zero-size files.
- **Redirect targets.** `RedirectOut("/dev/stdout")` and `("/dev/stderr")` and `RedirectIn("/dev/stdin")` succeed without changing state; any other direction fails.

## Risks

- Unredirected stdout drawn by the host bypasses CHROUT's cursor logic if the host routine differs. Task 1 confirms which routine to call; if none exists, stdout/stderr write through the kernal with a short host-run stub instead.
