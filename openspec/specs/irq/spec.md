# irq Specification

## Purpose

Defines the maskable interrupt (IRQ): when the processor takes one, what it saves, and how the ROM hands it to a program's handler.

## Requirements

### Requirement: The processor takes an asserted IRQ
While a program runs from memory, an asserted IRQ line with the interrupt-disable flag clear MUST, before the next instruction, push PC (high byte, then low) and the status with bit 5 set and B clear, set the interrupt-disable flag, and load PC from `$FFFE`/`$FFFF`. This MUST cost 7 cycles.

#### Scenario: An IRQ takes the vector
- **GIVEN** `$FFFE`/`$FFFF` hold `$9000`, the interrupt-disable flag is clear, and the IRQ line is asserted
- **WHEN** the processor runs with program counter `$0A05`
- **THEN** the program counter becomes `$9000` and the interrupt-disable flag is set
- **AND** the stack holds `$0A`, `$05`, and a status with B clear
- **AND** 7 cycles are added

#### Scenario: RTI resumes the program
- **GIVEN** an IRQ taken at `$0A05` with carry set
- **WHEN** the handler clears carry and executes `RTI`
- **THEN** execution resumes at `$0A05` with carry set and the interrupt-disable flag clear

### Requirement: The interrupt-disable flag masks the IRQ
With the interrupt-disable flag set, an asserted IRQ line MUST NOT change the processor. If the line is still asserted when the flag is cleared, the IRQ MUST be taken before the next instruction.

#### Scenario: SEI holds an IRQ back until CLI
- **GIVEN** the interrupt-disable flag is set and the IRQ line is asserted
- **WHEN** the program runs `NOP` and then `CLI`
- **THEN** the IRQ is taken after `CLI`, not after `NOP`

### Requirement: An IRQ does not disturb host stops
An IRQ MUST NOT change how a run stops: BRK MUST stay a one-byte stop with the hardware BRK off, a key wait MUST still pause, and one character written through COUT MUST appear once.

#### Scenario: IRQs during output
- **GIVEN** a program that prints `HELLO` through COUT while a timer IRQ fires every 200 cycles
- **WHEN** it runs in a terminal session
- **THEN** the output holds `HELLO` once with no repeated characters

### Requirement: ROM passes the IRQ to the program's vector
The ROM handler at `$FFFE` MUST jump through the address in `TMRVEC` (`$0898`/`$0899`) with A, X, Y and the stack as the processor left them. When the high byte of `TMRVEC` is `$00`, it MUST acknowledge the timer and return with every register unchanged.

#### Scenario: A program handler runs
- **GIVEN** `TMRVEC` holds the address of a handler that increments `$80`, acknowledges the timer and executes `RTI`
- **WHEN** the timer expires three times with its IRQ on
- **THEN** `$80` has grown by 3

#### Scenario: No handler installed
- **GIVEN** `TMRVEC` is `$0000` and the timer IRQ is on
- **WHEN** the timer expires while a program loops
- **THEN** the program goes on with A, X, Y and its flags unchanged
