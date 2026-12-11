# Spec Delta

## ADDED Requirements

### Requirement: Window keys are host keys
When a text window is attached, a key from that window MUST fill `$27` the same way as a key from the host reader. Exhausted window input or Ctrl+C MUST leave the latch empty and end the wait.

#### Scenario: Window digit
- **GIVEN** a keyboard device with a text window attached
- **WHEN** the window supplies `$31` with `$27` empty
- **THEN** `$27` is `$B1`

#### Scenario: Window Ctrl+C ends
- **GIVEN** a keyboard device with a text window attached
- **WHEN** the window supplies Ctrl+C
- **THEN** `$27` stays `$00`
