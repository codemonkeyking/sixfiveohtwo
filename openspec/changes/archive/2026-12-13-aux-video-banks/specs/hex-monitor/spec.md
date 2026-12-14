## MODIFIED Requirements

### Requirement: The monitor runs in the text window when one opens
With no files, when a text window opens the monitor session MUST read keys from the window and show its output on the window's 80×24 page. The page MUST start blank in light gray on black, drawn by the firmware's clear routine, not written by the host. A terminal session MUST NOT clear the page, so text bank `$0400`–`$0B7F` survives. It MUST NOT write to the terminal. When no window opens, the session MUST stay on the terminal.

#### Scenario: Edit from the window
- **GIVEN** a text window opens for a session with no files
- **WHEN** the operator types `E t.asm`, changes the file, and enters `:wq`
- **THEN** the window showed the `*` prompt and the editor page
- **AND** the file holds the change and nothing was written to the terminal

#### Scenario: The firmware draws the start page
- **GIVEN** a computer whose text page holds non-blank glyphs and colors
- **WHEN** the monitor session starts in the text window
- **THEN** before the first key wait every glyph cell is a space and every color cell is `$70`
- **AND** `PACKCOL` is `$70` and the cursor is at column 0, row 0
- **AND** the operator registers and cycle total are unchanged

### Requirement: The monitor shows a cursor while it waits for a key
While the monitor's line reader waits at `RDKEY`, the color byte of the cell at `CURCOL`, `CURROW` MUST hold the monitor's text color (`PACKCOL`) with its foreground and background nibbles swapped. When the key arrives, the monitor MUST restore that cell's previous color byte before it echoes, erases, or ends the line. The glyph under the cursor MUST NOT change. Programs run with GO or RUN that call `RDKEY` themselves MUST NOT get a cursor from the monitor.

#### Scenario: Cursor after the prompt
- **GIVEN** the monitor runs with `PACKCOL` `$70`
- **WHEN** it prints `* ` on row 0 and waits for a key
- **THEN** text bank `$0B82` is `$07`

#### Scenario: Cursor follows typing
- **GIVEN** the monitor is waiting after `* ` on row 0
- **WHEN** the operator types `1`
- **THEN** text bank `$0B82` is back to its color before the cursor was drawn
- **AND** text bank `$0B83` is `$07`

#### Scenario: Cursor follows Backspace
- **GIVEN** the operator has typed `12` after `* ` on row 0
- **WHEN** the operator presses Backspace
- **THEN** text bank `$0B83` is `$07` and text bank `$0B84` is back to its previous color

#### Scenario: No cursor left after Return
- **WHEN** the operator enters `10` after `* ` on row 0
- **THEN** no cell on row 0 has color `$07`

### Requirement: RUN restores the palette
When a `RUN` program stops, the monitor MUST put back the palette table at text bank `$1300`–`$16FF` as it was when the program started, so `SETPAL` calls made by the program do not change the monitor's text colors. A `RUN` that fails to assemble MUST NOT touch the palette.

#### Scenario: Program changes slot 7
- **GIVEN** `p.asm` uses `SETPAL` to set palette slot 7 to `230,210,160,255` and returns
- **WHEN** the operator enters `RUN p.asm`
- **THEN** palette slot 7 at text bank `$131C` is back to `170,170,170,255`

## ADDED Requirements

### Requirement: A bank prefix reaches the aux banks
An address written as `n/addr`, where `n` is 0–3, MUST name offset `addr` of aux bank `n`, and `0/addr` MUST name main memory. `n/start.end` MUST dump that bank range with each row starting `n/` and the address, `n/addr` MUST examine one byte, and `n/addr: bytes` MUST deposit into the bank. An address with no prefix MUST stay main memory. Bank lines MUST NOT change registers, the cycle total, or main memory.

#### Scenario: Dump the text bank
- **GIVEN** text bank `$2000`–`$2001` holds `$48 $49`
- **WHEN** the operator enters `1/2000.2001`
- **THEN** the monitor prints `1/2000: 48 49`

#### Scenario: Deposit into hires page 2
- **WHEN** the operator enters `3/0: 0F`
- **THEN** bank 3 offset 0 is `$0F`
- **AND** main `$0000` is unchanged

#### Scenario: A bad bank is rejected
- **WHEN** the operator enters `4/400`
- **THEN** the monitor reports an error
