## MODIFIED Requirements

### Requirement: Editing leaves main RAM alone
Opening, editing, and leaving the editor MUST NOT change main memory `$1800`–`$CFFF` or the operator's registers.

#### Scenario: Deposited program survives an edit
- **GIVEN** the operator deposited `A9 42 60` at `$A000`
- **WHEN** the operator opens a file, edits it, and quits with `:q!`
- **THEN** `$A000`–`$A002` still hold `A9 42 60`
