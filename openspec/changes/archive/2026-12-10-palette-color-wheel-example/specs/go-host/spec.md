# Spec Delta

## ADDED Requirements

### Requirement: go65 peeks a key on BRK
When a loaded `.asm` run stops on BRK, `go65` MUST try a non-blocking keyboard fill into `$27`. It MUST resume without waiting if no key is ready. A ready key MUST set `$27` with bit 7 set. Ctrl+C MUST end the process without starting the monitor.

#### Scenario: Key on a frame
- **GIVEN** a file run stopped on BRK with `$27` empty
- **WHEN** the keyboard device has `$31` ready without blocking
- **THEN** `$27` is `$B1`
- **AND** execution continues

#### Scenario: No key keeps going
- **GIVEN** a file run stopped on BRK with `$27` empty
- **WHEN** no key is ready
- **THEN** `$27` stays `$00`
- **AND** execution continues
