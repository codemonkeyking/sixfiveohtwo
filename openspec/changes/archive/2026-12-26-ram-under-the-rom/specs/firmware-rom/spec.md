# Spec Delta

## ADDED Requirements

### Requirement: RAM lies under the ROM
A computer MUST have 12,288 bytes of RAM at `$D000`–`$FFFF` beside the ROM. A store to `$0809` MUST make loads from there read the RAM, instruction fetches and the IRQ vector included, and a store to `$0808` the ROM. A store to `$080B` MUST make stores there write the RAM, and a store to `$080A` MUST make them be ignored. `$0811` and `$0812` MUST read `$80` while loads read the RAM and while stores write it, and `$00` otherwise. After create, both MUST be off.

#### Scenario: Write under the ROM
- **GIVEN** a program that stores to `$080B` and then `$5A` at `$F000`
- **WHEN** it loads `$F000`, stores to `$0809` and loads `$F000` again
- **THEN** it reads the byte of the ROM and then `$5A`

#### Scenario: The kernal works while only writes are on
- **GIVEN** a program that has stored to `$080B`
- **WHEN** it JSRs CHROUT with A `$41`
- **THEN** an `A` is on the screen

### Requirement: The ROM is back when a program ends
A program MUST turn loads back to the ROM before it returns or calls the ROM. When a shell program or a monitor GO has ended, both switches MUST be off, also if Ctrl+C or an unknown opcode stopped it while loads read the RAM. The RAM MUST keep its contents. A ROM routine that the host runs for a `/dev` file while a program runs MUST find the ROM.

#### Scenario: A program is stopped with the RAM mapped in
- **GIVEN** a program of `/bin` below `$D000` that stores to `$0809` and `$080B` and loops
- **WHEN** the operator runs it and presses Ctrl+C
- **THEN** the shell prompts again
- **AND** `$0811` and `$0812` read `$00`

## MODIFIED Requirements

### Requirement: Processor stores into ROM are ignored
On a created computer, a processor store to any address from `$D000` through `$FFFF` MUST leave memory unchanged while the write switch of the RAM under the ROM is off, and MUST otherwise complete like any store (cycles, flags, program counter). Stores below `$D000` MUST behave as before. No store MUST change the ROM.

#### Scenario: A program stores into the monitor
- **GIVEN** a computer
- **AND** `$A000` holds `A9 00 8D 00 F0 8D FF CF 60` (`LDA #0`, `STA $F000`, `STA $CFFF`, `RTS`)
- **WHEN** the operator enters `G A000`
- **THEN** memory `$F000` is unchanged
- **AND** memory `$CFFF` is `$00`
- **AND** the program returned to the monitor

#### Scenario: A monitor deposit into ROM changes nothing
- **GIVEN** a computer
- **WHEN** the operator enters `D000: 00`
- **THEN** memory `$D000` is unchanged
