## ADDED Requirements

### Requirement: The monitor shows a cursor while it waits for a key
While the monitor's line reader waits at `RDKEY`, the color byte of the cell at `CURCOL`, `CURROW` MUST hold the monitor's text color (`PACKCOL`) with its foreground and background nibbles swapped. When the key arrives, the monitor MUST restore that cell's previous color byte before it echoes, erases, or ends the line. The glyph under the cursor MUST NOT change. Programs run with GO or RUN that call `RDKEY` themselves MUST NOT get a cursor from the monitor.

#### Scenario: Cursor after the prompt
- **GIVEN** the monitor runs with `PACKCOL` `$70`
- **WHEN** it prints `* ` on row 0 and waits for a key
- **THEN** color RAM `$D802` is `$07`

#### Scenario: Cursor follows typing
- **GIVEN** the monitor is waiting after `* ` on row 0
- **WHEN** the operator types `1`
- **THEN** `$D802` is back to its color before the cursor was drawn
- **AND** `$D803` is `$07`

#### Scenario: Cursor follows Backspace
- **GIVEN** the operator has typed `12` after `* ` on row 0
- **WHEN** the operator presses Backspace
- **THEN** `$D803` is `$07` and `$D804` is back to its previous color

#### Scenario: No cursor left after Return
- **WHEN** the operator enters `10` after `* ` on row 0
- **THEN** no cell on row 0 has color `$07`
