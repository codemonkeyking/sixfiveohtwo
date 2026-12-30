# assembler Specification

## Purpose

Lets a host assemble 6502 source with origin, labels, and macros into the 64KiB map so programs can be loaded without hand-entered hex.

## Requirements

### Requirement: Origin and immediate LDA assemble into memory
The assembler MUST honor `* =` or `.org` as the start address. `LDA #` MUST emit the implemented immediate opcode and operand. A sequence that cannot be assembled MUST throw and MUST NOT change memory.

#### Scenario: LDA at $0C00
- **GIVEN** a reset processor
- **WHEN** the source `* = $0C00` then `LDA #$42` is assembled
- **THEN** memory `$0C00` is `$A9`
- **AND** memory `$0C01` is `$42`

#### Scenario: Unknown mnemonic leaves memory
- **GIVEN** a reset processor
- **WHEN** the source `* = $0C00` then `ZZZ` is assembled
- **THEN** the assemble fails
- **AND** memory `$0C00` is `$00`

### Requirement: Labels resolve on a forward branch
A label MUST be usable as a branch or jump target defined later in the file. An undefined label MUST throw without writing memory.

#### Scenario: Forward BNE
- **GIVEN** a reset processor
- **WHEN** source at `$0C00` is `BNE done` then `LDA #$00` then `done:` then `RTS`
- **THEN** the BNE operand skips the load
- **AND** after GO from `$0C00` the accumulator is `$00`

### Requirement: Macros expand before encode
`.macro` / `.endmacro` MUST substitute parameters into the body at each invocation. Nested expansion is not required.

#### Scenario: Macro emits LDA
- **GIVEN** a reset processor
- **WHEN** a macro `ldimm val` with body `LDA #val` is invoked as `ldimm $42` at `$0C00`
- **THEN** memory `$0C00` is `$A9`
- **AND** memory `$0C01` is `$42`

### Requirement: GO runs after a successful assemble
A source line `GO` or `GO <addr>` MUST NOT emit bytes. After encode succeeds, the assembler MUST GO from `<addr>` if given, else from the last origin (`* =` or `.org`), else `$0A00`. GO MUST use the same `callFromMemory` stop rules as other host GO (RTS, BRK, unknown opcode). A failed assemble MUST NOT execute. Source with no `GO` line MUST only write memory.

#### Scenario: GO after LDA
- **GIVEN** a reset processor
- **WHEN** the source `* = $0C00` then `LDA #$42` then `RTS` then `GO` is assembled
- **THEN** the accumulator is `$42`

#### Scenario: GO with address
- **GIVEN** a reset processor
- **WHEN** the source `* = $2000` then `LDA #$07` then `RTS` then `GO $2000` is assembled
- **THEN** the accumulator is `$07`

#### Scenario: Failed assemble does not GO
- **GIVEN** a reset processor
- **WHEN** the source `* = $0C00` then `ZZZ` then `GO` is assembled
- **THEN** the assemble fails
- **AND** the accumulator is `$00`
- **AND** memory `$0C00` is `$00`

#### Scenario: No GO line does not execute
- **GIVEN** a reset processor
- **WHEN** the source `* = $0C00` then `LDA #$42` then `RTS` is assembled
- **THEN** memory `$0C00` is `$A9`
- **AND** the accumulator is `$00`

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

### Requirement: Overlay segments
`.overlay n` MUST assemble the lines after it at the overlay window address and return their bytes as segment `n` instead of writing main memory, until a `* =` or a bare `.overlay` returns to main memory. Labels in a segment MUST resolve to window addresses. A segment larger than the window MUST fail with `overlay n exceeds the window`, and any error MUST leave memory and the segments unchanged.

#### Scenario: Two segments share the window
- **GIVEN** a source with `.overlay 0` and `.overlay 1` sections that start at the same label address
- **WHEN** it is assembled
- **THEN** main memory holds neither section
- **AND** the result holds two segments of the bytes given

#### Scenario: A segment that is too large
- **GIVEN** a segment of more than 20480 bytes
- **WHEN** it is assembled
- **THEN** the assembler reports `overlay 0 exceeds the window`

### Requirement: Character literals are numbers
The assembler MUST accept `'c'`, a single printable ASCII character between single quotes, anywhere a number is accepted, with the value of the character's code. It MUST also accept `'`, `;` and `"` as the quoted character, and MUST NOT treat a quoted `;` as a comment start. Any other quoted text MUST fail without writing memory, with the offending text in the message.

