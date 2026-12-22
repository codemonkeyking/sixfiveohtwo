# Proposal

## Why

The `n/start.end`, `n/addr` and `n/addr: bytes` bank lines are still parsed and printed by Go (`internal/monitor/banks.go`). The monitor extension already catches the line and only yields request 25 to the host. This is row 5 of the host-services inventory: move the work into 6502 so the host holds no bank-line logic.

## What Changes

- `rom/monext.asm` parses `n/` lines, dumps eight bytes per row, examines one byte, and deposits bytes, reaching banks 1–3 through the memory manager and bank 0 as main memory.
- Output and the `invalid command: <line>` error come from the monitor's own routines; the user-visible text does not change.
- Remove `ReqBank`, `serviceBank`, `bankLine`, `bankView` and `bankHex` from the Go host, and the request-25 case in `monitor.go`.
- Keep the dispatch hook in `clscmd`, now a call into the new routine instead of a yield.
- Update `docs/memory-map.md`, the status deck (`monitor`, `moninside`, `glance`) and add an ADR.

## Capabilities

### New Capabilities

### Modified Capabilities
- `hex-monitor`: bank lines are served by monitor-extension 6502 code, with no host request.

## Impact

`rom/monext.asm`, `internal/monitor/{banks.go,monitor.go}`, `internal/monitor/banks_test.go`, ROM size check in `rom/firmware_test.go` (monext must stay inside `$D000`–`$D8FF`), `docs/adr/`, deck slides.
