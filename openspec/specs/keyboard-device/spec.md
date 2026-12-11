# keyboard-device Specification

## Purpose

Turns host keystrokes into the kernal key latch so programs that JSR RDKEY receive keys without a special-purpose example runner.

## Requirements

### Requirement: A host key fills the latch
When the keyboard device is given one host key, it MUST store that key at `$27` with bit 7 set. It MUST NOT change the program counter.

#### Scenario: Digit 1
- **WHEN** the keyboard device is given `$31` with `$27` empty
- **THEN** `$27` is `$B1`
- **AND** PC is unchanged

### Requirement: Carriage return is not a key
The keyboard device MUST ignore CR and LF and wait for another byte.

#### Scenario: Skip newline
- **WHEN** the next host bytes are `$0A` then `$31`
- **THEN** `$27` is `$B1`

### Requirement: No key leaves the latch empty
If no host key is ready, the keyboard device MUST NOT write `$27`.

#### Scenario: EOF
- **WHEN** the host input is exhausted
- **THEN** `$27` stays `$00`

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
