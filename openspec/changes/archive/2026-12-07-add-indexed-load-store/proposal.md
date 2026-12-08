# Proposal

## Why

Load and store for A, X, and Y only exist in immediate (loads), zero page, and absolute. Tables, strings, and pointer indirection cannot use X or Y as an index.

## What Changes

- Execute remaining NMOS load/store modes for A, X, and Y (sixteen opcodes).
- Zero-page indexed: `LDA`/`STA`/`LDY`/`STY` zp,X; `LDX`/`STX` zp,Y. The effective address is `(operand + index) & $FF`.
- Absolute indexed: `LDA`/`STA`/`LDY` abs,X; `LDA`/`STA`/`LDX` abs,Y. Loads add one cycle when the index crosses a page; stores always take five.
- Indexed indirect: `LDA`/`STA` `(ind,X)`. Indirect indexed: `LDA`/`STA` `(ind),Y`. Pointer bytes wrap on the zero page (NMOS). `(ind),Y` loads add one cycle on a page cross; `STA (ind),Y` always takes six.
- Incomplete encodings throw and leave the processor unchanged.
- Move those opcodes to Implemented; LDA/STA/LDX/LDY/STX/STY then have no remaining catalog rows.

Out of scope: ADC/SBC/CMP indexed modes, transfers, and printing X/Y on `formatState`.

## Capabilities

### New Capabilities

- `indexed-load-store`: Indexed and indirect load/store of A, X, and Y.

### Modified Capabilities

- `instruction-cycles`: Cycle costs for the sixteen encodings, including page-cross extras on loads.

## Impact

- `cpu/registers.js` and address helpers in `cpu/helpers.js`. Decode already fetches 2- and 3-byte operands.
- ADR for NMOS zero-page wrap of pointers and indexed cycle rules.
- Unit tests, one Cucumber table walk, and the missing-opcode catalog.
- `formatState` still omits X and Y.
