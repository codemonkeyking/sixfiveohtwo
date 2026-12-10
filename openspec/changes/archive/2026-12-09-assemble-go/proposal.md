# Proposal: Host assembler GO

## Why

`assemble.js` only writes RAM. Tests and examples then call `callFromMemory` (GO) from `load.js` or the test. Source cannot name the run itself, so an assembled program has no GO unless a second host API does it.

## What Changes

- Accept a `GO` line in host assembly (optional address, default `$0C00` / last `* =` origin).
- After a successful encode, GO MUST `callFromMemory` from that address (RTS/BRK/unknown, same as other GO). Failed assemble MUST NOT execute.
- `assemble.js` MAY import `cpu.js` for GO. It MUST NOT import `monitor.js`.
- Match the directive in `internal/assemble`.
- ADR that the assembler may GO after encode.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `assembler`: `GO` / `GO addr` in source runs the program after encode.

## Impact

- `assemble.js`, `internal/assemble`, unit tests, optional Cucumber, README/ADR, assembler spec.
- `load.js` / example runners stay; they still GO when the source has no `GO` line.
