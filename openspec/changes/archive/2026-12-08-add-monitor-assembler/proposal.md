# Proposal

## Why

The `*` prompt can deposit hex (`800: A9 01`) and list it (`D 800` → `LDA #$01`), but the operator still has to encode by hand. Typing a mnemonic at a deposit should write the bytes, show that encoding, and stay in line entry at the next address so a program can be typed instruction by instruction. `LDA #$42` is `$A9 $42`.

## What Changes

- After `address:`, accept one NMOS instruction in assembler syntax and write its bytes at that address without running them. Existing hex deposits stay as they are.
- On success, print `$addr: bytes` (no mnemonic) and `$next: ` with no `*` prompt, and wait for the next payload at `next`.
- A following line is the instruction (or hex bytes) for that address. An empty line leaves line-entry and prints `*`. A bad mnemonic prints the error and returns to `*`.
- Operands at the prompt are hex, with or without `$` (`#01` and `#$01` both mean `$01`).
- A mnemonic with no address is invalid unless line-entry is already open.
- Document assemble and line-entry in the README command table.
- Record ROM-parse / host-assemble as ADR 0037. No 6502 mnemonic table in `$F000`–`$F7EF`.

## Capabilities

### New Capabilities

- (none)

### Modified Capabilities

- `hex-monitor`: A colon mnemonic deposits one instruction, echoes bytes, and continues at the next address; invalid-command coverage includes bad assemble deposits.
- `project-readme`: Command list names assemble-at-deposit and line-entry continue.

## Impact

- `rom/monitor.asm` deposit dispatch, continue flag, skip-`*` when continuing, and yield `$28 = 6`; image still ends at or before `$F7EF`.
- `monitor.js` yield handling, `handleLine`, and the hosted session pump.
- `assemble.js` only as the encoder the host already uses.
- Unit tests on `handleLine`; Cucumber on `hex-monitor`; README; `docs/adr/README.md`.
- No new npm dependencies.
