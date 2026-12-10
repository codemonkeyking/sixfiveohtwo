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
