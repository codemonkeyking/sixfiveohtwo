# cpu-clock Specification

## Purpose

Maps the processor cycle total onto wall time at a chosen Hertz so instruction cost has duration, and so an operator can run slower or faster than an Apple IIe-class ~1.023 MHz clock.

## Requirements

### Requirement: Default clock is Apple IIe-class
A new machine clock MUST default to 1,023,000 cycles per wall-clock second. Tests that do not start the clock MUST NOT wait on wall time.

#### Scenario: Default rate
- **WHEN** a clock is created with no rate override
- **THEN** its rate is 1,023,000 Hz

### Requirement: Clock rate is settable
The operator MUST be able to set the clock to a positive cycle rate in Hertz. A non-positive rate MUST be rejected and MUST leave the previous rate unchanged.

#### Scenario: Slow clock
- **WHEN** the rate is set to 1000 Hz
- **THEN** the clock runs at 1000 cycles per wall-clock second

#### Scenario: Reject zero
- **WHEN** the rate is set to 0
- **THEN** the clock reports an error
- **AND** the rate remains the previous value

### Requirement: Elapsed cycles consume wall time
After instructions add cycles, the clock MUST delay so elapsed wall time is at least cycles divided by Hertz, relative to when pacing started. If the host already ran slower than that, it MUST NOT add extra delay.

#### Scenario: Catch-up sleep
- **GIVEN** a clock at 1,000,000 Hz that started with cycle count 0
- **WHEN** the processor cycle total becomes 1000 with negligible host runtime
- **THEN** the clock waits until about 1 ms of wall time has elapsed since start
