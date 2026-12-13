## MODIFIED Requirements

### Requirement: RUN assembles and runs a file
`RUN path` MUST assemble the file as `A` does, then run it from its origin the way `go65 path` runs a file. RDKEY MUST wait for the operator's keys, the text page MUST be shown while the program runs, and execution MUST be paced at the `-hz` rate when a clock is set. The monitor MUST return to the `*` prompt on RTS, an unknown opcode, or Ctrl+C. It MUST switch back to text mode first when the program left another video mode, and MUST keep the stopped registers for `R`.

#### Scenario: Run then return
- **GIVEN** `t.asm` holds `* = $0C00` and `LDA #$42` and `RTS`
- **WHEN** the operator enters `RUN t.asm`
- **THEN** the `*` prompt returns
- **AND** `R` shows A = `42`

#### Scenario: A program waits for a key
- **GIVEN** `k.asm` calls RDKEY and then returns
- **WHEN** the operator enters `RUN k.asm` and then presses `x`
- **THEN** the program receives `x` and the `*` prompt returns

## ADDED Requirements

### Requirement: BRK ends a frame in a RUN program
BRK MUST NOT stop a `RUN` program. As with `go65 path`, BRK MUST show the page, move a pending key into `KEYLAT` without waiting for one, and continue at the next instruction. A Ctrl+C taken at BRK MUST stop the program as Ctrl+C does. A key still in `KEYLAT` when the program stops MUST NOT reach the monitor. After its first BRK, the screen MUST be painted only at BRK and when the program stops, never in mid-frame. GO still stops on BRK.

#### Scenario: No mid-frame paint
- **GIVEN** `w.asm` clears the bitmap after each BRK and draws for several slices before the next BRK
- **WHEN** the operator enters `RUN w.asm`
- **THEN** the window is painted once per BRK and never between the clear and the next BRK

#### Scenario: BRK ends a frame, not the program
- **GIVEN** `f.asm` loops on `BRK` until `KEYLAT` is set, then returns
- **WHEN** the operator enters `RUN f.asm` and later presses `q`
- **THEN** the program keeps running after each BRK and `BRK stopped execution` is not printed
- **AND** after `q` the `*` prompt returns with an empty line


### Requirement: RUN returns on a fresh line in the monitor text color
When a `RUN` program stops on RTS, an unknown opcode, or Ctrl+C, the monitor MUST set `PACKCOL` to its text color `$70` (light gray on black) before it prints anything. If `CURCOL` is not 0, it MUST then send one CR through `COUT`. The state line and the next `* ` prompt MUST start at column 0 in `$70`. When `CURCOL` is already 0, the monitor MUST NOT add a blank line. When `RUN` fails to assemble, nothing ran and the monitor MUST NOT change `PACKCOL`.

#### Scenario: Program stops mid-line in another color
- **GIVEN** the monitor runs in the text window and `c.asm` sets `PACKCOL` to `$1E`, prints `HI` without a CR, and returns
- **WHEN** the operator enters `RUN c.asm`
- **THEN** the row after the command starts with `HI`
- **AND** the state line starts at column 0 of the next row
- **AND** the state line and the `* ` prompt have color byte `$70`

#### Scenario: Program ends with CR
- **GIVEN** `n.asm` prints `HI` followed by CR and returns
- **WHEN** the operator enters `RUN n.asm`
- **THEN** the state line is on the row right after `HI`, with no blank row between them

#### Scenario: Program stopped by an unknown opcode
- **GIVEN** `u.asm` sets `PACKCOL` to `$1E`, prints `X`, and executes opcode `$02`
- **WHEN** the operator enters `RUN u.asm`
- **THEN** the unknown-opcode report is printed at column 0 in `$70`

### Requirement: RUN restores the palette
When a `RUN` program stops, the monitor MUST put back the palette table `$E000`–`$E3FF` as it was when the program started, so `SETPAL` calls made by the program do not change the monitor's text colors. A `RUN` that fails to assemble MUST NOT touch the palette.

#### Scenario: Program changes slot 7
- **GIVEN** `p.asm` uses `SETPAL` to set palette slot 7 to `230,210,160,255` and returns
- **WHEN** the operator enters `RUN p.asm`
- **THEN** palette slot 7 at `$E01C` is back to `170,170,170,255`
