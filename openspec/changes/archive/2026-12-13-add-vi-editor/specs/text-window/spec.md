# Spec Delta

## ADDED Requirements

### Requirement: Editing keys become key bytes
The text window MUST send Escape as `$1B`, Backspace as `$7F`, Left as `$08`, Right as `$15`, Up as `$10`, and Down as `$0E`, the same bytes a terminal session produces for those keys. It MUST NOT change the program counter.

#### Scenario: Escape from the window
- **WHEN** the text window receives Escape with `$27` empty
- **THEN** `$27` is `$9B`

#### Scenario: Down arrow from the window
- **WHEN** the text window receives Down with `$27` empty
- **THEN** `$27` is `$8E`
