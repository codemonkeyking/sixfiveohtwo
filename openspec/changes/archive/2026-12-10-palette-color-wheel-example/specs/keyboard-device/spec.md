# Spec Delta

## ADDED Requirements

### Requirement: Non-blocking fill does not wait
The keyboard device MUST offer a fill that stores a ready key at `$27` with bit 7 set and returns without waiting when no key is ready. Window Enter `$0D` MUST count as a key. Ctrl+C MUST leave `$27` empty. A reader MUST still skip CR and LF.

#### Scenario: Ready window key
- **GIVEN** a keyboard device with a text window attached and `$27` empty
- **WHEN** a non-blocking fill runs and the window already has `$31`
- **THEN** `$27` is `$B1`

#### Scenario: Empty does not block
- **GIVEN** a keyboard device with a text window attached and no queued key
- **WHEN** a non-blocking fill runs
- **THEN** `$27` stays `$00`
- **AND** the call returns
