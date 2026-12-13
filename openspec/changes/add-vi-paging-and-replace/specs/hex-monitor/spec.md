## ADDED Requirements

### Requirement: A assembles a file into memory
`A path` MUST assemble the `.asm` file at path into memory, resolving `.include` relative to that file, and MUST print the origin as `$XXXX` on its own line. `A` alone MUST still examine address `$000A`.

#### Scenario: Assemble a file
- **GIVEN** `t.asm` holds `* = $0C00` and `LDA #$42` and `RTS`
- **WHEN** the operator enters `A t.asm`
- **THEN** the monitor prints `$0C00`
- **AND** memory `$0C00`–`$0C02` holds `A9 42 60`

#### Scenario: Bare A examines
- **WHEN** the operator enters `A`
- **THEN** the monitor prints the byte at `$000A`

### Requirement: A failed assembly leaves memory unchanged
When the file is missing, does not assemble, or would write into `$E400`–`$FFFF`, `A` and `RUN` MUST print the error on one line, MUST leave memory unchanged, and MUST NOT run anything.

#### Scenario: Assembly error
- **GIVEN** `bad.asm` holds `LDQ #1`
- **WHEN** the operator enters `A bad.asm`
- **THEN** the monitor prints an error naming `LDQ`
- **AND** memory is unchanged and the `*` prompt returns

#### Scenario: Firmware is protected
- **GIVEN** `rom.asm` assembles a byte at `$F000`
- **WHEN** the operator enters `RUN rom.asm`
- **THEN** the monitor prints an error naming `$F000`
- **AND** memory `$F000` is unchanged

### Requirement: RUN assembles and runs a file
`RUN path` MUST assemble the file as `A` does, then run it from its origin the way `go65 path` runs a file. RDKEY MUST wait for the operator's keys, the text page MUST be shown while the program runs, and execution MUST be paced at the `-hz` rate when a clock is set. The monitor MUST return to the `*` prompt on RTS, BRK, an unknown opcode, or Ctrl+C. It MUST switch back to text mode first when the program left another video mode, and MUST keep the stopped registers for `R`.

#### Scenario: Run then return
- **GIVEN** `t.asm` holds `* = $0C00` and `LDA #$42` and `RTS`
- **WHEN** the operator enters `RUN t.asm`
- **THEN** the `*` prompt returns
- **AND** `R` shows A = `42`

#### Scenario: A program waits for a key
- **GIVEN** `k.asm` calls RDKEY and then returns
- **WHEN** the operator enters `RUN k.asm` and then presses `x`
- **THEN** the program receives `x` and the `*` prompt returns

### Requirement: Incomplete A or RUN is rejected
`A ` and `RUN` with no path MUST be rejected as an invalid command with memory unchanged.

#### Scenario: RUN without a path
- **WHEN** the operator enters `RUN`
- **THEN** the monitor reports an error

### Requirement: Each monitor line starts at column 0 in the window
In the text window, the typed command, any output or error, and the next `* ` prompt MUST each start at column 0 of a new row.

#### Scenario: Unknown command in the window
- **GIVEN** the monitor runs in the text window
- **WHEN** the operator enters `zz`
- **THEN** row 0 shows `* zz`, row 1 shows `invalid command: zz`, and row 2 starts with `*`

### Requirement: Backspace erases the typed character
Backspace (`$7F` or `$08`) on the monitor line MUST remove the last typed character and clear it from the display, both on the text page and on a terminal. The window's Delete key and the terminal sequence `ESC [ 3 ~` MUST act as Backspace.

#### Scenario: Erase before Return
- **WHEN** the operator types `10X`, Backspace, and Return
- **THEN** row 0 shows `* 10` and the monitor dumps `$0010`
