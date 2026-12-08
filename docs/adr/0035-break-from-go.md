# 35. Break from GO back to the monitor

Date: 2026-12-07

## Status

Accepted

## Context

`runFromMemory` is a synchronous loop. Ctrl+C (`SIGINT`) only reaches JavaScript between turns, and the default handler exits Node. A program that never RTS left the operator with no way back to `*`.

## Decision

`runFromMemory` accepts `break(cpu)` (stop before the instruction, `{stop: "break"}`) and `slice` (return `{stop: "slice"}` after that many instructions). The session pump runs GO in slices via `setImmediate`, listens for `SIGINT`, and on break restores the monitor stack. `$2D = 3` means break. At the `*` prompt, Ctrl+C ends the session.

## Consequences

- Tight GO loops yield so SIGINT can fire.
- Tests can request `break` without sending signals.
