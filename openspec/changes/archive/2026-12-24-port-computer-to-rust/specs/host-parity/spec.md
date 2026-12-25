# Spec Delta

## ADDED Requirements

### Requirement: Both computers start alike
A new computer MUST have the same main memory, aux banks, registers and device registers in both versions.

#### Scenario: Power-on
- **WHEN** both create a computer
- **THEN** all 64 KiB of main memory and the three aux banks are equal

### Requirement: Both computers run programs alike
The same program from the same state MUST leave the same registers, cycle total, main memory and aux banks in both, and MUST stop at the same place for the same reason.

#### Scenario: Example program
- **WHEN** both run `examples/orbits.asm` for the same number of frames
- **THEN** registers, cycles, memory and all aux banks are equal after each frame

#### Scenario: Kernal entry
- **WHEN** both call the same kernal entry with the same random registers, zero page and banks
- **THEN** the two machines are equal when it returns

### Requirement: Both computers have the same devices
A load or store of any address in the I/O page MUST give the same value and the same effects in both, at the same cycle total.

#### Scenario: Random register traffic
- **WHEN** both get the same random loads and stores in the I/O page
- **THEN** every loaded value is equal
- **AND** memory, aux banks, cycle total and halted state are equal

#### Scenario: Picture changed
- **WHEN** a store or a memory-manager command changes the text page, the palette or a hires page
- **THEN** both report that the picture changed, and neither reports it otherwise
