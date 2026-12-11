# Proposal

## Why

`go65` can already assemble several argv `.asm` files in sequence, but one program cannot pull shared symbols from another file. Examples duplicate kernal addresses and zero-page names, and there is no ADR that says how `.asm` should be written.

## What Changes

- Add assembler `.include "path"` (quoted, relative to the including file). Missing files and include cycles fail without writing memory.
- Add `include/kernal.asm`: comments plus `=` constants for jump-table entries and well-known kernal zero-page slots. This is not `rom/kernal.asm` (the firmware body).
- Example programs `.include` that file instead of repeating `$FFE7` / `$26` / `$27`.
- ADR 0049: example and include `.asm` files are commented, use the common include, and name immediates and addresses as constants. Three-letter names remain illegal as `=` labels (assembler mnemonic rule); use `KCLS` for CLS.
- README names `.include` and `include/kernal.asm`. AGENTS.md cites ADR 0049.

## Capabilities

### New Capabilities

- `assembly-conventions`: example/include sources follow ADR 0049 (comments, include, named constants).

### Modified Capabilities

- `assembler`: `.include` splices another source file before encode.
- `kernal-text`: shared `include/kernal.asm` documents JSR addresses and kernal ZP for programs.
- `project-readme`: README names include and `include/kernal.asm`.

## Impact

`internal/assemble` (and `internal/load.File` so includes resolve from the file’s directory). `include/kernal.asm`. Examples under `examples/`. ADR 0049 and the ADR index. README, AGENTS.md. `rom/kernal.asm` and the monitor image stay the firmware sources; they are not rewritten in this change. `go65` multi-file argv is unchanged.
