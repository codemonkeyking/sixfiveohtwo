# Spec Delta

## ADDED Requirements

### Requirement: Include splices another source file
A line `.include "path"` MUST insert that file’s source in place before encode. The path MUST be quoted. Relative paths MUST resolve from the directory of the file that contains the `.include` line. Nested includes MUST be allowed. The included text MUST share labels, `=` names, origin, and macros with the rest of the assemble.

#### Scenario: Include then LDA
- **GIVEN** a reset processor
- **AND** a file whose directory contains `defs.asm` with `VAL = $42`
- **WHEN** that file’s source is `* = $0C00` then `.include "defs.asm"` then `LDA #VAL` then `RTS`
- **THEN** memory `$0C00` is `$A9`
- **AND** memory `$0C01` is `$42`

#### Scenario: Nested include
- **GIVEN** a reset processor
- **AND** `inner.asm` defines `VAL = $07` and `outer.asm` is `.include "inner.asm"`
- **WHEN** a file in the same directory assembles `* = $0C00` then `.include "outer.asm"` then `LDA #VAL`
- **THEN** memory `$0C01` is `$07`

### Requirement: Missing include fails without writing
When the quoted include path cannot be read, assemble MUST fail. The error MUST name the path. Memory MUST be unchanged.

#### Scenario: Missing include file
- **GIVEN** a reset processor
- **WHEN** source at `$0C00` is `.include "no-such.asm"` then `LDA #$01`
- **THEN** the assemble fails
- **AND** the error names `no-such.asm`
- **AND** memory `$0C00` is `$00`

### Requirement: Include cycles fail without writing
If A includes B and B includes A (directly or through a chain), assemble MUST fail without writing memory.

#### Scenario: Mutual include
- **GIVEN** a reset processor
- **AND** `a.asm` contains `.include "b.asm"` and `b.asm` contains `.include "a.asm"`
- **WHEN** `a.asm` is assembled
- **THEN** the assemble fails
- **AND** memory is unchanged
