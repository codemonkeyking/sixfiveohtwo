# interval-timer Specification

## Purpose

A periodic timer on the I/O page that counts ticks, can raise an IRQ, and can halt the processor until the next tick, so programs keep time without polling.

## Requirements

### Requirement: The timer ticks at a period in cycles
`TMRPER` (`$0892`/`$0893`, low byte first) MUST hold the period in processor cycles, with 0 meaning 65536. A store to `TMRCTL` (`$0890`) with bit 0 set MUST start the timer from that moment with no ticks counted. A store with bit 0 clear MUST stop it. Ticks MUST fall at exact multiples of the period from the start, however late the program reads them. `TMRCTL` MUST read back bits 0–1.

#### Scenario: Ticks do not drift
- **GIVEN** a period of 17050 started at cycle S
- **WHEN** the program handles each tick late by a varying amount
- **THEN** tick 60 is counted at cycle S + 1023000

#### Scenario: A new period waits for a start
- **GIVEN** a running timer
- **WHEN** a program stores a new `TMRPER` without storing `TMRCTL`
- **THEN** ticks keep the old period

### Requirement: A program can read the tick count
`TMRCNT` (`$0894`/`$0895`) MUST read the ticks since the start, modulo 65536. A load of `$0894` MUST capture the high byte that the next load of `$0895` returns. A stopped timer MUST keep its last count.

#### Scenario: The two bytes agree
- **GIVEN** the count is `$00FF`
- **WHEN** a program loads `$0894`, a tick passes, and it loads `$0895`
- **THEN** it reads `$FF` and `$00`

### Requirement: The expired flag stays set until acknowledged
`TMRSTAT` (`$0891`) MUST read `$80` when a tick has passed since the start or the last acknowledgment and `$00` otherwise. A store of any value MUST acknowledge every tick so far. Loads MUST NOT acknowledge.

#### Scenario: Acknowledge
- **GIVEN** two ticks have passed
- **WHEN** a program loads `$0891`, stores to it, and loads it again
- **THEN** it reads `$80` and then `$00`

### Requirement: The timer can raise an IRQ
While `TMRCTL` bit 1 is set and the expired flag is set, the timer MUST assert the IRQ line. It MUST release the line when the program acknowledges the tick or stops the timer. With bit 1 clear it MUST NOT assert the line.

#### Scenario: IRQ off by default
- **GIVEN** the timer started with `TMRCTL` `$01`
- **WHEN** a tick passes
- **THEN** no interrupt is taken and `$0891` reads `$80`

#### Scenario: One interrupt per acknowledged tick
- **GIVEN** the timer started with `TMRCTL` `$03` and a handler that acknowledges
- **WHEN** ten periods pass
- **THEN** the handler has run ten times

### Requirement: A program can halt until the next tick
A store to `TMRHALT` (`$0896`) MUST stop the processor until the expired flag is set, and the skipped cycles MUST be added to the cycle total. With the flag already set, or the timer stopped, the program MUST go on at once.

#### Scenario: Halt to the tick
- **GIVEN** a period of 17050 started at cycle S and no tick yet
- **WHEN** the program stores to `$0896`
- **THEN** the next instruction starts at least 17050 and at most 17054 cycles after S
- **AND** `$0891` reads `$80`

#### Scenario: Halt with the timer stopped
- **WHEN** a program stores to `$0896` with the timer stopped
- **THEN** it goes on with the next instruction

### Requirement: A halt paces and shows the program
In a shell session and in `go65 file.asm`, each halt MUST let wall time catch up with the cycle clock and repaint a changed screen. It MUST NOT take a key. Ctrl+C MUST stop a program that only halts.

#### Scenario: Animation without BRK
- **GIVEN** a program that draws and halts once per tick, with no BRK
- **WHEN** it runs at the default clock with a 17050-cycle period
- **THEN** each frame is shown and 60 frames take about one second

#### Scenario: Interrupt a sleeping program
- **GIVEN** a shell program that halts in an endless loop
- **WHEN** the operator presses Ctrl+C
- **THEN** the shell reports it interrupted and prompts again

### Requirement: The timer stops when the program ends
When a shell program or a monitor GO ends for any reason, the timer MUST stop and its registers MUST read `$00`, so no interrupt reaches memory the program left. A created computer MUST start in the same state.

#### Scenario: A program returns with the IRQ on
- **GIVEN** a `/bin` program that starts the timer with an IRQ and returns with `RTS`
- **WHEN** the shell loads and runs another program over it
- **THEN** no interrupt is taken and `$0890` reads `$00`

### Requirement: The timer keeps to its slot
Loads of `$0897` and `$089A`–`$089F` MUST return `$00` and stores there MUST change nothing. `include/kernal.asm` and `include/go65.h` MUST name the timer's registers.

#### Scenario: Unused bytes
- **WHEN** a program stores `$FF` to `$0897` and loads it
- **THEN** it reads `$00` and the timer is unchanged
