# Spec Delta

## MODIFIED Requirements

### Requirement: The serial chip is polled at $08F0
A store to `SERDATA` (`$08F0`) MUST send a byte, and a load MUST take the next received one, or `$00` when there is none. `SERSTAT` (`$08F1`) MUST read bit 3 as 1 while a byte is there, bit 4 as 1 while there is room to send, bit 5 as 1 while nobody is connected, and bit 6 as 1 while no line is attached. Loads of `SERSTAT` MUST NOT take a byte. The rest of the slot MUST read `$00`.

#### Scenario: No line
- **WHEN** a program loads `$08F1` in a run without `-serial`
- **THEN** it reads `$70`

#### Scenario: A byte comes in
- **GIVEN** the other side has sent `A`
- **WHEN** a program loads `$08F1`, `$08F0` and `$08F1`
- **THEN** it reads `$18`, `$41` and `$10`

## ADDED Requirements

### Requirement: The command and control registers only keep a value
`SERCMD` (`$08F2`) and `SERCTL` (`$08F3`) MUST read back what was stored and do nothing else, and a store to `SERSTAT` (`$08F1`) MUST clear both.

#### Scenario: Stored, read and cleared
- **GIVEN** a program has stored `$0B` at `$08F2` and `$1F` at `$08F3`, and read both back
- **WHEN** it stores any value at `$08F1`
- **THEN** `$08F2` and `$08F3` read `$00`
