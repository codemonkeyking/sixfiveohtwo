## 1. Devices

- [x] 1.1 In `internal/monitor/osreq.go`/`monitor.go`, find the routine that draws a CHROUT character on the host screen and expose it to `osfs` (a `Screen func(byte)` field like `Compile`).
- [x] 1.2 In `internal/osfs`, add a device kind to `handle`; route `/dev/*` in `OpenFile`, `Read`, `Write`, `ReadDir`, `Mkdir`, `Remove`, `RedirectIn`, `RedirectOut`.
- [x] 1.3 Unit tests in `internal/osfs`: modes, listing, redirected and unredirected stdout/stderr/stdin, `/dev` refusals, handle slots freed on close.

## 2. Behavior and docs

- [x] 2.1 Godog scenario in `features/` for the three streams under redirection, with a small `examples` or testdata program.
- [x] 2.2 ADR 0077; add it to `docs/adr/README.md` and the AGENTS.md list.
- [x] 2.3 Update deck slides `os`, `syscalls`, `glance` (ADR count), `next`.
- [x] 2.4 Run `make test`, `make lint`, `make bdd`.
