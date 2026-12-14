## MODIFIED Requirements

### Requirement: Editing leaves main RAM alone
Opening, editing, and leaving the editor MUST NOT change main memory `$2000`–`$9FFF` or hires page 1 (bank 2). The buffer MUST live in bank 3 (hires page 2) through the RAMRD/RAMWRT window, and the editor MUST draw the screen through the text bank.

#### Scenario: Deposited program survives an edit
- **GIVEN** main memory `$3000`–`$3002` holds `A9 42 60`
- **AND** bank 2 offset 0 is `$5A`
- **WHEN** the operator opens a file with `vi`, edits it, and quits with `:q!`
- **THEN** `$3000`–`$3002` still hold `A9 42 60`
- **AND** bank 2 offset 0 is still `$5A`