#### Scenario: Immediate character
- **GIVEN** `* = $0C00` then `LDA #'H'`
- **WHEN** the source is assembled
- **THEN** memory `$0C00` is `$A9` and `$0C01` is `$48`

#### Scenario: Quoted semicolon
- **GIVEN** `LDA #';' ; note`
- **WHEN** the source is assembled
- **THEN** the operand is `$3B`

#### Scenario: Malformed literal
- **GIVEN** `LDA #'HI'`
- **WHEN** the source is assembled
- **THEN** the assemble fails and memory is unchanged

### Requirement: A macro call must give every argument
A macro called with fewer arguments than it has parameters MUST be an error that names the macro and both counts, and MUST leave memory unchanged. Arguments beyond the parameters are ignored, as before.

#### Scenario: One argument missing
- **GIVEN** a macro `pair` with parameters `lo, hi`
- **WHEN** a source calls `pair 1`
- **THEN** the assembler reports that `pair` needs 2 arguments and got 1
- **AND** memory is unchanged

### Requirement: What cannot be encoded is refused
The assembler MUST refuse a mode that the instruction lacks, a value over 255 where a byte goes, and a number over 65535, with the offending text in the message, and MUST leave memory unchanged. The sum of a name and an offset MUST wrap at 16 bits.

#### Scenario: A mode that does not exist
- **WHEN** `STX $1234,X` is assembled
- **THEN** the error is `unknown mnemonic: STX`

#### Scenario: A value over a byte
- **WHEN** `LDA #300` is assembled
- **THEN** the error is `value does not fit a byte: 300`

### Requirement: Addresses only go up
Main memory MUST be written upward from the first origin, or from `$0A00` without one, and not past `$FFFF`. The assembler MUST refuse a source that writes below an address it has written.

#### Scenario: Back over a byte
- **GIVEN** two bytes at `$0B00`
- **WHEN** `* = $0B01` and another byte follow
- **THEN** the error is `origin moves backwards`

#### Scenario: No origin
- **WHEN** `LDA #$01` is assembled
- **THEN** memory `$0A00` is `$A9`

### Requirement: Both passes agree on the length
An address with a name that is defined below it MUST have the long form, and so MUST every other address with that name, whatever its value. An instruction without a long form MUST be refused there. The assembler MUST refuse a name with two different values.

#### Scenario: A constant below its use
- **GIVEN** `LDA late`, `JMP end`, `late = $10` and `end: RTS` from `$0A00`
- **WHEN** they are assembled
- **THEN** the first bytes are `AD 10 00`, and the `JMP` goes to the `RTS`

#### Scenario: No long form
- **WHEN** `STY late,X` stands above `late = $10`
- **THEN** the error is `must be defined above: late`

#### Scenario: Two values
- **WHEN** `a = 1` and `a = $1000` are in one source
- **THEN** the error is `defined twice: a`

### Requirement: Branches that grow
The assembler MUST accept `JEQ`, `JNE`, `JCC`, `JCS`, `JMI`, `JPL`, `JVC` and `JVS` with an address. It MUST write the branch of two bytes when that reaches the target, and else the opposite branch over a `JMP`. It MUST be long as well when an origin, an `.overlay` line or a constant with a name in its value stands between it and a target below, and when it is below `$0200`. These names MUST be refused as names of constants.

#### Scenario: Near and far
- **WHEN** `JCS end` stands 127 bytes before `end`, and then 128
- **THEN** it is `B0 7F`, and then `90 03 4C` with the address

#### Scenario: One makes another grow
- **GIVEN** a branch that just reaches its label, and between them another that does not reach its own
- **WHEN** they are assembled
- **THEN** both are long, and every label has its right address

### Requirement: A missing value is named as such
Where a branch, an immediate operand or a `.byte` list needs a value and has nothing, the assembler MUST report `missing value` and MUST leave memory unchanged. This includes the branches that grow.

#### Scenario: A branch without a target
- **WHEN** a line that is only `JNE`, or only `BNE`, is assembled
- **THEN** the error is `missing value`

#### Scenario: Nothing behind the number sign
- **WHEN** `LDA #` is assembled
- **THEN** the error is `missing value`

#### Scenario: A list that ends with a comma
- **WHEN** `.byte 1,` is assembled
- **THEN** the error is `missing value`
