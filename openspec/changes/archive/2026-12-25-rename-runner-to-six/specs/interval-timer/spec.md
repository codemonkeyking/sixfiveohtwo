# Spec Delta

## MODIFIED Requirements

### Requirement: A halt paces and shows the program
In a shell session and in `six file.asm`, each halt MUST let wall time catch up with the cycle clock and repaint a changed screen. It MUST NOT take a key. Ctrl+C MUST stop a program that only halts.

#### Scenario: Animation without BRK
- **GIVEN** a program that draws and halts once per tick, with no BRK
- **WHEN** it runs at the default clock with a 17050-cycle period
- **THEN** each frame is shown and 60 frames take about one second

#### Scenario: Interrupt a sleeping program
- **GIVEN** a shell program that halts in an endless loop
- **WHEN** the operator presses Ctrl+C
- **THEN** the shell reports it interrupted and prompts again

### Requirement: The timer keeps to its slot
Loads of `$0897` and `$089A`–`$089F` MUST return `$00` and stores there MUST change nothing. `include/kernal.asm` and `include/six.h` MUST name the timer's registers.

#### Scenario: Unused bytes
- **WHEN** a program stores `$FF` to `$0897` and loads it
- **THEN** it reads `$00` and the timer is unchanged
