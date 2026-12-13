## MODIFIED Requirements

### Requirement: A failed assembly leaves memory unchanged
When the file is missing, does not assemble, or would write into the I/O page or ROM `$D000`–`$FFFF`, `A` and `RUN` MUST print the error on one line, MUST leave memory unchanged, and MUST NOT run anything.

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

### Requirement: A assembles a file into memory
`A path` MUST assemble the `.asm` file at path into memory, resolving `.include` relative to that file, and MUST print the origin as `$XXXX` on its own line. `A` alone MUST still examine address `$000A`.

#### Scenario: Assemble a file
- **GIVEN** `t.asm` holds `* = $A000` and `LDA #$42` and `RTS`
- **WHEN** the operator enters `A t.asm`
- **THEN** the monitor prints `$A000`
- **AND** memory `$A000`–`$2002` holds `A9 42 60`

#### Scenario: Bare A examines
- **WHEN** the operator enters `A`
- **THEN** the monitor prints the byte at `$000A`

### Requirement: RUN assembles and runs a file
`RUN path` MUST assemble the file as `A` does, then run it from its origin the way `go65 path` runs a file. RDKEY MUST wait for the operator's keys, the text page MUST be shown while the program runs, and execution MUST be paced at the `-hz` rate when a clock is set. The monitor MUST return to the `*` prompt on RTS, an unknown opcode, or Ctrl+C. It MUST switch back to text mode first when the program left another video mode, and MUST keep the stopped registers for `R`.

#### Scenario: Run then return
- **GIVEN** `t.asm` holds `* = $A000` and `LDA #$42` and `RTS`
- **WHEN** the operator enters `RUN t.asm`
- **THEN** the `*` prompt returns
- **AND** `R` shows A = `42`

#### Scenario: A program waits for a key
- **GIVEN** `k.asm` calls RDKEY and then returns
- **WHEN** the operator enters `RUN k.asm` and then presses `x`
- **THEN** the program receives `x` and the `*` prompt returns

### Requirement: The monitor shows a cursor while it waits for a key
While the monitor's line reader waits at `RDKEY`, the color byte of the cell at `CURCOL`, `CURROW` MUST hold the monitor's text color (`PACKCOL`) with its foreground and background nibbles swapped. When the key arrives, the monitor MUST restore that cell's previous color byte before it echoes, erases, or ends the line. The glyph under the cursor MUST NOT change. Programs run with GO or RUN that call `RDKEY` themselves MUST NOT get a cursor from the monitor.

#### Scenario: Cursor after the prompt
- **GIVEN** the monitor runs with `PACKCOL` `$70`
- **WHEN** it prints `* ` on row 0 and waits for a key
- **THEN** color RAM `$0B82` is `$07`

#### Scenario: Cursor follows typing
- **GIVEN** the monitor is waiting after `* ` on row 0
- **WHEN** the operator types `1`
- **THEN** `$0B82` is back to its color before the cursor was drawn
- **AND** `$0B83` is `$07`

#### Scenario: Cursor follows Backspace
- **GIVEN** the operator has typed `12` after `* ` on row 0
- **WHEN** the operator presses Backspace
- **THEN** `$0B83` is `$07` and `$0B84` is back to its previous color

#### Scenario: No cursor left after Return
- **WHEN** the operator enters `10` after `* ` on row 0
- **THEN** no cell on row 0 has color `$07`

### Requirement: RUN restores the palette
When a `RUN` program stops, the monitor MUST put back the palette table `$1300`–`$16FF` as it was when the program started, so `SETPAL` calls made by the program do not change the monitor's text colors. A `RUN` that fails to assemble MUST NOT touch the palette.

#### Scenario: Program changes slot 7
- **GIVEN** `p.asm` uses `SETPAL` to set palette slot 7 to `230,210,160,255` and returns
- **WHEN** the operator enters `RUN p.asm`
- **THEN** palette slot 7 at `$131C` is back to `170,170,170,255`

### Requirement: A colon deposits hex bytes
A line of the form `address: bytes` MUST write each parsed byte into memory in order, starting at `address`, wrapping at 16 bits. Bytes aimed at the ROM `$D100`–`$FFFF` MUST leave memory unchanged, as any processor store there does. The deposit MUST NOT change the accumulator, flags, program counter, or cycle total.

#### Scenario: Poke a short program
- **GIVEN** a reset processor
- **WHEN** the operator enters `800: A9 42`
- **THEN** memory $0800 is $A9
- **AND** memory $0801 is $42
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

#### Scenario: Deposit wraps the address space
- **GIVEN** a reset processor
- **WHEN** the operator enters `FFFF: AA BB`
- **THEN** memory $FFFF is unchanged
- **AND** memory $0000 is $BB

### Requirement: Load writes a file into memory at an address
The command `L addr path` MUST read the local file at `path` as raw bytes and write each byte into memory in order, starting at `addr`. Load MUST NOT change the accumulator, flags, program counter, or cycle total. A file with no bytes MUST be rejected without writing memory. A file that would write any byte from `$D000` through `$FFFF`, wrapping included, MUST be rejected without writing memory.

#### Scenario: Load at an address
- **GIVEN** a reset processor
- **AND** the file `image.bin` contains the bytes $A9 $42
- **WHEN** the operator enters `L 800 image.bin`
- **THEN** memory $0800 is $A9
- **AND** memory $0801 is $42
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

#### Scenario: Load wraps the address space
- **GIVEN** a reset processor
- **AND** the file `wrap.bin` contains the bytes $AA $BB
- **WHEN** the operator enters `L FFFF wrap.bin`
- **THEN** the monitor reports `load writes firmware at $FFFF`

## REMOVED Requirements

### Requirement: The computer loads the monitor extension at $D000
**Reason**: The I/O page now occupies `$D000`–`$D0FF`; the extension moves to `$D100`.
**Migration**: See `firmware-rom` "The monitor extension sits at $D100".

### Requirement: A and RUN refuse the monitor extension
**Reason**: Covered by "A failed assembly leaves memory unchanged", which now refuses all of `$D000`–`$FFFF`.
**Migration**: None.
