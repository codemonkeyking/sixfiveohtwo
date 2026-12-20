## ADDED Requirements

### Requirement: Generated code uses fused helpers
mcc MUST emit one runtime helper call, not four or more instructions, for pushing a constant, loading a global or local, jumping on the truth of a value, and applying a binary operator to a byte constant. A program compiled this way MUST print what it printed before.

#### Scenario: A smaller image with the same output
- **GIVEN** a root with the mini-C compiler and the sample `examples/mcc/ops.c`
- **WHEN** the operator compiles and runs `ops.c`
- **THEN** the output is unchanged
- **AND** `ops.asm` holds no `LDA MCAC` followed by `ORA MCACH` and `BNE`

### Requirement: Overlay mode
`mcc -overlay file.c` MUST write each function into a segment of at most 20 KB, in a resident part and `.overlay` sections, so that a program larger than the main-memory budget loads and runs. A call between functions in different segments MUST preserve the caller's segment across the call. Without `-overlay` the output MUST be one image as before.

#### Scenario: Calls across segments
- **GIVEN** a root with `examples/mcc/many.c` (150 functions) and an overlay window forced to 2 KB
- **WHEN** the operator compiles it with `-overlay` and runs it
- **THEN** the shell shows `sum 11175`
- **AND** `many.asm` holds an `.overlay 1` line

#### Scenario: A function larger than the window
- **GIVEN** a source with one function whose code exceeds the window
- **WHEN** the operator compiles it with `-overlay`
- **THEN** mcc reports `function too large for an overlay: name`

### Requirement: The self-compiled compiler runs
The assembly `mcc` writes for its own source, compiled with `-overlay`, MUST load and run as a program, and MUST compile `hello.c` to the same assembly as the cc65-built `mcc`.

#### Scenario: Stage one compiles hello
- **GIVEN** `stage/bin/mcc.asm` written by `mcc -overlay /stage/bin/mcc.c`
- **WHEN** the operator runs `./stage/bin/mcc.asm hello.c`
- **THEN** `hello.asm` is identical to the one the cc65-built `mcc` writes
