# Tasks

## 1. Firmware

- [x] 1.1 Write the bank-line routine in `rom/monext.asm`: parse `n/`, offsets (1–4 hex digits), `.end`, and `: bytes`; validate fully before any write.
- [x] 1.2 Dump rows of eight bytes (`n/AAAA: xx ...`, 16-bit wrap), examine, and deposit through the memory manager for banks 1–3 and directly for bank 0.
- [x] 1.3 Route errors to the monitor's `invalid command: ` printer; call the routine from `clscmd` instead of yielding request 25.
- [x] 1.4 Place the routine at `$E800` and let `rom/firmware_test.go` allow `$E800`–`$EDFF` (the `$D000` window had no room).

## 2. Remove the host path

- [x] 2.1 Delete `ReqBank`, `serviceBank`, `bankLine`, `bankView`, `bankHex` and the request-25 case in `internal/monitor/monitor.go`; drop now-unused imports.
- [x] 2.2 Keep `banks_test.go` cases (output, wrap, errors, deposits, registers unchanged, no banks) and add one asserting no request 25 is yielded.

## 3. Docs and gates

- [x] 3.1 Write the next ADR (bank lines in 6502) and add it to `docs/adr/README.md` and the AGENTS.md record list.
- [x] 3.2 Update `docs/memory-map.md` and `docs/hardware.md`, the `monitor`, `moninside` and `glance` slides, and republish the deck artifact.
- [x] 3.3 Remove item 4 from `docs/backlog.md` (done), then run `make test`, `make lint` and `make bdd`.
